using System.Diagnostics;
using System.Security.Cryptography;
using System.Text.Json;

namespace OpenCC.WorkerClient;

public sealed class OpenCcWorkerClient(string workerExecutable, WorkerClientOptions? options = null)
{
    private readonly WorkerClientOptions _options = options ?? new();

    public async Task<WorkerOutcome> RunAsync(WorkerTask task, Action<JsonElement>? observe = null,
        CancellationToken cancellationToken = default,Action<GenerationSourceSnapshot>? sourceReady = null)
    {
        if (!OperatingSystem.IsWindows() && !OperatingSystem.IsMacOS())
            throw new PlatformNotSupportedException("The OpenCC worker transport supports Windows and macOS");
        cancellationToken.ThrowIfCancellationRequested();
        if (!Path.IsPathFullyQualified(workerExecutable) || !File.Exists(workerExecutable))
            throw new FileNotFoundException("The installed OpenCC worker is missing", workerExecutable);
        if (!Path.IsPathFullyQualified(task.CacheDirectory) || !Path.IsPathFullyQualified(task.ResourceDirectory))
            throw new ArgumentException("Cache and resource locations must be absolute");
        if (_options.ConnectTimeout <= TimeSpan.Zero || _options.CancellationGrace <= TimeSpan.Zero || _options.ExitTimeout <= TimeSpan.Zero)
            throw new ArgumentException("Worker lifecycle timeouts must be positive");

        // Freeze caller-owned collections before async preparation or native work.
        var source = new Dictionary<string, TextCue>(StringComparer.Ordinal);
        if (task is FormatSubtitlesTask formatting)
        {
            foreach (var row in formatting.Request.Segments.EnumerateArray()) GenerationSourceSnapshot.ValidateSegment(row);
            if (!double.IsFinite(formatting.Request.MediaEnd)||formatting.Request.MediaEnd<0)
                throw new ArgumentException("Invalid formatting media end");
            task=formatting with {Request=formatting.Request with {Segments=formatting.Request.Segments.Clone(),
                Formatting=formatting.Request.Formatting with {CensoredWords=Array.AsReadOnly(formatting.Request.Formatting.CensoredWords.ToArray())}}};
        }
        if (task is TranscribeAudioTask audio)
        {
            var frozen = audio.Request with { Formatting = audio.Request.Formatting with {
                CensoredWords = Array.AsReadOnly(audio.Request.Formatting.CensoredWords.ToArray()) } };
            if (!Path.IsPathFullyQualified(frozen.Input.NormalizedWavPath) || frozen.Input.ClipStartMs < 0 ||
                (frozen.Input.ClipEndMs is long end && end <= frozen.Input.ClipStartMs))
                throw new ArgumentException("Audio input must retain a valid normalized-file/clip identity");
            task = audio with { Request = frozen };
        }
        if (task is TranslateTextTask translate)
        {
            var snapshot = translate.Cues.ToArray();
            foreach (var cue in snapshot)
                if (string.IsNullOrEmpty(cue.Id) || cue.StartMs < 0 || cue.EndMs < cue.StartMs || !source.TryAdd(cue.Id, cue))
                    throw new ArgumentException("Source cues must have unique identities and valid times");
            if (SourceCueIdentity.Compute(snapshot) != translate.InputSha256)
                throw new ArgumentException("Source cue snapshot changed");
            var languages=translate.SourceLanguages?.ToArray();
            if (languages is not null && (languages.Length!=snapshot.Length || languages.Any(s=>string.IsNullOrEmpty(s)||s=="auto"||s.Contains('\0'))))
                throw new ArgumentException("MT source-language/cue mapping is incomplete or ambiguous");
            task = translate with { Cues = Array.AsReadOnly(snapshot), SourceLanguages=languages is null?null:Array.AsReadOnly(languages) };
        }

        // The SDK owns paths beneath the caller's cache root. Provision that
        // normal first-use root before invoking its checked child directories.
        if (task is TranscribeAudioTask or TranslateTextTask) Directory.CreateDirectory(task.CacheDirectory);
        var session = Guid.NewGuid().ToString("N");
        var operation = Guid.NewGuid().ToString("N");
        const ulong epoch = 1;
        var nonce = Convert.ToHexStringLower(RandomNumberGenerator.GetBytes(32));
        using var transport = WorkerTransport.Create();
        using var writeLock = new SemaphoreSlim(1, 1);
        using var process = new Process { StartInfo = new ProcessStartInfo(workerExecutable)
        {
            UseShellExecute = false, CreateNoWindow = true,
            RedirectStandardInput = OperatingSystem.IsWindows(),
            RedirectStandardError = true, RedirectStandardOutput = true,
            WorkingDirectory = Path.GetDirectoryName(workerExecutable)!,
        }};
        // Same Windows native recipe as AutoSubs' main, supplied to the child
        // before startup so native libraries and download threads see one value.
        process.StartInfo.Environment["OMP_NUM_THREADS"] = "1";
        process.StartInfo.Environment["OPENBLAS_NUM_THREADS"] = "1";
        // Ordinary requests must not inherit temporary failure instrumentation.
        // Bounded stream capture and abnormal-exit context remain always active.
        process.StartInfo.Environment.Remove("OPENCC_SE_FAILURE_BOUNDARIES");
        foreach (var argument in new[] { "--pipe", transport.Endpoint, "--session", session, "--nonce", nonce,
            "--parent-pid", Environment.ProcessId.ToString(System.Globalization.CultureInfo.InvariantCulture) })
            process.StartInfo.ArgumentList.Add(argument);

        WindowsJob? job = null;
        var started = false;
        Task<string>? stdout = null, stderr = null;
        var outputTail=new BoundedWorkerLog();var errorTail=new BoundedWorkerLog();
        WorkerEventContext? lastEvent=null;
        try
        {
            if (!process.Start()) throw new IOException("OpenCC worker could not start");
            started = true;
            // The worker cannot receive a task until both pipes and its nonce/PID
            // have been verified; job assignment precedes any native/child work.
            if (OperatingSystem.IsWindows())
            {
                job = WindowsJob.Assign(process);
                // Worker commands travel over its named pipe. Native libraries
                // may probe stdin while the host is blocked reading its own pipe.
                process.StandardInput.Close();
            }
            stdout = outputTail.DrainAsync(process.StandardOutput);
            stderr = errorTail.DrainAsync(process.StandardError);
            using var startup = CancellationTokenSource.CreateLinkedTokenSource(cancellationToken);
            startup.CancelAfter(_options.ConnectTimeout);
            await transport.ConnectAsync(process.Id, startup.Token).ConfigureAwait(false);
            var control = transport.Control;
            var events = transport.Events;
            var reader = new BoundedPipeReader(events);
            using (var hello = await reader.ReadAsync(startup.Token).ConfigureAwait(false))
            {
                ValidateEnvelope(hello.RootElement, session, null, 0, 1);
                var body = hello.RootElement.GetProperty("body");
                if (body.GetProperty("kind").GetString() != "hello" || body.GetProperty("nonce").GetString() != nonce)
                    throw new InvalidDataException("Worker handshake does not belong to this launch");
                var required=task switch {InspectTask=>"inspect",TranslateTextTask=>"translateText",TranscribeAudioTask=>"transcribeAudio",
                    FormatSubtitlesTask=>"formatSubtitles",ResourceSourcesTask=>"resourceSources",UrlToolArchiveTask=>"urlToolArchive",
                    LiveModelResourcesTask=>"liveModelResources",
                    LiveRecordingResourcesTask=>"liveRecordingResources",
                    LiveRecordingAlignmentTask=>"liveRecordingAlignment",_=>throw new ArgumentException("Unknown worker task")};
                if (!body.GetProperty("capabilities").EnumerateArray().Any(v=>v.GetString()==required))
                    throw new InvalidDataException("Installed worker does not support this task contract");
            }
            await SendAsync(control, writeLock, new { schemaVersion = Wire.Version, sessionId = session,
                operationId = operation, cancelEpoch = epoch, body = new { kind = "start", task } }, startup.Token).ConfigureAwait(false);

            using var cancelDeadline = new CancellationTokenSource();
            var cancelLock = new object();
            Task cancelWrite = Task.CompletedTask;
            async Task SendCancelAsync()
            {
                try
                {
                    await SendAsync(control, writeLock, new { schemaVersion = Wire.Version, sessionId = session,
                        operationId = operation, cancelEpoch = epoch, body = new { kind = "cancel" } }, cancelDeadline.Token).ConfigureAwait(false);
                }
                catch (Exception error) when (error is IOException or OperationCanceledException or ObjectDisposedException)
                { cancelDeadline.Cancel(); }
            }
            using var registration = cancellationToken.Register(() =>
            {
                cancelDeadline.CancelAfter(_options.CancellationGrace);
                lock (cancelLock) cancelWrite = SendCancelAsync();
            });
            ulong sequence = 1;
            var accepted = false;
            JsonElement? result = null;
            GenerationSourceSnapshot? sourceCheckpoint = null;
            string? status = null, errorMessage = null;
            var stage = "protocol";
            var completed = new Dictionary<string, TranslatedCue>(StringComparer.Ordinal);
            var callbackTimings = new Dictionary<string,(long Count,double Seconds)>(StringComparer.Ordinal);
            while (status is null)
            {
                using var frame = await reader.ReadAsync(cancelDeadline.Token).ConfigureAwait(false);
                var envelope = frame.RootElement;
                ValidateEnvelope(envelope, session, operation, epoch, ++sequence);
                var body = envelope.GetProperty("body");
                lastEvent=WorkerEventContext.Capture(body);
                var kind = body.GetProperty("kind").GetString();
                if (kind != "accepted" && !accepted) throw new InvalidDataException("Worker event precedes acceptance");
                switch (kind)
                {
                    case "accepted":
                        if (accepted) throw new InvalidDataException("Duplicate worker acceptance");
                        accepted = true;
                        break;
                    case "progress": case "resource": case "controlIgnored": break;
                    case "segment":
                        if (task is not TranscribeAudioTask) throw new InvalidDataException("Unexpected audio segment");
                        GenerationSourceSnapshot.ValidateSegment(body.GetProperty("segment"));
                        break;
                    case "sourceCheckpoint":
                        if (task is not TranscribeAudioTask sourceTask || sourceCheckpoint is not null)
                            throw new InvalidDataException("Unexpected/duplicate source checkpoint");
                        sourceCheckpoint = GenerationSourceSnapshot.ReadAndValidate(body.GetProperty("snapshot"), sourceTask.Request);
                        sourceReady?.Invoke(sourceCheckpoint);
                        break;
                    case "cue":
                        if (task is not TranslateTextTask) throw new InvalidDataException("Unexpected translation cue");
                        var cue = body.GetProperty("cue").Deserialize<TranslatedCue>(Wire.Json) ?? throw new InvalidDataException("Empty cue");
                        VerifyCue(source, cue);
                        if (!completed.TryAdd(cue.Id, cue)) throw new InvalidDataException("Duplicate completed cue");
                        break;
                    case "result":
                        if (result is not null) throw new InvalidDataException("Duplicate atomic result");
                        result = body.GetProperty("result").Clone();
                        break;
                    case "terminal":
                        if (!body.GetProperty("nativeDrained").GetBoolean()) throw new InvalidDataException("Worker has not drained native ownership");
                        status = body.GetProperty("status").GetString();
                        if (status is not ("succeeded" or "cancelled" or "failed")) throw new InvalidDataException("Invalid worker terminal state");
                        stage = body.GetProperty("stage").GetString() ?? "unknown";
                        errorMessage = body.GetProperty("error").GetString();
                        break;
                    default: throw new InvalidDataException("Unknown worker event kind");
                }
                if(observe is not null)
                {
                    var callbackStarted=Stopwatch.GetTimestamp();
                    observe(body.Clone());
                    var key=kind=="resource" ? "resource:"+body.GetProperty("activity").GetProperty("phase").GetString()+":"+body.GetProperty("activity").GetProperty("status").GetString() : kind??"unknown";
                    var old=callbackTimings.GetValueOrDefault(key);
                    callbackTimings[key]=(old.Count+1,old.Seconds+Stopwatch.GetElapsedTime(callbackStarted).TotalSeconds);
                }
            }
            registration.Dispose();
            // Release the control read and wait for actual process exit before
            // returning any success. No UI caller can apply an in-flight result.
            transport.CloseChannels();
            await process.WaitForExitAsync().WaitAsync(_options.ExitTimeout).ConfigureAwait(false);
            lock (cancelLock) { } // Synchronize with a racing registration before reading its Task.
            await cancelWrite.WaitAsync(_options.ExitTimeout).ConfigureAwait(false);
            var exit = process.ExitCode;
            if ((status is "succeeded" or "cancelled") ? exit != 0 : exit != 1)
                throw new InvalidDataException("Worker exit disagrees with its terminal state");
            if (status == "succeeded")
            {
                if (result is null) throw new InvalidDataException("Worker succeeded without an atomic result");
                if (task is TranslateTextTask translation)
                {
                    if (result.Value.GetProperty("inputSha256").GetString() != translation.InputSha256)
                        throw new InvalidDataException("Worker result belongs to a different source snapshot");
                    var expectedLanguages=translation.SourceLanguages??Enumerable.Repeat(translation.Options.SourceLanguage,translation.Cues.Count).ToArray();
                    var actualLanguages=result.Value.GetProperty("sourceLanguages").EnumerateArray().Select(v=>v.GetString()).ToArray();
                    if (!actualLanguages.SequenceEqual(expectedLanguages)) throw new InvalidDataException("MT changed the source-language/cue mapping");
                    var rows = result.Value.GetProperty("cues").Deserialize<TranslatedCue[]>(Wire.Json) ?? [];
                    if (rows.Length != source.Count) throw new InvalidDataException("Incomplete translation result");
                    var identities = new HashSet<string>(StringComparer.Ordinal);
                    for (var index = 0; index < rows.Length; index++)
                    {
                        var row = rows[index];
                        VerifyCue(source, row);
                        if (row.Id != translation.Cues[index].Id || !identities.Add(row.Id) ||
                            !completed.TryGetValue(row.Id, out var partial) || partial != row)
                            throw new InvalidDataException("Atomic result differs from completed cue events");
                    }
                }
                if (task is TranscribeAudioTask generation)
                {
                    if (sourceCheckpoint is null || result.Value.GetProperty("kind").GetString() != "generation" ||
                        result.Value.GetProperty("timeBase").GetString() != "normalized-input-relative" ||
                        result.Value.GetProperty("input").Deserialize<AudioInput>(Wire.Json) != generation.Request.Input ||
                        result.Value.GetProperty("sourceOptions").Deserialize<AudioSourceOptions>(Wire.Json) != generation.Request.Options)
                        throw new InvalidDataException("Generation lacks a matching source checkpoint/input/ASR identity");
                    foreach (var row in result.Value.GetProperty("rawSegments").EnumerateArray()) GenerationSourceSnapshot.ValidateSegment(row);
                    foreach (var row in result.Value.GetProperty("formattedSegments").EnumerateArray()) GenerationSourceSnapshot.ValidateSegment(row);
                    var hasSpeech=result.Value.GetProperty("hasSpeech").GetBoolean();
                    if (hasSpeech!=(result.Value.GetProperty("rawSegments").GetArrayLength()>0))
                        throw new InvalidDataException("Generation speech/empty-result state is inconsistent");
                    if (!hasSpeech) status="noSpeech";
                }
                if (task is FormatSubtitlesTask)
                {
                    if (result.Value.GetProperty("kind").GetString()!="formatted" || result.Value.GetProperty("nativeModulesOpened").GetBoolean())
                        throw new InvalidDataException("Formatting returned the wrong result or loaded a native model");
                    foreach(var row in result.Value.GetProperty("formattedSegments").EnumerateArray()) GenerationSourceSnapshot.ValidateSegment(row);
                }
            }
            else result = null;
            var diagnostics = (await stdout.ConfigureAwait(false)) + (await stderr.ConfigureAwait(false));
            if(result is JsonElement observedResult)
            {
                var node=System.Text.Json.Nodes.JsonNode.Parse(observedResult.GetRawText())!.AsObject();
                node["workerClientObservation"]=JsonSerializer.SerializeToNode(new {schema="OpenCC.WorkerClientObservation/1",callbackScope="synchronous Observe callback including TaskHost stdout Send/Flush; nested resource clocks must not be added",callbacks=callbackTimings.Select(p=>new {kind=p.Key,count=p.Value.Count,seconds=p.Value.Seconds}).ToArray()},Wire.Json);
                result=JsonSerializer.SerializeToElement(node,Wire.Json);
            }
            return new(status, stage, errorMessage, result, completed.Values.ToArray(), diagnostics, exit, sourceCheckpoint);
        }
        catch(Exception failure) when(started&&failure is not OperationCanceledException)
        {
            // EOF can precede the OS process signal by a few milliseconds.
            // Observe natural exit briefly before the same owned cleanup.
            transport.CloseChannels();
            var exitedBeforeCleanup=process.HasExited;
            string? cleanupError=null;int? exit=null;
            try
            {
                if(!exitedBeforeCleanup)
                {
                    try{await process.WaitForExitAsync().WaitAsync(TimeSpan.FromMilliseconds(250)).ConfigureAwait(false);exitedBeforeCleanup=true;}
                    catch(TimeoutException){ }
                }
                job?.Dispose();job=null;
                if(!process.HasExited)
                {
                    process.Kill(entireProcessTree:OperatingSystem.IsMacOS());
                    await process.WaitForExitAsync().WaitAsync(_options.ExitTimeout).ConfigureAwait(false);
                }
                if(process.HasExited)exit=process.ExitCode;
            }
            catch(Exception error){cleanupError=error.Message;}
            // The bounded sink remains readable even if a descendant still
            // owns a stdio handle. Never replace the original failure.
            var streamsDrained=false;
            try{await Task.WhenAll(stdout??Task.FromResult(""),stderr??Task.FromResult("")).WaitAsync(_options.ExitTimeout).ConfigureAwait(false);streamsDrained=true;}
            catch(Exception){ }
            var context=new WorkerFailureContext(process.Id,operation,exit,exitedBeforeCleanup,lastEvent,
                outputTail.ReadError,errorTail.ReadError,cleanupError,streamsDrained,outputTail.Truncated,errorTail.Truncated);
            throw new WorkerProcessException(failure.Message,failure,context,outputTail.Snapshot(),errorTail.Snapshot());
        }
        finally
        {
            transport.CloseChannels();
            job?.Dispose(); // Exact owned job, never a process-name/PID sweep.
            if (started && !process.HasExited)
            {
                // On Mac the worker also owns a private session and watches host
                // death/control loss. This fallback targets only this launch's
                // descendant tree; Windows keeps its original owned-job path.
                if (job is null) process.Kill(entireProcessTree: OperatingSystem.IsMacOS());
                try { await process.WaitForExitAsync().WaitAsync(_options.ExitTimeout).ConfigureAwait(false); }
                catch (TimeoutException) { /* Caller retains the original failure; owned job is already closed. */ }
            }
        }
    }

