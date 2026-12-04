using System.Globalization;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace OpenCC.SE.Adapter;

// Shared HostBridge create-new and exact-scope existing-document translation.
public sealed class SharedPrototypeCodec : ISharedHostCodec
{
    public object EncodeSnapshot(SeContext context)
    {
        var rows=context.Cues.Where(c=>!c.IsReferenceOnly).Select(c=>new {
            start=c.Paragraph["startMs"]?.GetValue<double>()/1000.0,end=c.Paragraph["endMs"]?.GetValue<double>()/1000.0,
            text=c.Paragraph["text"]?.GetValue<string>()}).ToArray();
        var filename=string.IsNullOrWhiteSpace(context.SubtitleFileName)?null:context.SubtitleFileName;
        var format=FormatAssessment.Capabilities(context.FormatTypeId);var metadata=FormatAssessment.Presence(context.Cues,context.Header);
        return NativeRevisionDiagnostics.Decorate(context,new {sourceSessionId=context.SessionId,documentId=context.DocumentId,documentRevision=context.DocumentRevision,selectedIndices=context.SelectedIndices,
            presentation=context.Presentation,
            outputFormat=new {id=context.FormatTypeId,name=context.Format,capabilities=new {speakerLabels=format.SpeakerLabels,styles=format.Styles}},
            metadataPresence=new {speakerLabels=metadata.SpeakerLabels,styles=metadata.Styles},
            visible=new {filename,subtitles=rows,media=new {mode="file",filePath=context.MediaPath}},
            capabilities=new {createNew=context.CanCreateNew&&context.IsEmpty&&filename is null&&!string.IsNullOrWhiteSpace(context.MediaPath),
                createNewWindow=context.CanCreateNewWindow&&!string.IsNullOrWhiteSpace(context.MediaPath),currentNewDocument=context.CanCreateCurrentDocument,safeAutoApply=context.CanAutoApply,safeAutoTranslate=context.CanAutoTranslate,translate=context.CanTranslate&&rows.Length>0,translateSelected=context.CanTranslate&&rows.Length>0&&context.SelectedIndices.Count>0,diarization=context.CanCreateNew,replace=false,undo=false}});
    }

