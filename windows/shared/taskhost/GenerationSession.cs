using System.Text.Json;
using System.Text.Json.Nodes;
using System.Diagnostics;
using OpenCC.WorkerClient;

namespace OpenCC.Plugin.TaskHost;

public interface IWorkerExecutor
{
    Task<WorkerOutcome> RunAsync(WorkerTask task, Action<JsonElement>? observe, CancellationToken cancel,
        Action<GenerationSourceSnapshot>? sourceReady = null);
}

public sealed class ExistingWorkerExecutor(string executable) : IWorkerExecutor
{
    private readonly OpenCcWorkerClient _client = new(executable);
    public Task<WorkerOutcome> RunAsync(WorkerTask task, Action<JsonElement>? observe, CancellationToken cancel,
        Action<GenerationSourceSnapshot>? sourceReady = null) => _client.RunAsync(task, observe, cancel, sourceReady);
}

public sealed record SessionResult(string RequestId, string Status, string Stage, string? Error,
    JsonElement? Transcript, bool SourceRetained, int ExitCode, JsonElement? SourceTranscript = null);

/// <summary>One serial task owner. The existing worker owns all native processing.</summary>
public sealed class GenerationSession(IWorkerExecutor worker, string? diagnosticsRoot = null, string? workerPath = null) : IDisposable
{
    private static readonly JsonSerializerOptions OutputJson = new(JsonSerializerDefaults.Web);
    private readonly object _gate = new();
    private readonly SourceCheckpointStore _source = new();
    private readonly HashSet<string> _seen = new(StringComparer.Ordinal);
    private CancellationTokenSource? _active;
    private string? _activeId;
    private TranscribeAudioTask? _generation;
    private bool _disposed;
    private async Task<WorkerOutcome> RunObservedAsync(string requestId, WorkerTask task,
        Action<JsonElement>? observe, CancellationToken token, Action<GenerationSourceSnapshot>? sourceReady)
    {
        GenerationTiming? timing = null;
        if (diagnosticsRoot is not null && workerPath is not null)
        {
            try
            {
                timing = new GenerationTiming(Stopwatch.StartNew(), "before worker client invocation");
                timing.Configure(task, workerPath);
            }
            catch (Exception error)
            {
                timing = null;
                try { observe?.Invoke(JsonSerializer.SerializeToElement(new { kind="observationError", message=error.Message }, OutputJson)); } catch { }
            }
        }
        try
        {
            var outcome = await worker.RunAsync(task, body => { timing?.Observe(body); observe?.Invoke(body); }, token, sourceReady).ConfigureAwait(false);
            timing?.Outcome(outcome);
            return outcome;
        }
        catch (Exception error) { timing?.Fail(error); throw; }
        finally
        {
            if (timing is not null)
            {
                try
                {
                    timing.Finish("worker client returned after process exit");
                    await timing.SaveAsync(Path.Combine(diagnosticsRoot!, requestId, "worker")).ConfigureAwait(false);
                }
                catch (Exception error)
                {
                    try { observe?.Invoke(JsonSerializer.SerializeToElement(new { kind="observationError", message=error.Message }, OutputJson)); } catch { }
                }
            }
        }
    }
    private static JsonElement HostSegments(JsonElement segments)
    {
        var rows=JsonNode.Parse(segments.GetRawText())?.AsArray() ?? throw new InvalidDataException("Missing segments");
        foreach(var row in rows)
        {
            if(row is not JsonObject segment)throw new InvalidDataException("Invalid segment");
            if(segment["words"] is not JsonArray words)continue;
            foreach(var value in words)
            {
                if(value is not JsonObject word)throw new InvalidDataException("Invalid word");
                var text=word["text"]?.GetValue<string>();var existing=word["word"]?.GetValue<string>();
                if(text is not null && existing is not null && text!=existing)throw new InvalidDataException("Word text identity differs");
                if(text is null && existing is null)throw new InvalidDataException("Word text is missing");
                if(existing is null)word["word"]=text;
                word.Remove("text");
            }
        }
        return JsonSerializer.SerializeToElement(rows,OutputJson);
    }
    // Mirrors AutoSubs aggregate_speakers_from_segments: preserve engine IDs,
    // use first-seen display cue as the sample and only generic numbered labels.
    private static object[] Speakers(JsonElement segments,bool enabled)
    {
        if(!enabled)return [];
        var seen=new HashSet<string>(StringComparer.Ordinal);var speakers=new List<object>();
        foreach(var segment in segments.EnumerateArray())
        {
            if(!segment.TryGetProperty("speaker_id",out var node)||node.ValueKind==JsonValueKind.Null)continue;
            if(node.ValueKind!=JsonValueKind.String)throw new InvalidDataException("Invalid speaker identity");
            var id=node.GetString()!;if(string.IsNullOrWhiteSpace(id)||id.Trim()=="?"||!seen.Add(id))continue;
            var start=segment.GetProperty("start").GetDouble();var end=segment.GetProperty("end").GetDouble();
            var color=new {enabled=false,color=""};
            speakers.Add(new {speaker_id=id,name=$"Speaker {speakers.Count+1}",sample=new {start,end},fill=color,outline=color,border=color});
        }
        if(speakers.Count==0)throw new InvalidDataException("Speaker separation returned no identified speakers");
        return speakers.ToArray();
    }
    private static JsonElement SourceTranscript(GenerationSourceSnapshot snapshot)
    {
        var source=snapshot.Checkpoint.GetProperty("source");
        var formatted=HostSegments(snapshot.Checkpoint.GetProperty("formattedSegments"));
        var languages=source.GetProperty("segmentLanguages").EnumerateArray().Select(v=>v.GetString()).Distinct(StringComparer.Ordinal).ToArray();
        var language=languages.Length==1&&!string.IsNullOrEmpty(languages[0])?languages[0]:snapshot.SourceOptions.SourceLanguage;
        return JsonSerializer.SerializeToElement(new {segments=formatted,originalSegments=HostSegments(source.GetProperty("rawSegments")),language,
            speakers=Speakers(formatted,snapshot.SourceOptions.EnableDiarize),timeBase="normalized-input-relative",inputIdentity=snapshot.Input},OutputJson);
    }
    public bool HasSource
    {
        get { lock(_gate) return _generation is not null && _source.TryGet(_generation.Request.Input,_generation.Request.Options,out _); }
    }

