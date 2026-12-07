using System.Text.Json;

namespace OpenCC.WorkerClient;

public sealed record AudioInput(string NormalizedWavPath, string NormalizedSha256, string SourceSessionId,
    uint AudioTrack, long ClipStartMs, long? ClipEndMs);
public sealed record AudioAdvanced(string? SamplingStrategy = null, int? BestOfOrBeamSize = null, int? NThreads = null,
    float? Temperature = null, int? MaxTextCtx = null, string? InitPrompt = null, float? DiarizeThreshold = null);
public sealed record AudioSourceLanguageHint(string Language, string Provenance);
public sealed record AudioSourceOptions(string ModelId, string SourceLanguage, string Backend, int Device,
    string? VadModel = null, string? DiarModel = null, string? AlignModel = null, bool? EnableVad = null,
    bool EnableDiarize = false, uint? MaxSpeakers = null, bool? EnableForcedAlignment = null,
    string? DiarizeBackend = null, AudioAdvanced? Advanced = null,
    string? DecoderLanguage = null, AudioSourceLanguageHint? SourceLanguageHint = null);
public sealed record GenerationTranslation(string ModelId, string TargetLanguage);
public sealed record AudioFormatting
{
    public string? Density { get; init; }
    public uint? MaxLines { get; init; }
    public uint? MaxCharsPerLine { get; init; }
    public uint? MaxWordsPerLine { get; init; }
    public string TextCase { get; init; } = "none";
    public bool RemovePunctuation { get; init; }
    public IReadOnlyList<string> CensoredWords { get; init; } = [];
    public string CensorStyle { get; init; } = "middle";
}
public sealed record AudioRequest(AudioInput Input, AudioSourceOptions Options,
    GenerationTranslation? Translation, AudioFormatting Formatting);
public sealed record TranscribeAudioTask(string CacheDirectory, string ResourceDirectory, AudioRequest Request)
    : WorkerTask(CacheDirectory, ResourceDirectory);
public sealed record FormatRequest(JsonElement Segments,string Language,double MediaEnd,AudioFormatting Formatting);
public sealed record FormatSubtitlesTask(string CacheDirectory,string ResourceDirectory,FormatRequest Request)
    : WorkerTask(CacheDirectory,ResourceDirectory);

/// Source ownership remains in this dialog session even when its worker fails in MT.
public sealed record GenerationSourceSnapshot(AudioInput Input, AudioSourceOptions SourceOptions, JsonElement Checkpoint)
{
    internal static GenerationSourceSnapshot ReadAndValidate(JsonElement value, AudioRequest request)
    {
        if (value.GetProperty("timeBase").GetString() != "normalized-input-relative" ||
            value.GetProperty("input").Deserialize<AudioInput>(Wire.Json) != request.Input ||
            value.GetProperty("sourceOptions").Deserialize<AudioSourceOptions>(Wire.Json) != request.Options)
            throw new InvalidDataException("Source checkpoint belongs to a different audio/track/clip/ASR selection");
        var checkpoint = value.GetProperty("checkpoint");
        var source = checkpoint.GetProperty("source");
        var raw = source.GetProperty("rawSegments");
        var languages = source.GetProperty("segmentLanguages");
        var words = checkpoint.GetProperty("wordTimingStatus");
        if (raw.GetArrayLength() != languages.GetArrayLength() || raw.GetArrayLength() != words.GetArrayLength())
            throw new InvalidDataException("Source checkpoint has incomplete cue/language/timing metadata");
        var identity = source.GetProperty("runtimeIdentity").GetProperty("asrProfile");
        if (identity.GetProperty("model_id").GetString() != request.Options.ModelId ||
            identity.GetProperty("backend").GetString() != request.Options.Backend ||
            identity.GetProperty("device").GetInt32() != request.Options.Device)
            throw new InvalidDataException("Source checkpoint ASR profile differs from requested model/backend/device");
        foreach (var segment in raw.EnumerateArray()) ValidateSegment(segment);
        foreach (var segment in checkpoint.GetProperty("formattedSegments").EnumerateArray()) ValidateSegment(segment);
        foreach (var state in words.EnumerateArray())
            if (state.GetString() is not ("unknown" or "unavailable" or "complete" or "partial"))
                throw new InvalidDataException("Unrecognized word timing state");
        return new(request.Input, request.Options, checkpoint.Clone());
    }

    internal static void ValidateSegment(JsonElement segment)
    {
        var start = segment.GetProperty("start").GetDouble(); var end = segment.GetProperty("end").GetDouble();
        var text = segment.GetProperty("text").GetString();
        if (!double.IsFinite(start) || !double.IsFinite(end) || start < 0 || end < start || text is null || text.Contains('\0'))
            throw new InvalidDataException("Native segment has invalid text or times");
        if (segment.TryGetProperty("words", out var words))
            foreach (var word in words.EnumerateArray()) ValidateSegment(word);
    }
}