    public ApplyCommand DecodeApply(JsonElement request,SeContext snapshot)
    {
        var payload=request.GetProperty("payload");
        var target=payload.GetProperty("target").GetString();
        if(target=="translate")return DecodeTranslation(request,payload,snapshot);
        var transcript=payload.GetProperty("transcript");
        if(!snapshot.CanCreateNew)throw new NotSupportedException("This host's structured creation path is not yet available");
        if(target=="new"&&(!snapshot.IsEmpty||!string.IsNullOrWhiteSpace(snapshot.SubtitleFileName)))
            throw new NotSupportedException("The current document is not empty");
        if(target=="new-window"&&!snapshot.CanCreateNewWindow)throw new NotSupportedException("An independent editor window is unavailable");
        if(target=="current-new-document"&&!snapshot.CanCreateCurrentDocument)throw new NotSupportedException("Native current-document generation is unavailable");
        if(target is not ("new" or "new-window" or "current-new-document"))throw new NotSupportedException("Unknown destination");
        if(payload.GetProperty("documentId").GetString()!=snapshot.DocumentId||payload.GetProperty("documentRevision").GetString()!=snapshot.DocumentRevision||
           payload.GetProperty("sourceMediaPath").GetString()!=snapshot.MediaPath)throw new InvalidOperationException("Source document or media changed");
        var identity=transcript.GetProperty("inputIdentity");
        if(identity.GetProperty("sourceSessionId").GetString()!=snapshot.SessionId||string.IsNullOrWhiteSpace(snapshot.MediaPath))throw new InvalidDataException("Worker input session differs");
        var digest=CanonicalDigest(transcript);
        if(!StringComparer.OrdinalIgnoreCase.Equals(digest,payload.GetProperty("resultDigest").GetString()))throw new InvalidDataException("Result digest differs");
        string sourceHash;double minimumStart=0;int processingAudioOrdinal;
        switch(transcript.GetProperty("timeBase").GetString())
        {
            case "normalized-input-relative":
                // Preserve the already accepted direct-WAV, zero-offset contract.
                if(identity.GetProperty("clipStartMs").GetInt64()!=0||identity.GetProperty("audioTrack").GetInt32()!=0||
                   identity.GetProperty("normalizedWavPath").GetString()!=snapshot.MediaPath)throw new InvalidDataException("Worker input identity differs");
                sourceHash=RequireHash(identity.GetProperty("normalizedSha256"));
                processingAudioOrdinal=0;
                VerifyFileHash(snapshot.MediaPath,sourceHash,"Source media changed");
                break;
            case "source-media-absolute":
                // The shared layer has already converted clip-relative times once.
                // Keep the source video and prepared PCM identities separate.
                var prepared=payload.GetProperty("preparedAudio");
                if(!SameMediaPath(prepared.GetProperty("sourcePath").GetString(),snapshot.MediaPath))throw new InvalidDataException("Prepared source differs");
                sourceHash=RequireHash(prepared.GetProperty("sourceSha256"));
                var wavPath=prepared.GetProperty("normalizedWavPath").GetString();
                var wavHash=RequireHash(prepared.GetProperty("normalizedSha256"));
                var start=prepared.GetProperty("clipStartMs").GetInt64();
                minimumStart=start/1000.0;
                var track=prepared.GetProperty("audioTrack").GetUInt32();
                if(track>int.MaxValue)throw new InvalidDataException("Processing audio ordinal is invalid");
                processingAudioOrdinal=(int)track;
                var end=prepared.GetProperty("clipEndMs");
                if(string.IsNullOrWhiteSpace(wavPath)||!Path.IsPathFullyQualified(wavPath)||start<0||start>9007199254740991L||
                   (end.ValueKind!=JsonValueKind.Null&&(end.ValueKind!=JsonValueKind.Number||!end.TryGetInt64(out var last)||last<=start||last>9007199254740991L))||
                   identity.GetProperty("normalizedWavPath").GetString()!=wavPath||
                   !StringComparer.OrdinalIgnoreCase.Equals(RequireHash(identity.GetProperty("normalizedSha256")),wavHash)||
                   identity.GetProperty("audioTrack").GetUInt32()!=track||identity.GetProperty("clipStartMs").GetInt64()!=start||
                   !SameOptionalMilliseconds(identity.GetProperty("clipEndMs"),end))throw new InvalidDataException("Prepared audio identity differs");
                VerifyFileHash(snapshot.MediaPath,sourceHash,"Source media changed");
                VerifyFileHash(wavPath,wavHash,"Prepared audio changed");
                break;
            default:throw new InvalidDataException("Unsupported result time base");
        }
        var paragraphs=DecodeGeneratedParagraphs(transcript,minimumStart);
        var operation=request.GetProperty("operationId").GetString();if(string.IsNullOrWhiteSpace(operation))throw new InvalidDataException("Missing operation identity");
        return new(snapshot.SessionId,snapshot.DocumentId,snapshot.DocumentGeneration,snapshot.DocumentRevision,snapshot.MediaPath,
            sourceHash,"video-relative-ms",operation,SeSession.ResultDigest(target,paragraphs,null),target,paragraphs,null,ProcessingAudioOrdinal:processingAudioOrdinal);
    }
    internal static ApplyCommand DecodeDesktopTranscript(JsonElement transcript,SeContext snapshot,string sourceHash,string operation)
    {
        const string target="current-new-document";
        var identity=transcript.GetProperty("inputIdentity");
        var track=identity.GetProperty("audioTrack").GetInt32();
        var start=identity.GetProperty("clipStartMs").GetInt64();
        var timeBase=transcript.GetProperty("timeBase").GetString();
        if(track<0||start<0||timeBase is not ("source-media-absolute" or "normalized-input-relative")||
           timeBase=="normalized-input-relative"&&(start!=0||track!=0))
            throw new InvalidDataException("The result does not use the verified video-relative time base.");
        var paragraphs=DecodeGeneratedParagraphs(transcript,start/1000.0);
        return new(snapshot.SessionId,snapshot.DocumentId,snapshot.DocumentGeneration,snapshot.DocumentRevision,snapshot.MediaPath,
            sourceHash,"video-relative-ms",operation,SeSession.ResultDigest(target,paragraphs,null),target,paragraphs,null,ProcessingAudioOrdinal:track);
    }
    private static JsonArray DecodeGeneratedParagraphs(JsonElement transcript,double minimumStart)
    {
        var segments=transcript.GetProperty("segments");
        if(segments.ValueKind!=JsonValueKind.Array||segments.GetArrayLength()==0)throw new InvalidDataException("Result contains no subtitles");
        var paragraphs=new JsonArray();
        foreach(var segment in segments.EnumerateArray())
        {
            var start=Time(segment.GetProperty("start"));var end=Time(segment.GetProperty("end"));
            var text=segment.GetProperty("text").GetString();
            if(start<0||start+0.000001<minimumStart||end<start||string.IsNullOrWhiteSpace(text)||text.Contains('\0'))throw new InvalidDataException("Invalid result subtitle");
            // Round at the same millisecond boundary as OpenCC's subtitle export.
            var paragraph=new JsonObject {
                ["startMs"]=Math.Floor(start*1000+0.5),
                ["endMs"]=Math.Floor(end*1000+0.5),
                ["text"]=text.Trim()
            };
            if(segment.TryGetProperty("originalText",out _))throw new NotSupportedException("OpenCC only applies single-track subtitles");
            // Match SE's existing OpenCC import: string speaker_id becomes
            // the host paragraph Actor; absent or non-string values are ignored.
            if(segment.TryGetProperty("speaker_id",out var speaker)&&speaker.ValueKind==JsonValueKind.String)
                paragraph["actor"]=speaker.GetString();
            paragraphs.Add(paragraph);
        }
        return paragraphs;
    }
    private static string RequireHash(JsonElement value)
    {
        var hash=value.GetString();
        if(hash is null||hash.Length!=64||hash.Any(c=>!char.IsAsciiHexDigit(c)))throw new InvalidDataException("Media hash missing or invalid");
        return hash.ToLowerInvariant();
    }
    private static void VerifyFileHash(string path,string expected,string message)
    {
        using var source=File.OpenRead(path);
        if(!StringComparer.OrdinalIgnoreCase.Equals(Convert.ToHexStringLower(SHA256.HashData(source)),expected))throw new HostConflictException(message);
    }
    private static bool SameOptionalMilliseconds(JsonElement a,JsonElement b)
        =>a.ValueKind==JsonValueKind.Null&&b.ValueKind==JsonValueKind.Null||
          a.ValueKind==JsonValueKind.Number&&b.ValueKind==JsonValueKind.Number&&a.TryGetInt64(out var x)&&b.TryGetInt64(out var y)&&x==y;
    private static bool SameMediaPath(string? a,string? b)
    {
        if(string.IsNullOrWhiteSpace(a)||string.IsNullOrWhiteSpace(b)||!Path.IsPathFullyQualified(a)||!Path.IsPathFullyQualified(b))return false;
        return string.Equals(Path.GetFullPath(a),Path.GetFullPath(b),OperatingSystem.IsWindows()?StringComparison.OrdinalIgnoreCase:StringComparison.Ordinal);
    }
    private static ApplyCommand DecodeTranslation(JsonElement request,JsonElement payload,SeContext snapshot)
    {
        if(!snapshot.CanTranslate)throw new NotSupportedException("This host's translation transaction is not yet available");
        var automatic=payload.TryGetProperty("automatic",out var auto)&&auto.GetBoolean();
        if(automatic&&!snapshot.CanAutoTranslate)throw new HostConflictException("Automatic subtitle translation is no longer available");
        var scope=payload.GetProperty("scope").GetString();
        if(scope is not ("all" or "selected"))throw new InvalidDataException("Explicit all or selected translation scope required");
        if(payload.GetProperty("documentId").GetString()!=snapshot.DocumentId||payload.GetProperty("documentRevision").GetString()!=snapshot.DocumentRevision)
            throw new HostConflictException("Source document changed");
        var rows=snapshot.Cues.Where(c=>!c.IsReferenceOnly).ToArray();
        if(rows.Length==0||scope=="selected"&&snapshot.SelectedIndices.Count==0)throw new NotSupportedException("No subtitles in the requested scope");
        var changes=payload.GetProperty("changes");if(changes.ValueKind!=JsonValueKind.Array||changes.GetArrayLength()==0)throw new InvalidDataException("No translation changes");
        var suppliedDigest=payload.GetProperty("resultDigest").GetString();
        if(suppliedDigest is null||suppliedDigest.Length!=64||!StringComparer.OrdinalIgnoreCase.Equals(suppliedDigest,CanonicalDigest(changes)))throw new InvalidDataException("Translation result digest differs");
        var edits=new List<TranslationEdit>();var seen=new HashSet<int>();
        foreach(var change in changes.EnumerateArray())
        {
            var index=change.GetProperty("index").GetInt32();
            if(index<0||index>=rows.Length||!seen.Add(index)||scope=="selected"&&!snapshot.SelectedIndices.Contains(index))throw new InvalidDataException("Translation row identity differs");
            var row=rows[index].Paragraph;var source=change.GetProperty("sourceText").GetString();var translated=change.GetProperty("translatedText").GetString();
            if(source!=row["text"]?.GetValue<string>()||string.IsNullOrWhiteSpace(translated)||translated.Contains('\0')||translated!=translated.TrimEnd()||
               change.GetProperty("startMs").GetInt64()!=WireMilliseconds(row,"startMs")||change.GetProperty("endMs").GetInt64()!=WireMilliseconds(row,"endMs"))
                throw new InvalidDataException("Translation source text or timing differs");
            if(change.TryGetProperty("originalText",out _))throw new NotSupportedException("OpenCC only applies single-track subtitles");
            edits.Add(new(index,source!,translated));
        }
        var required=scope=="selected"?snapshot.SelectedIndices:Enumerable.Range(0,rows.Length);
        if(!seen.SetEquals(required))throw new InvalidDataException("Translation does not cover the requested scope");
        var operation=request.GetProperty("operationId").GetString();if(string.IsNullOrWhiteSpace(operation))throw new InvalidDataException("Missing operation identity");
        return new(snapshot.SessionId,snapshot.DocumentId,snapshot.DocumentGeneration,snapshot.DocumentRevision,snapshot.MediaPath,
            suppliedDigest,"video-relative-ms",operation,SeSession.ResultDigest("translate",null,edits),"translate",null,edits,scope,AutomaticTranslation:automatic);
    }
    // UI converts the exposed seconds back with Math.round; times are non-negative.
    private static long WireMilliseconds(JsonObject paragraph,string key)
    {
        var number=paragraph[key]?.GetValue<double>()??throw new InvalidDataException("Missing source timing");
        var rounded=Math.Floor(number/1000.0*1000.0+0.5);
        if(!double.IsFinite(rounded)||rounded<0||rounded>9007199254740991d)throw new InvalidDataException("Source timing outside safe integer range");
        return checked((long)rounded);
    }
    public UndoCommand DecodeUndo(JsonElement request,SeContext snapshot)
    {
        var payload=request.GetProperty("payload");
        var documentId=payload.GetProperty("documentId").GetString();
        var revision=payload.GetProperty("documentRevision").GetString();
        var target=payload.GetProperty("targetOperationId").GetString();
        var operation=request.GetProperty("operationId").GetString();
        if(string.IsNullOrWhiteSpace(documentId)||string.IsNullOrWhiteSpace(revision)||string.IsNullOrWhiteSpace(target)||string.IsNullOrWhiteSpace(operation))
            throw new InvalidDataException("Undo identity is incomplete");
        if(documentId!=snapshot.DocumentId||revision!=snapshot.DocumentRevision)
            throw new InvalidOperationException("Undo snapshot changed");
        return new(snapshot.SessionId,documentId,revision,operation,target);
    }
    private static double Time(JsonElement value)
    {
        var ok=value.ValueKind==JsonValueKind.Number?value.TryGetDouble(out var n):double.TryParse(value.GetString(),NumberStyles.Float,CultureInfo.InvariantCulture,out n);
        if(!ok||!double.IsFinite(n)||!double.IsFinite(n*1000))throw new InvalidDataException("Invalid subtitle time");return n;
    }