    private CancellationToken Begin(string requestId, CancellationToken cancellationToken)
    {
        if (string.IsNullOrWhiteSpace(requestId)) throw new ArgumentException("A request identity is required", nameof(requestId));
        lock (_gate)
        {
            ObjectDisposedException.ThrowIf(_disposed, this);
            if (_active is not null) throw new InvalidOperationException("Another task is active");
            if (!_seen.Add(requestId)) throw new InvalidOperationException("Request identity was already used");
            _activeId=requestId;_active=CancellationTokenSource.CreateLinkedTokenSource(cancellationToken);
            return _active.Token;
        }
    }
    private void End(string requestId)
    {
        lock (_gate) if (_activeId==requestId) { _active?.Dispose();_active=null;_activeId=null; }
    }
    public bool Cancel(string requestId)
    {
        lock (_gate) { if(_activeId!=requestId || _active is null)return false;_active.Cancel();return true; }
    }
    public async Task<SessionResult> TranslateDocumentAsync(string requestId,TranslateTextTask task,
        Action<JsonElement>? observe=null,CancellationToken cancellationToken=default)
    {
        var token=Begin(requestId,cancellationToken);
        try
        {
            var outcome=await RunObservedAsync(requestId,task,observe,token,null).ConfigureAwait(false);
            var result=outcome.Status=="succeeded"?outcome.Result:null;
            if(result is JsonElement value)
            {
                var identity=value.GetProperty("runtimeIdentity");
                if(identity.GetProperty("modelId").GetString()!=task.Options.ModelId||identity.GetProperty("backend").GetString()!=task.Options.Backend||identity.GetProperty("device").GetInt32()!=task.Options.Device)
                    throw new InvalidDataException("Translation runtime differs from the frozen model and device");
            }
            return new(requestId,outcome.Status,outcome.Stage,outcome.Error,result,false,outcome.ExitCode);
        }
        finally {End(requestId);}
    }
    public async Task<SessionResult> GenerateAsync(string requestId,TranscribeAudioTask task,
        Action<JsonElement>? observe=null,CancellationToken cancellationToken=default)
    {
        ArgumentNullException.ThrowIfNull(task);
        task=task with {Request=task.Request with {Formatting=task.Request.Formatting with {
            CensoredWords=Array.AsReadOnly(task.Request.Formatting.CensoredWords.ToArray())}}};
        var token=Begin(requestId,cancellationToken);
        lock (_gate) { _generation=task;_source.Invalidate(); }
        try
        {
            var speechTranslation = task.Request.Translation?.ModelId == task.Request.Options.ModelId;
            // Text translation uses the aligned source from the first pass.
            var sourceTask = speechTranslation ? task : task with {Request = task.Request with {Translation = null}};
            QuietIntervals? silence=null;
            var outcome=await RunObservedAsync(requestId,sourceTask,observe,token,snapshot=>
            {
                if (!speechTranslation) silence = QuietIntervals.TryRead(task.Request.Input.NormalizedWavPath, token);
                if (silence != null) snapshot = snapshot with { Checkpoint = silence.Apply(snapshot.Checkpoint) };
                lock(_gate) if(_activeId==requestId) _source.Capture(snapshot);
            }).ConfigureAwait(false);
            bool retained;GenerationSourceSnapshot? sourceSnapshot;lock(_gate) retained=_source.TryGet(task.Request.Input,task.Request.Options,out sourceSnapshot);
            JsonElement? transcript=null;
            if(outcome.Status=="succeeded" && outcome.Result is JsonElement raw)
            {
                if (!speechTranslation && task.Request.Translation is { } translation && raw.GetProperty("formattedSegments").GetArrayLength() > 0)
                {
                    if (sourceSnapshot is null) throw new InvalidDataException("Missing aligned source subtitles");
                    return await TranslateSourceAsync(requestId, task, sourceSnapshot, translation.ModelId,
                        translation.TargetLanguage, task.Request.Options.Backend, task.Request.Options.Device,
                        observe, token).ConfigureAwait(false);
                }
                if(silence!=null)raw=silence.Apply(raw);
                var formatted=HostSegments(raw.GetProperty("formattedSegments"));
                transcript=JsonSerializer.SerializeToElement(new {segments=formatted,
                    originalSegments=HostSegments(raw.GetProperty("rawSegments")),language=raw.GetProperty("outputLanguage"),speakers=Speakers(formatted,task.Request.Options.EnableDiarize),
                    timeBase="normalized-input-relative",inputIdentity=task.Request.Input},OutputJson);
            }
            return new(requestId,outcome.Status,outcome.Stage,outcome.Error,transcript,retained,outcome.ExitCode,sourceSnapshot is null?null:SourceTranscript(sourceSnapshot));
        }
        finally { End(requestId); }
    }
    public async Task<SessionResult> RetryTranslationAsync(string requestId,AudioInput currentInput,AudioSourceOptions currentOptions,
        string modelId,string targetLanguage,string backend,int device,Action<JsonElement>? observe=null,CancellationToken cancellationToken=default)
    {
        var token=Begin(requestId,cancellationToken);
        try
        {
            TranscribeAudioTask task;GenerationSourceSnapshot snapshot;
            lock(_gate)
            {
                task=_generation??throw new InvalidOperationException("No source task to resume");
                if(currentInput!=task.Request.Input || currentOptions!=task.Request.Options){_source.Invalidate();throw new InvalidOperationException("Source controls changed");}
                if(!_source.TryGet(task.Request.Input,task.Request.Options,out var retained)||retained is null)
                    throw new InvalidOperationException("No matching source checkpoint");
                snapshot=retained;
            }
            return await TranslateSourceAsync(requestId, task, snapshot, modelId, targetLanguage, backend, device,
                observe, token).ConfigureAwait(false);
        }
        finally { End(requestId); }
    }