/// Explicitly invalidated when input/source controls or source runtime metadata change.
/// Translation, target language and formatting are not source-ASR identity fields.
public sealed class SourceCheckpointStore
{
    private GenerationSourceSnapshot? _snapshot;
    private string? _checkpointId;
    public void Capture(GenerationSourceSnapshot snapshot)
    {
        _snapshot = snapshot with { Checkpoint = snapshot.Checkpoint.Clone() };
        _checkpointId=Guid.NewGuid().ToString("N");
    }
    public void Invalidate() { _snapshot = null; _checkpointId=null; }

    public bool TryGet(AudioInput input, AudioSourceOptions sourceOptions, out GenerationSourceSnapshot? snapshot)
    {
        if (_snapshot is not null && (_snapshot.Input != input || _snapshot.SourceOptions != sourceOptions)) Invalidate();
        snapshot = _snapshot;
        return snapshot is not null;
    }

    public TranslateTextTask CreateTranslationRetry(string cacheDirectory,string resourceDirectory,
        AudioInput input,AudioSourceOptions sourceOptions,string mtModel,string targetLanguage,string mtBackend,int mtDevice)
    {
        if (!TryGet(input,sourceOptions,out var snapshot)) throw new InvalidOperationException("Source checkpoint is no longer valid");
        var source=snapshot!.Checkpoint.GetProperty("source");
        var raw=source.GetProperty("rawSegments").EnumerateArray().ToArray();
        var languages=source.GetProperty("segmentLanguages").EnumerateArray().Select(v=>v.GetString()!).ToArray();
        if (raw.Length==0 || languages.Length!=raw.Length || languages.Any(s=>string.IsNullOrEmpty(s)||s=="auto"))
            throw new InvalidOperationException("Source checkpoint has no complete explicit language/cue mapping for MT");
        var aligned=snapshot.Checkpoint.GetProperty("formattedSegments").EnumerateArray().ToArray();
        var cues=new List<TextCue>(aligned.Length);
        var cueLanguages=new List<string>(aligned.Length);
        int owner=0;
        foreach (var row in aligned)
        {
            var start=row.GetProperty("start").GetDouble();
            var end=row.GetProperty("end").GetDouble();
            // Formatting can split one ASR chunk into many timed phrases.
            while (owner+1<raw.Length && raw[owner].GetProperty("end").GetDouble()<=start) owner++;
            cueLanguages.Add(languages[owner]);
            cues.Add(new TextCue("source-"+cues.Count,row.GetProperty("text").GetString()!,
                Milliseconds(start),Milliseconds(end)));
        }
        return TranslateTextTask.Snapshot(cacheDirectory,resourceDirectory,
            new(mtModel,languages[0],targetLanguage,mtBackend,mtDevice),cues,cueLanguages) with {HostSourceCheckpointId=_checkpointId};
    }

    public JsonElement ApplyTranslationRetry(TranslateTextTask request,WorkerOutcome outcome,
        AudioInput currentInput,AudioSourceOptions currentSourceOptions)
    {
        if (!TryGet(currentInput,currentSourceOptions,out var snapshot) || snapshot is null || request.HostSourceCheckpointId is null ||
            request.HostSourceCheckpointId!=_checkpointId || outcome.Status!="succeeded" || outcome.Result is null)
            throw new InvalidOperationException("Only a complete matching MT result can update this source");
        var raw=snapshot.Checkpoint.GetProperty("formattedSegments").EnumerateArray().ToArray();
        var rows=outcome.Result.Value.GetProperty("cues").Deserialize<TranslatedCue[]>(Wire.Json)??[];
        if (SourceCueIdentity.Compute(request.Cues)!=request.InputSha256 ||
            outcome.Result.Value.GetProperty("inputSha256").GetString()!=request.InputSha256 || raw.Length!=rows.Length)
            throw new InvalidDataException("MT retry result belongs to a different source snapshot");
        var target=new List<object>();
        for (var index=0;index<raw.Length;index++)
        {
            var original=raw[index];var translated=rows[index];
            if (translated.Id!="source-"+index || translated.SourceText!=original.GetProperty("text").GetString() ||
                translated.StartMs!=Milliseconds(original.GetProperty("start").GetDouble()) ||
                translated.EndMs!=Milliseconds(original.GetProperty("end").GetDouble()))
                throw new InvalidDataException("MT retry changed source identity/text/times");
            // Target words have no native times. Retain exact source intervals and speaker ownership.
            target.Add(new {start=original.GetProperty("start").GetDouble(),end=original.GetProperty("end").GetDouble(),
                text=translated.TranslatedText,speaker_id=original.TryGetProperty("speaker_id",out var speaker)?speaker.GetString():null});
        }
        return JsonSerializer.SerializeToElement(target,Wire.Json);
    }

    private static long Milliseconds(double seconds)=>checked((long)Math.Round(seconds*1000,MidpointRounding.AwayFromZero));
}
