using System.Reflection;
using System.Security.Cryptography;
using System.Text.Json;

namespace OpenCC.SE.Adapter;

internal sealed record CurrentMediaReceipt(string Schema,string OperationId,string Status,bool Ready,bool ReusedCurrentMedia,
    string SourceSessionId,string? AfterDocumentId,string? AfterRevision,object? InputMedia,object? Snapshot,string? Message=null);
internal sealed record CurrentMediaRequest(string OperationId,string DocumentId,string DocumentRevision,string Path,JsonElement? MediaTool,string Fingerprint);
internal sealed class CurrentMediaEntry(CurrentMediaRequest request,CurrentMediaReceipt receipt)
{
    internal CurrentMediaRequest Request=request;
    internal CurrentMediaReceipt Receipt=receipt;
    internal SeContext? ReadyContext;
}

internal static class CurrentMediaPreparation
{
    internal static bool SamePath(string? a,string? b)=>!string.IsNullOrWhiteSpace(a)&&!string.IsNullOrWhiteSpace(b)&&
        string.Equals(Path.GetFullPath(a),Path.GetFullPath(b),OperatingSystem.IsWindows()?StringComparison.OrdinalIgnoreCase:StringComparison.Ordinal);
    internal static CurrentMediaRequest Decode(JsonElement root)
    {
        var operation=root.GetProperty("operationId").GetString();var payload=root.GetProperty("payload");
        var path=payload.GetProperty("path").GetString();
        var document=payload.GetProperty("documentId").GetString();var revision=payload.GetProperty("documentRevision").GetString();
        if(!Guid.TryParse(operation,out _)||string.IsNullOrWhiteSpace(path)||!Path.IsPathFullyQualified(path)||string.IsNullOrWhiteSpace(document)||string.IsNullOrWhiteSpace(revision))
            throw new InvalidDataException("Current-media preparation identity is incomplete");
        return new(operation!,document,revision,Path.GetFullPath(path),payload.TryGetProperty("mediaTool",out var tool)?tool.Clone():null,SharedPrototypeCodec.CanonicalDigest(payload));
    }

    internal static async Task<CurrentMediaReceipt> RunAsync(SeSession session,SeContext snapshot,CurrentMediaRequest request,IHostUiDispatcher dispatcher,ISharedHostCodec codec,CancellationToken token,OperationObservation? observation=null)
    {
        var start=await dispatcher.InvokeAsync(()=>session.BeginCurrentMedia(snapshot,request),token).ConfigureAwait(false);
        if(!start.Owner)return start.Entry.Receipt;
        var entry=start.Entry;var opened=false;
        try
        {
            await using var source=new FileStream(request.Path,FileMode.Open,FileAccess.Read,FileShare.Read,81920,true);
            var hash=Convert.ToHexStringLower(await SHA256.HashDataAsync(source,token).ConfigureAwait(false));source.Position=0;
            var (beforeRevision,reuse)=await dispatcher.InvokeAsync(()=>session.CaptureCurrentMediaInput(snapshot,request.Path),token).ConfigureAwait(false);
            observation?.Count("reusedPlayer",reuse?1:0);
            if(!reuse)
            {
                await EnsureToolAsync(session,snapshot,request,dispatcher,token).ConfigureAwait(false);
                IDisposable? openTiming=null;
                try
                {
                    var native=await dispatcher.InvokeAsync(()=>
                    {
                        session.CheckCurrentMediaSource(snapshot);opened=true;
                        openTiming=observation?.Measure("VideoOpenFile");
                        return NativeMediaOpen.StartForCurrentSource(session.ViewModel,request.Path);
                    },token).ConfigureAwait(false);
                    // Once native open is dispatched, transport cancellation cannot
                    // undo it. Finish its ledger independently so a later query can
                    // recover the same receipt without opening media a second time.
                    await native.WaitAsync(TimeSpan.FromSeconds(45)).ConfigureAwait(false);
                }
                finally{openTiming?.Dispose();}
                observation?.Count("nativeOpenCompleted");
            }
            if(!OperatingSystem.IsWindows())
            {
                source.Position=0;
                if(Convert.ToHexStringLower(await SHA256.HashDataAsync(source,CancellationToken.None).ConfigureAwait(false))!=hash)
                    throw new HostConflictException("Input media changed while associating it with Subtitle Edit");
            }
            return await dispatcher.InvokeAsync(()=>
            {
                var after=session.CheckCurrentMediaPrepared(snapshot,beforeRevision,reuse,request.Path);
                entry.ReadyContext=after;
                return session.FinishCurrentMedia(entry,new("OpenCC.SE.CurrentMediaReady/1",request.OperationId,"ready",true,reuse,session.SessionId,
                    after.DocumentId,after.DocumentRevision,new{filePath=request.Path,sha256=hash},codec.EncodeSnapshot(after)));
            },CancellationToken.None).ConfigureAwait(false);
        }
        catch(Exception error)
        {
            var status=error is HostConflictException?"conflict":opened?"unknown":"failed";
            return await dispatcher.InvokeAsync(()=>session.FinishCurrentMedia(entry,entry.Receipt with{Status=status,Message=error.Message}),CancellationToken.None).ConfigureAwait(false);
        }
    }