    private async Task<SessionResult> TranslateSourceAsync(string requestId, TranscribeAudioTask task,
        GenerationSourceSnapshot snapshot, string modelId, string targetLanguage, string backend, int device,
        Action<JsonElement>? observe, CancellationToken token)
    {
        TranslateTextTask retry;
        lock (_gate) retry = _source.CreateTranslationRetry(task.CacheDirectory, task.ResourceDirectory,
            task.Request.Input, task.Request.Options, modelId, targetLanguage, backend, device);
        var translated=await RunObservedAsync(requestId,retry,observe,token,null).ConfigureAwait(false);
        if(translated.Status!="succeeded")return new(requestId,translated.Status,translated.Stage,translated.Error,null,true,translated.ExitCode,SourceTranscript(snapshot));
        JsonElement raw;lock(_gate) raw=_source.ApplyTranslationRetry(retry,translated,task.Request.Input,task.Request.Options);
        var segments=snapshot.Checkpoint.GetProperty("source").GetProperty("rawSegments");
        double end=segments.EnumerateArray().Max(v=>v.GetProperty("end").GetDouble());
        var formatted=await RunObservedAsync(requestId,new FormatSubtitlesTask(task.CacheDirectory,task.ResourceDirectory,
            new(raw,targetLanguage,end,task.Request.Formatting)),observe,token,null).ConfigureAwait(false);
        if(formatted.Status!="succeeded"||formatted.Result is null)
            return new(requestId,formatted.Status,formatted.Stage,formatted.Error,null,true,formatted.ExitCode,SourceTranscript(snapshot));
        var output=HostSegments(formatted.Result.Value.GetProperty("formattedSegments"));
        var transcript=JsonSerializer.SerializeToElement(new {segments=output,
            originalSegments=HostSegments(raw),language=targetLanguage,speakers=Speakers(output,task.Request.Options.EnableDiarize),
            timeBase="normalized-input-relative",inputIdentity=task.Request.Input},OutputJson);
        return new(requestId,"succeeded",formatted.Stage,null,transcript,true,formatted.ExitCode,SourceTranscript(snapshot));
    }
    public void Dispose(){lock(_gate){if(_disposed)return;_disposed=true;_active?.Cancel();}}
}