    private static void VerifyCue(IReadOnlyDictionary<string, TextCue> source, TranslatedCue cue)
    {
        if (!source.TryGetValue(cue.Id, out var original) || cue.SourceText != original.Text ||
            cue.StartMs != original.StartMs || cue.EndMs != original.EndMs ||
            (!string.IsNullOrEmpty(original.Text) && string.IsNullOrWhiteSpace(cue.TranslatedText)))
            throw new InvalidDataException("Translation changed source cue identity/text/times or returned an empty translation");
    }

    private static void ValidateEnvelope(JsonElement root, string session, string? operation, ulong epoch, ulong sequence)
    {
        var fields = new HashSet<string>(["schemaVersion", "sessionId", "operationId", "cancelEpoch", "sequence", "body"]);
        if (root.ValueKind != JsonValueKind.Object || root.EnumerateObject().Any(p => !fields.Remove(p.Name)) || fields.Count != 0 ||
            root.GetProperty("schemaVersion").GetInt32() != Wire.Version || root.GetProperty("sessionId").GetString() != session ||
            root.GetProperty("operationId").GetString() != operation || root.GetProperty("cancelEpoch").GetUInt64() != epoch ||
            root.GetProperty("sequence").GetUInt64() != sequence)
            throw new InvalidDataException("Worker version, session, operation, epoch or event order changed");
    }

    private static async Task SendAsync(Stream pipe, SemaphoreSlim gate, object message, CancellationToken token)
    {
        var bytes = JsonSerializer.SerializeToUtf8Bytes(message, Wire.Json);
        if (bytes.Length + 1 > Wire.MaxFrameBytes) throw new ArgumentException("Worker request exceeds size limit");
        await gate.WaitAsync(token).ConfigureAwait(false);
        try { await pipe.WriteAsync(bytes, token).ConfigureAwait(false); await pipe.WriteAsync("\n"u8.ToArray(), token).ConfigureAwait(false); await pipe.FlushAsync(token).ConfigureAwait(false); }
        finally { gate.Release(); }
    }

}