    private static async Task EnsureToolAsync(SeSession session,SeContext snapshot,CurrentMediaRequest request,IHostUiDispatcher dispatcher,CancellationToken token)
    {
        var configured=await dispatcher.InvokeAsync(()=>session.ConfiguredMediaTool(snapshot),token).ConfigureAwait(false);
        if(!string.IsNullOrWhiteSpace(configured)&&Path.IsPathFullyQualified(configured)&&File.Exists(configured)&&
            await IndependentMediaSetup.ProbeAsync(configured,token).ConfigureAwait(false))return;
        var tool=request.MediaTool??throw new InvalidDataException("A published media-tool lease is required to prepare the selected input");
        var path=tool.GetProperty("path").GetString();var sha=tool.GetProperty("sha256").GetString();
        if(tool.GetProperty("schema").GetString()!="OpenCC.MediaToolLease/1"||tool.GetProperty("origin").GetString()!="managed"||
            tool.GetProperty("sourceSessionId").GetString()!=session.SessionId||tool.GetProperty("operationId").GetString()!=request.OperationId||
            string.IsNullOrWhiteSpace(tool.GetProperty("leaseId").GetString())||string.IsNullOrWhiteSpace(path)||!Path.IsPathFullyQualified(path)||
            !string.Equals(sha,HostBridge.ExpectedToolSha(),StringComparison.OrdinalIgnoreCase))throw new InvalidDataException("Published media-tool lease identity differs");
        var file=new FileStream(path,FileMode.Open,FileAccess.Read,FileShare.Read,81920,true);
        try
        {
            if(!string.Equals(Convert.ToHexStringLower(await SHA256.HashDataAsync(file,token).ConfigureAwait(false)),sha,StringComparison.OrdinalIgnoreCase)||
                !await IndependentMediaSetup.ProbeAsync(path,token).ConfigureAwait(false))throw new InvalidDataException("Published media tool failed verification");
            file.Position=0;
            await dispatcher.InvokeAsync(()=>
            {
                session.CheckCurrentMediaSource(snapshot);
                // Use the native runtime setter. Do not redirect the source's
                // settings file or create target/private-window preferences.
                var helper=ReflectionAccess.HostType(session.ViewModel,"Nikse.SubtitleEdit.Logic.Media.FfmpegHelper");
                ReflectionAccess.Call(null,ReflectionAccess.Method(helper,"SetFfmpegPath",1,true),path);
                if(!SamePath(NativeFfmpeg.ConfiguredPath(session.ViewModel),path))throw new InvalidOperationException("Native media tool binding failed");
                session.RetainCurrentMediaTool(file);return true;
            },token).ConfigureAwait(false);
        }
        catch{file.Dispose();throw;}
    }
}
