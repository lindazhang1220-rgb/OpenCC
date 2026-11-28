using System.Diagnostics;
using System.Reflection;
using System.Text.Json;

namespace OpenCC.WorkerClient;

/// <summary>One ordinary request record. Reuses the caller's generation clock
/// and the existing resource/native intervals; no sampler, probe or SDK getter.</summary>
public sealed class GenerationTiming(Stopwatch clock, string startBoundary)
{
    private readonly object _gate = new();
    private readonly DateTimeOffset _startedUtc = DateTimeOffset.UtcNow;
    private readonly double _startSeconds = clock.Elapsed.TotalSeconds;
    private readonly Dictionary<string, Phase> _resources = new(StringComparer.Ordinal);
    private readonly Dictionary<string, Native> _native = new(StringComparer.Ordinal);
    private readonly List<MtTokenCall> _mtTokenCalls = [];
    private readonly HashSet<string> _mtCallIds = new(StringComparer.Ordinal);
    private readonly Dictionary<string, double> _marks = new(StringComparer.Ordinal);
    private readonly string _id = Guid.NewGuid().ToString("N");
    private object? _request;
    private string? _mtModelId;
    private object? _deployment;
    private object? _runtime;
    private string _status = "failed";
    private string? _error;
    private string? _diagnostics;
    private JsonElement? _whisperPublicTiming;
    private WorkerFailureContext? _workerFailure;
    private DateTimeOffset? _finishedUtc;
    private double? _finishedSeconds;
    private string? _endBoundary;
    private bool _resourceEventsSeen;
    private string? _observationError;
    private bool _capacityExceeded;
    private bool _saved;
    public bool HasRequest { get { lock (_gate) return _request is not null; } }
    public bool IsFinished { get { lock (_gate) return _finishedSeconds is not null; } }
    private double Now => clock.Elapsed.TotalSeconds - _startSeconds;
    public void Mark(string name) { lock (_gate) _marks[name] = Now; }
    public void Configure(WorkerTask task, string worker)
    {
        lock (_gate)
        {
            _mtModelId = task switch
            {
                TranscribeAudioTask a => a.Request.Translation?.ModelId,
                TranslateTextTask t => t.Options.ModelId,
                _ => null,
            };
            _request = task switch
            {
                TranscribeAudioTask a => new { kind = "transcribeAudio", a.Request.Input, a.Request.Options, a.Request.Translation, a.Request.Formatting } as object,
                TranslateTextTask t => new { kind = "translateText", t.InputSha256, t.Options, cueCount = t.Cues.Count },
                _ => new { kind = task.GetType().Name },
            };
            var info = new FileInfo(worker);
            _deployment = new { app = Environment.ProcessPath, appVersion = Assembly.GetEntryAssembly()?.GetCustomAttribute<AssemblyInformationalVersionAttribute>()?.InformationalVersion,
                worker, workerBytes = info.Exists ? (long?)info.Length : null, workerModifiedUtc = info.Exists ? (DateTime?)info.LastWriteTimeUtc : null,
                task.CacheDirectory, task.ResourceDirectory, workerSha256 = (string?)null,
                workerIdentityBoundary = "Exact path/stamp; SHA reused from the normal installation audit, not rehashed per request" };
        }
    }
    public void Observe(JsonElement frame)
    {
        try { ObserveCore(frame); }
        catch (Exception error) when (error is JsonException or InvalidOperationException or KeyNotFoundException or FormatException)
        { lock (_gate) _observationError = error.Message; }
    }
    private void ObserveCore(JsonElement frame)
    {
        if (frame.GetProperty("kind").GetString() != "resource") return;
        var a = frame.GetProperty("activity");
        var status = a.GetProperty("status").GetString();
        if (status is "active") return; // Never retain the byte/progress stream.
        lock (_gate)
        {
            _resourceEventsSeen = true;
            if (a.TryGetProperty("nativeTiming", out var native))
            {
                var profile = native.GetProperty("profile");
                var key = profile.GetRawText();
                if (!_native.TryGetValue(key, out var total))
                {
                    if (_native.Count >= 256) { _capacityExceeded = true; return; }
                    _native.Add(key, total = new Native(profile.Clone()));
                }
                total.Calls++;
                var succeeded = native.GetProperty("status").GetInt32() == 0;
                total.Errors += succeeded ? 0 : 1;
                if (native.GetProperty("nativeApiSeconds").ValueKind == JsonValueKind.Number && native.GetProperty("nativeApiSeconds").TryGetDouble(out var seconds)) total.NativeApiSeconds += seconds;
                else { total.MissingNativeCalls++; total.NativeApiSeconds = null; }
                if (native.GetProperty("observerJoinSeconds").ValueKind == JsonValueKind.Number && native.GetProperty("observerJoinSeconds").TryGetDouble(out var join)) total.ObserverJoinSeconds += join;
                else { total.MissingJoinCalls++; total.ObserverJoinSeconds = null; }
                if (succeeded && StringField(profile, "task") == "mt") ObserveMtTokenCall(a, native, profile);
                return;
            }
            var model = a.GetProperty("modelId").GetString()!;
            var role = a.GetProperty("role").GetString()!;
            var phase = a.GetProperty("phase").GetString()!;
            var keyPhase = model + "\0" + role + "\0" + phase;
            if (!_resources.TryGetValue(keyPhase, out var sum))
            {
                if (_resources.Count >= 512) { _capacityExceeded = true; return; }
                _resources.Add(keyPhase, sum = new Phase(model, role, phase));
            }
            sum.Intervals++;
            sum.ElapsedSeconds += a.GetProperty("elapsedSeconds").GetDouble();
            sum.Failures += status is "failed" or "cancelled" ? 1 : 0;
            if (a.TryGetProperty("bytesDone", out var bytes) && bytes.ValueKind == JsonValueKind.Number && bytes.TryGetInt64(out var done)) sum.LogicalBytes += done;
        }
    }
    private static string? StringField(JsonElement obj, string key) =>
        obj.ValueKind == JsonValueKind.Object && obj.TryGetProperty(key, out var value) && value.ValueKind == JsonValueKind.String
            ? value.GetString() : null;

