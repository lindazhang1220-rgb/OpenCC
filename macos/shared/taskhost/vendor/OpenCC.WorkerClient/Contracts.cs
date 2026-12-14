using System.Buffers.Binary;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using System.Text.Json.Serialization;

namespace OpenCC.WorkerClient;

public sealed record TextCue(string Id, string Text, long StartMs, long EndMs);
public sealed record TranslatedCue(string Id, string SourceText, string TranslatedText, long StartMs, long EndMs);
public sealed record TextTranslationOptions(string ModelId, string SourceLanguage, string TargetLanguage, string Backend, int Device);

[JsonPolymorphic(TypeDiscriminatorPropertyName = "kind")]
[JsonDerivedType(typeof(InspectTask), "inspect")]
[JsonDerivedType(typeof(TranslateTextTask), "translateText")]
[JsonDerivedType(typeof(TranscribeAudioTask), "transcribeAudio")]
[JsonDerivedType(typeof(FormatSubtitlesTask), "formatSubtitles")]
[JsonDerivedType(typeof(ResourceSourcesTask), "resourceSources")]
[JsonDerivedType(typeof(UrlToolArchiveTask), "urlToolArchive")]
[JsonDerivedType(typeof(LiveModelResourcesTask), "liveModelResources")]
[JsonDerivedType(typeof(LiveRecordingResourcesTask), "liveRecordingResources")]
[JsonDerivedType(typeof(LiveRecordingAlignmentTask), "liveRecordingAlignment")]
public abstract record WorkerTask(string CacheDirectory, string ResourceDirectory);
public sealed record InspectTask(string CacheDirectory, string ResourceDirectory) : WorkerTask(CacheDirectory, ResourceDirectory);
public sealed record UrlToolArchiveTask(string CacheDirectory, string ResourceDirectory, string Mode) : WorkerTask(CacheDirectory, ResourceDirectory);
public sealed record LiveModelAsset(string FileName, ulong Bytes, string Sha256);
public sealed record LiveModelIdentity(string ModelId, string FileName, ulong Bytes, string Sha256,
    [property: JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)] IReadOnlyList<LiveModelAsset>? Sidecars = null);
public sealed record LiveRecordingResourcesTask(string CacheDirectory, string ResourceDirectory, string Language)
    : WorkerTask(CacheDirectory, ResourceDirectory);
public sealed record LiveRecordingAlignmentTask(string CacheDirectory, string ResourceDirectory, JsonElement Request)
    : WorkerTask(CacheDirectory, ResourceDirectory);
public sealed record LiveModelResourcesTask(string CacheDirectory, string ResourceDirectory,
    IReadOnlyList<LiveModelIdentity> Models, bool Prepare) : WorkerTask(CacheDirectory, ResourceDirectory);
public sealed record ResourceSourcesTask(string CacheDirectory, string ResourceDirectory, string? Mode = null, bool Probe = false) : WorkerTask(CacheDirectory, ResourceDirectory);
public sealed record TranslateTextTask(string CacheDirectory, string ResourceDirectory, string InputSha256,
    TextTranslationOptions Options, IReadOnlyList<TextCue> Cues) : WorkerTask(CacheDirectory, ResourceDirectory)
{
    public IReadOnlyList<string>? SourceLanguages { get; init; }
    [JsonIgnore]
    internal string? HostSourceCheckpointId { get; init; }
    public static TranslateTextTask Snapshot(string cacheDirectory, string resourceDirectory,
        TextTranslationOptions options, IEnumerable<TextCue> cues, IEnumerable<string>? sourceLanguages = null)
    {
        var snapshot = cues.ToArray();
        return new(cacheDirectory, resourceDirectory, SourceCueIdentity.Compute(snapshot), options, Array.AsReadOnly(snapshot))
        { SourceLanguages = sourceLanguages is null ? null : Array.AsReadOnly(sourceLanguages.ToArray()) };
    }
}

public static class SourceCueIdentity
{
    public static string Compute(IReadOnlyList<TextCue> cues)
    {
        using var hash = IncrementalHash.CreateHash(HashAlgorithmName.SHA256);
        hash.AppendData("OpenCC.SourceCues/1\0"u8);
        Span<byte> number = stackalloc byte[8];
        BinaryPrimitives.WriteUInt64LittleEndian(number, (ulong)cues.Count);
        hash.AppendData(number);
        foreach (var cue in cues)
        {
            foreach (var value in new[] { cue.Id, cue.Text })
            {
                var bytes = Encoding.UTF8.GetBytes(value);
                BinaryPrimitives.WriteUInt64LittleEndian(number, (ulong)bytes.Length);
                hash.AppendData(number);
                hash.AppendData(bytes);
            }
            BinaryPrimitives.WriteInt64LittleEndian(number, cue.StartMs); hash.AppendData(number);
            BinaryPrimitives.WriteInt64LittleEndian(number, cue.EndMs); hash.AppendData(number);
        }
        return Convert.ToHexStringLower(hash.GetHashAndReset());
    }
}

public sealed record WorkerOutcome(string Status, string Stage, string? Error, JsonElement? Result,
    IReadOnlyList<TranslatedCue> PartialCues, string Diagnostics, int ExitCode, GenerationSourceSnapshot? SourceCheckpoint = null);

public sealed record WorkerClientOptions
{
    public TimeSpan ConnectTimeout { get; init; } = TimeSpan.FromSeconds(15);
    public TimeSpan CancellationGrace { get; init; } = TimeSpan.FromSeconds(30);
    public TimeSpan ExitTimeout { get; init; } = TimeSpan.FromSeconds(10);
}

internal static class Wire
{
    public const int Version = 2;
    public const int MaxFrameBytes = 16 * 1024 * 1024;
    public static readonly JsonSerializerOptions Json = new(JsonSerializerDefaults.Web)
    {
        PropertyNameCaseInsensitive = false,
        UnmappedMemberHandling = JsonUnmappedMemberHandling.Disallow,
        MaxDepth = 64,
    };
}
