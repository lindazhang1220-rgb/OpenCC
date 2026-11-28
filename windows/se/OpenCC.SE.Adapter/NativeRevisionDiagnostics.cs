using System.Runtime.CompilerServices;
using System.Security.Cryptography;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace OpenCC.SE.Adapter;

// Weak sidecar of the exact existing revision values; never part of the
// document node, SeContext equality, native observation or concurrency token.
internal sealed record NativeRevisionDiagnostics(string Schema,string SnapshotId,string SourceSessionId,string DocumentId,
    long DocumentGeneration,string DocumentRevision,string MetadataRevision,NativeRevisionDiagnostics.RevisionPart MediaPath,
    IReadOnlyList<NativeRevisionDiagnostics.RevisionPart> Fields,bool DetailsTruncated)
{
    private static readonly ConditionalWeakTable<SeContext,NativeRevisionDiagnostics> Snapshots=new();
    private static readonly JsonSerializerOptions Wire=new(JsonSerializerDefaults.Web);
    private const int MaxParts=256,MaxArrayDetails=16;
    internal sealed record RevisionPart(string Name,string Kind,string Sha256,int? Count=null,int? TextLength=null);
    internal static void Attach(SeContext context,JsonObject documentNode)
    {
        var fields=new List<RevisionPart>();var truncated=false;
        foreach(var item in documentNode)fields.Add(Summarize(item.Key,item.Value));
        void Details(string path,JsonNode? value,int depth)
        {
            if(depth>3)return;
            if(value is JsonObject obj)
                foreach(var item in obj)
                {
                    if(fields.Count>=MaxParts){truncated=true;return;}
                    var name=path+"."+item.Key;fields.Add(Summarize(name,item.Value));Details(name,item.Value,depth+1);
                }
            else if(value is JsonArray array)
            {
                for(var i=0;i<Math.Min(array.Count,MaxArrayDetails);i++)
                {
                    if(fields.Count>=MaxParts){truncated=true;return;}
                    var name=path+"["+i+"]";fields.Add(Summarize(name,array[i]));Details(name,array[i],depth+1);
                }
                if(array.Count>MaxArrayDetails)truncated=true;
            }
        }
        foreach(var item in documentNode)Details(item.Key,item.Value,0);
        Snapshots.Add(context,new("OpenCC.SE.RevisionDiagnostics/1",Guid.NewGuid().ToString("N"),context.SessionId,context.DocumentId,
            context.DocumentGeneration,context.DocumentRevision,context.MetadataRevision,
            Summarize("mediaPath",JsonValue.Create(context.MediaPath)),fields.AsReadOnly(),truncated));
    }
    private static RevisionPart Summarize(string name,JsonNode? value)
    {
        var bytes=JsonSerializer.SerializeToUtf8Bytes(value);
        var kind=value?.GetValueKind()??JsonValueKind.Null;
        var count=value switch{JsonArray array=>array.Count,JsonObject obj=>obj.Count,_=>(int?)null};
        var length=kind==JsonValueKind.String?value!.GetValue<string>().Length:(int?)null;
        return new(name,kind.ToString().ToLowerInvariant(),Convert.ToHexStringLower(SHA256.HashData(bytes)),count,length);
    }
    internal static NativeRevisionDiagnostics? Get(SeContext context)=>Snapshots.TryGetValue(context,out var item)?item:null;
    internal static object Decorate(SeContext context,object snapshot)
    {
        if(Get(context) is not {} diagnostics)return snapshot;
        var result=JsonSerializer.SerializeToNode(snapshot,Wire)!.AsObject();
        result["revisionDiagnostics"]=JsonSerializer.SerializeToNode(diagnostics,Wire);
        return result;
    }
    internal static void RecordSnapshot(string directory,int sequence,string session,string messageId,string status,SeContext? context,object? errorPayload)
    {
        if(sequence>128)return;
        try
        {
            var folder=Path.Combine(directory,"revision-snapshots");Directory.CreateDirectory(folder);
            var path=Path.Combine(folder,sequence.ToString("D3")+"-"+Guid.NewGuid().ToString("N")+".json");
            var observation=new {schema="OpenCC.SE.SnapshotObservation/1",utc=DateTime.UtcNow,sequence,messageId,status,
                sourceSessionId=session,documentId=context?.DocumentId,documentRevision=context?.DocumentRevision,
                revisionDiagnostics=context is null?null:Get(context),
                errorPayload=status=="ok"?null:Summarize("errorPayload",JsonSerializer.SerializeToNode(errorPayload,Wire))};
            using var output=new FileStream(path,FileMode.CreateNew,FileAccess.Write,FileShare.Read);
            JsonSerializer.Serialize(output,observation,Wire);
        }
        catch(Exception error) when(error is IOException or UnauthorizedAccessException or ArgumentException or JsonException or NotSupportedException or System.Security.SecurityException)
        {
            // Passive storage cannot change the existing response or guard.
        }
    }
}