    private void ObserveMtTokenCall(JsonElement activity, JsonElement timing, JsonElement profile)
    {
        if (_mtTokenCalls.Count >= 16384) { _capacityExceeded = true; return; }
        var instanceId = StringField(activity, "taskInstanceId");
        var modelId = StringField(profile, "model_id");
        var number = _mtTokenCalls.Count + 1;
        if (instanceId is not { Length: > 0 and <= 32 } || !_mtCallIds.Add(instanceId))
            _mtTokenCalls.Add(new(number, null, modelId, null, null, "invalid-or-duplicate-call-id"));
        else if (StringField(activity, "modelId") != modelId || modelId != _mtModelId)
            _mtTokenCalls.Add(new(number, instanceId, modelId, null, null, "model-mismatch"));
        else if (timing.TryGetProperty("mtTokenCount", out var count) && StringField(count, "status") == "observed" &&
            count.TryGetProperty("generatedTokens", out var rawTokens) && rawTokens.ValueKind == JsonValueKind.Number && rawTokens.TryGetUInt32(out var tokens) &&
            count.TryGetProperty("eos", out var rawEos) && rawEos.ValueKind is JsonValueKind.True or JsonValueKind.False)
            _mtTokenCalls.Add(new(number, instanceId, modelId, tokens, rawEos.GetBoolean(), "observed"));
        else
            _mtTokenCalls.Add(new(number, instanceId, modelId, null, null, "unavailable"));
    }

    private object? SnapshotMtTokens(double? fullGuiSeconds, double? downloadSeconds)
    {
        var mt = _native.Values.Where(row => StringField(row.Profile, "task") == "mt").ToArray();
        if (_mtModelId is null && mt.Length == 0) return null;
        var successes = mt.Sum(row => row.Calls - row.Errors);
        var complete = _status == "succeeded" && _mtModelId is not null && successes > 0 &&
            !_capacityExceeded && _observationError is null && _mtTokenCalls.Count == successes &&
            _mtTokenCalls.All(call => call.Status == "observed");
        long? generated = complete ? _mtTokenCalls.Sum(call => (long)call.GeneratedTokens!.Value) : null;
        double? nativeSeconds = mt.All(row => row.Errors == 0 && row.NativeApiSeconds is not null)
            ? mt.Sum(row => row.NativeApiSeconds.GetValueOrDefault()) : null;
        double? Rate(double? seconds) => generated is long tokens && seconds is double time && time > 0 && double.IsFinite(time)
            ? tokens / time : null;
        return new { schema = "OpenCC.MTGeneratedTokens/1", modelId = _mtModelId,
            countingSemantics = "Native sampled output tokens before text post-processing; prompt and stop token excluded",
            status = complete ? "complete" : "unavailable", successfulNativeCalls = successes,
            generatedTokens = generated, nativeTokensPerSecond = Rate(nativeSeconds),
            fullGuiTokensPerSecond = downloadSeconds is > 0 ? null : Rate(fullGuiSeconds),
            calls = _mtTokenCalls.ToArray() };
    }

    private sealed record MtTokenCall(int CallNumber, string? TaskInstanceId, string? ModelId,
        uint? GeneratedTokens, bool? Eos, string Status);

