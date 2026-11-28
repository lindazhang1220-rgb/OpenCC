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
    private readonly Dictionary<string, double> _marks = new(StringComparer.Ordinal);
    private readonly string _id = Guid.NewGuid().ToString("N");
    private object? _request;
    private object? _deployment;
    private object? _runtime;
    private string _status = "failed";
    private string? _error;
    private string? _diagnostics;
    private JsonElement? _whisperPublicTiming;
    private readonly List<JsonElement> _passiveObservations = [];
    private JsonElement? _sourceObservation, _workerTransportObservation, _workerClientObservation;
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
                if (native.TryGetProperty("schema",out var schema) && schema.GetString()?.StartsWith("OpenCC.",StringComparison.Ordinal)==true)
                {
                    if (_passiveObservations.Count>=16384) {_capacityExceeded=true;return;}
                    _passiveObservations.Add(native.Clone());return;
                }
                var profile = native.GetProperty("profile");
                var key = profile.GetRawText();
                if (!_native.TryGetValue(key, out var total))
                {
                    if (_native.Count >= 256) { _capacityExceeded = true; return; }
                    _native.Add(key, total = new Native(profile.Clone()));
                }
                total.Calls++;
                total.Errors += native.GetProperty("status").GetInt32() == 0 ? 0 : 1;
                if (native.GetProperty("nativeApiSeconds").ValueKind == JsonValueKind.Number && native.GetProperty("nativeApiSeconds").TryGetDouble(out var seconds)) total.NativeApiSeconds += seconds;
                else { total.MissingNativeCalls++; total.NativeApiSeconds = null; }
                if (native.GetProperty("observerJoinSeconds").ValueKind == JsonValueKind.Number && native.GetProperty("observerJoinSeconds").TryGetDouble(out var join)) total.ObserverJoinSeconds += join;
                else { total.MissingJoinCalls++; total.ObserverJoinSeconds = null; }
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
    public void Outcome(WorkerOutcome outcome)
    {
        lock (_gate)
        {
            _status = outcome.Status; _error = outcome.Error; _diagnostics = outcome.Diagnostics;
            if (outcome.Result is JsonElement result && result.TryGetProperty("runtimeIdentity", out var identity)) _runtime = identity.Clone();
            if (outcome.Result is JsonElement timingResult && timingResult.TryGetProperty("whisperPublicTiming", out var timing)) _whisperPublicTiming = timing.Clone();
            if (outcome.Result is JsonElement observedResult)
            {
                if(observedResult.TryGetProperty("sourceObservation",out var source)) _sourceObservation=source.Clone();
                if(observedResult.TryGetProperty("workerTransportObservation",out var transport)) _workerTransportObservation=transport.Clone();
                if(observedResult.TryGetProperty("workerClientObservation",out var client)) _workerClientObservation=client.Clone();
            }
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
            snapshot = new { schema = "OpenCC.SE.NormalGenerationTiming/1", operationId = _id, startedUtc = _startedUtc, finishedUtc = _finishedUtc,
                startBoundary, endBoundary = _endBoundary, generationSeconds = _finishedSeconds,
                exactFullGuiSeconds = _marks.TryGetValue("documentApplied", out var complete) ? (double?)complete : null,
                status = _status, error = _error, request = _request, deployment = _deployment, runtimeIdentity = _runtime, workerFailure = _workerFailure,
                marks = new Dictionary<string,double>(_marks), preparationSeconds = Sum("preparing"), downloadSeconds = Sum("download"),
                validationSeconds = Sum("checking"),
                mediaToolsPreparationSeconds = _marks.TryGetValue("mediaToolsReady", out var tools) ? (double?)tools : null,
                loadingSeconds = Sum("loading"), resourceIntervals = _resources.Values.ToArray(), native = _native.Values.ToArray(),
                whisperPublicTiming = _whisperPublicTiming,
                sourceObservation=_sourceObservation, passiveObservations=_passiveObservations.ToArray(),workerTransportObservation=_workerTransportObservation,workerClientObservation=_workerClientObservation,
                nativeStatistics = (object?)null, resourcePeaks = (object?)null,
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
