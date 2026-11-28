using System.Text;
using System.Text.Json;

namespace OpenCC.WorkerClient;

public sealed record WorkerEventContext(string? Kind,string? Phase,string? Model,string? Role,string? Status,string? Message)
{
    internal static WorkerEventContext Capture(JsonElement body)
    {
        static string? Text(JsonElement value,string name)=>value.TryGetProperty(name,out var p)&&p.ValueKind==JsonValueKind.String
            ? (p.GetString() is string text&&text.Length>1024?text[..1024]:p.GetString()):null;
        var activity=body.TryGetProperty("activity",out var a)&&a.ValueKind==JsonValueKind.Object?a:body;
        return new(Text(body,"kind"),Text(activity,"phase"),Text(activity,"modelId"),Text(activity,"role"),Text(activity,"status"),Text(body,"message"));
    }
}

public sealed record WorkerFailureContext(int ProcessId,string OperationId,int? ExitCode,bool ExitObservedBeforeCleanup,
    WorkerEventContext? LastEvent,string? StandardOutputReadError,string? StandardErrorReadError,string? CleanupError,
    bool StandardStreamsDrained=true,bool StandardOutputTruncated=false,bool StandardErrorTruncated=false)
{
    public string? ExitCodeHex=>ExitCode is int code?"0x"+unchecked((uint)code).ToString("X8"):null;
    public int StreamTailLimitCharacters=>BoundedWorkerLog.Limit;
}

/// <summary>Preserves a transport failure's bounded captured output. It does
/// not identify a native faulting instruction or convert missing calls to zero.</summary>
public sealed class WorkerProcessException(string message,Exception inner,WorkerFailureContext context,
    string standardOutput,string standardError):IOException(message+(context.ExitCodeHex is string code?" (worker exit "+code+")":""),inner)
{
    public WorkerFailureContext Context {get;}=context;
    public string StandardOutput {get;}=standardOutput;
    public string StandardError {get;}=standardError;
    public string Diagnostics=>"[stdout]\n"+StandardOutput+"\n[stderr]\n"+StandardError;
}

internal sealed class BoundedWorkerLog
{
    internal const int Limit=32768; // Same per-stream character tail as before.
    private readonly object _gate=new();
    private readonly StringBuilder _tail=new();
    public string? ReadError {get;private set;}
    public bool Truncated {get;private set;}
    public string Snapshot(){lock(_gate)return _tail.ToString();}
    public async Task<string> DrainAsync(StreamReader reader)
    {
        var buffer=new char[1024];
        try
        {
            int count;
            while((count=await reader.ReadAsync(buffer).ConfigureAwait(false))!=0)
                lock(_gate){_tail.Append(buffer,0,count);if(_tail.Length>Limit){Truncated=true;_tail.Remove(0,_tail.Length-Limit);}}
            return Snapshot();
        }
        catch(Exception error){ReadError=error.Message;throw;}
    }
}