    public void Outcome(WorkerOutcome outcome)
    {
        lock (_gate)
        {
            _status = outcome.Status; _error = outcome.Error; _diagnostics = outcome.Diagnostics;
            if (outcome.Result is JsonElement result && result.TryGetProperty("runtimeIdentity", out var identity)) _runtime = identity.Clone();
            if (outcome.Result is JsonElement timingResult && timingResult.TryGetProperty("whisperPublicTiming", out var timing)) _whisperPublicTiming = timing.Clone();
            _marks["workerExited"] = Now;
        }
    }
    public void Fail(Exception error)
    {
        lock(_gate)
        {
            _status=error is OperationCanceledException?"cancelled":"failed";_error=error.Message;
            for(Exception? current=error;current is not null;current=current.InnerException)
                if(current is WorkerProcessException worker)
                {
                    _workerFailure=worker.Context;_diagnostics=worker.Diagnostics;
                    if(worker.Context.ExitCode is not null)_marks["workerExited"]=Now;
                    break;
                }
        }
    }
    public void Finish(string endBoundary, bool documentApplied = false)
    {
        lock (_gate)
        {
            if (_finishedSeconds is not null) return;
            _finishedSeconds = Now; _finishedUtc = DateTimeOffset.UtcNow; _endBoundary = endBoundary;
            if (documentApplied) _marks["documentApplied"] = _finishedSeconds.Value;
        }
    }
    public async Task<string> SaveAsync(string folder)
    {
        object snapshot;
        string? diagnostics;
        lock (_gate)
        {
            if (_finishedSeconds is null) throw new InvalidOperationException("Finish the actual generation before writing its record");
            if (_saved) return Path.Combine(folder, _id + ".json");
            _saved = true;
            double? Sum(string phase) => _resourceEventsSeen && _resources.Values.Any(p => p.Name == phase) ? _resources.Values.Where(p => p.Name == phase).Sum(p => p.ElapsedSeconds) : null;
            var downloadSeconds = Sum("download");
            double? fullGuiSeconds = _marks.TryGetValue("documentApplied", out var complete) ? complete : null;
            snapshot = new { schema = "OpenCC.SE.NormalGenerationTiming/1", operationId = _id, startedUtc = _startedUtc, finishedUtc = _finishedUtc,
                startBoundary, endBoundary = _endBoundary, generationSeconds = _finishedSeconds,
                exactFullGuiSeconds = fullGuiSeconds,
                status = _status, error = _error, request = _request, deployment = _deployment, runtimeIdentity = _runtime, workerFailure = _workerFailure,
                marks = new Dictionary<string,double>(_marks), preparationSeconds = Sum("preparing"), downloadSeconds,
                validationSeconds = Sum("checking"),
                mediaToolsPreparationSeconds = _marks.TryGetValue("mediaToolsReady", out var tools) ? (double?)tools : null,
                loadingSeconds = Sum("loading"), resourceIntervals = _resources.Values.ToArray(), native = _native.Values.ToArray(),
                whisperPublicTiming = _whisperPublicTiming,
                nativeStatistics = (object?)null, mtTokenStatistics = SnapshotMtTokens(fullGuiSeconds, downloadSeconds), resourcePeaks = (object?)null,
                observationError = _observationError, observationCapacityExceeded = _capacityExceeded,
                userConfirmationSeconds = _marks.TryGetValue("outputConfirmationEnd", out var confirmEnd) && _marks.TryGetValue("outputConfirmationStart", out var confirmStart) ? (double?)(confirmEnd - confirmStart) : null,
                intervalBoundary = "Preparing includes checking/downloads; do not add nested phases. Loading is Runtime::load including binding/model/session. Logical transfer/copy bytes are not network traffic.",
                performanceAcceptance = "UNVERIFIED; compare matched installed App operations; missing counters/peaks are not zero" };
            diagnostics = _diagnostics;
        }
        Directory.CreateDirectory(folder);
        var path = Path.Combine(folder, _id + ".json");
        var temporary = path + ".tmp";
        await File.WriteAllTextAsync(temporary, JsonSerializer.Serialize(snapshot, new JsonSerializerOptions(JsonSerializerDefaults.Web) { WriteIndented = true })).ConfigureAwait(false);
        File.Move(temporary, path, overwrite: true);
        if (!string.IsNullOrEmpty(diagnostics)) await File.WriteAllTextAsync(Path.Combine(folder, _id + ".worker.log"), diagnostics).ConfigureAwait(false);
        return path;
    }
    public sealed class Phase(string model, string role, string name)
    {
        public string Model { get; } = model; public string Role { get; } = role; public string Name { get; } = name;
        public long Intervals { get; set; } public long Failures { get; set; } public long LogicalBytes { get; set; } public double ElapsedSeconds { get; set; }
    }
    public sealed class Native(JsonElement profile)
    {
        public JsonElement Profile { get; } = profile;
        public long Calls { get; set; } public long Errors { get; set; }
        public long MissingNativeCalls { get; set; } public long MissingJoinCalls { get; set; }
        public double? NativeApiSeconds { get; set; } = 0; public double? ObserverJoinSeconds { get; set; } = 0;
    }
}