    // Equivalent to the shared documentDigest's sorted-key canonical JSON for
    // the finite transcript shape; JavaScript numbers are IEEE-754 doubles.
    public static string CanonicalDigest(JsonElement value)
    {
        var output=new StringBuilder();Canonical(value,output);
        return Convert.ToHexStringLower(SHA256.HashData(Encoding.UTF8.GetBytes(output.ToString())));
    }
    private static void Canonical(JsonElement value,StringBuilder output)
    {
        switch(value.ValueKind)
        {
            case JsonValueKind.Object:
                output.Append('{');var first=true;
                foreach(var property in value.EnumerateObject().OrderBy(p=>p.Name,StringComparer.Ordinal))
                {if(!first)output.Append(',');first=false;Quote(property.Name,output);output.Append(':');Canonical(property.Value,output);}output.Append('}');break;
            case JsonValueKind.Array:
                output.Append('[');var initial=true;foreach(var element in value.EnumerateArray()){if(!initial)output.Append(',');initial=false;Canonical(element,output);}output.Append(']');break;
            case JsonValueKind.String:Quote(value.GetString()!,output);break;
            case JsonValueKind.Number:output.Append(JsNumber(value.GetDouble()));break;
            case JsonValueKind.True:output.Append("true");break;case JsonValueKind.False:output.Append("false");break;case JsonValueKind.Null:output.Append("null");break;
            default:throw new InvalidDataException("Unsupported JSON value");
        }
    }
    private static void Quote(string value,StringBuilder output)
    {
        output.Append('"');foreach(var c in value)switch(c){case '"':output.Append("\\\"");break;case '\\':output.Append("\\\\");break;
            case '\b':output.Append("\\b");break;case '\f':output.Append("\\f");break;case '\n':output.Append("\\n");break;case '\r':output.Append("\\r");break;case '\t':output.Append("\\t");break;
            default:if(c<32)output.Append("\\u").Append(((int)c).ToString("x4",CultureInfo.InvariantCulture));else output.Append(c);break;}output.Append('"');
    }
    private static string JsNumber(double number)
    {
        if(!double.IsFinite(number))throw new InvalidDataException("Invalid number");if(number==0)return "0";
        var raw=number.ToString("R",CultureInfo.InvariantCulture).ToLowerInvariant();var e=raw.IndexOf('e');if(e<0)return raw;
        var mantissa=raw[..e];var exponent=int.Parse(raw[(e+1)..],CultureInfo.InvariantCulture);
        if(exponent>=-6&&exponent<21)
        {
            var negative=mantissa[0]=='-';if(negative)mantissa=mantissa[1..];var dot=mantissa.IndexOf('.');var digits=mantissa.Replace(".","");var position=(dot<0?mantissa.Length:dot)+exponent;
            var expanded=position<=0?"0."+new string('0',-position)+digits:position>=digits.Length?digits+new string('0',position-digits.Length):digits.Insert(position,".");
            return negative?"-"+expanded:expanded;
        }
        return mantissa+"e"+(exponent>=0?"+":"")+exponent.ToString(CultureInfo.InvariantCulture);
    }
}
