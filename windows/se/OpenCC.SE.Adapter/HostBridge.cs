using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Security.Cryptography;
using System.Runtime.InteropServices;

namespace OpenCC.SE.Adapter;

public interface IHostUiDispatcher
{
    Task<T> InvokeAsync<T>(Func<T> operation,CancellationToken cancellationToken);
}

// The shared product owns the concrete mapping of its result and operation
// payloads. No alternative IPC protocol or application UI lives here.
public interface ISharedHostCodec
{
    object EncodeSnapshot(SeContext context);
    ApplyCommand DecodeApply(JsonElement request,SeContext snapshot);
    UndoCommand DecodeUndo(JsonElement request,SeContext snapshot);
}

/// <summary>HostBridge-1 over already-opened inherited streams; no process launcher.</summary>
public sealed class HostBridge(SeSession session,IHostUiDispatcher dispatcher,ISharedHostCodec? codec,
    string? diagnosticsDirectory=null,string? currentMediaObservations=null)
{
    private const int MaxFrame=16*1024*1024;
    private static readonly UTF8Encoding Utf8=new(false,true);
    private readonly HashSet<string> _seen=new(StringComparer.Ordinal);
    private SeContext? _snapshot;
    private int _diagnosticSnapshots;
    public async Task ServeAsync(Stream input,Stream output,CancellationToken cancellationToken=default)
    {
        ArgumentNullException.ThrowIfNull(input);ArgumentNullException.ThrowIfNull(output);
        if(diagnosticsDirectory is not null)session.EnableRevisionDiagnostics();
        var frames=new FrameReader(input);
        while(true)
        {
            var bytes=await frames.Read(cancellationToken).ConfigureAwait(false);if(bytes is null)return;
            using var json=JsonDocument.Parse(Utf8.GetString(bytes),new JsonDocumentOptions{MaxDepth=64});
            var root=json.RootElement;
            if(root.ValueKind!=JsonValueKind.Object||root.GetProperty("protocolVersion").GetInt32()!=1||root.GetProperty("kind").GetString()!="request")throw new InvalidDataException("Invalid HostBridge-1 frame");
            var sessionId=root.GetProperty("sessionId").GetString();var messageId=root.GetProperty("messageId").GetString();
            if(sessionId!=session.SessionId||string.IsNullOrWhiteSpace(messageId)||!_seen.Add(messageId))throw new InvalidDataException("Unknown session or duplicate message identity");
            if(_seen.Count>10000)throw new InvalidDataException("Session request limit exceeded");
            var action=root.GetProperty("action").GetString();string status;object? payload;string? diagnosticPrefix=null;OperationObservation? observation=null;SeContext? capturedSnapshot=null;
            OperationObservation? currentMediaObservation=null;string? generationRequestId=null;
            try
            {
                if(action=="apply"&&diagnosticsDirectory is not null)
                {
                    var id=root.GetProperty("operationId").GetString();
                    if(!Guid.TryParse(id,out var operation))throw new InvalidDataException("Diagnostic operation identity must be a GUID");
                    Directory.CreateDirectory(diagnosticsDirectory);diagnosticPrefix=Path.Combine(diagnosticsDirectory,operation.ToString("N"));
                    // CreateNew avoids silently overwriting evidence from another request.
                    using var raw=new FileStream(diagnosticPrefix+".request.json",FileMode.CreateNew,FileAccess.Write,FileShare.Read);raw.Write(bytes);
                    if(OperatingSystem.IsWindows())observation=new("source-host"){OperationId=id};
                }
                if(action=="snapshot")
                {
                    _snapshot=await dispatcher.InvokeAsync(session.ReadContext,cancellationToken).ConfigureAwait(false);
                    capturedSnapshot=_snapshot;
                    status="ok";payload=codec?.EncodeSnapshot(_snapshot)??_snapshot;
                }
                else if(action=="media-tool-probe")
                {
                    if(_snapshot is null){status="unsupported";payload=new{message="Source snapshot is required"};}
                    else
                    {
                        var configured=await dispatcher.InvokeAsync(()=>session.ConfiguredMediaTool(_snapshot),cancellationToken).ConfigureAwait(false);
                        if(string.IsNullOrWhiteSpace(configured)||!Path.IsPathFullyQualified(configured)||!File.Exists(configured)||!await IndependentMediaSetup.ProbeAsync(configured,cancellationToken).ConfigureAwait(false))
                        {status="ok";payload=new{usable=false,path=(string?)null,sha256=(string?)null,origin="host"};}
                        else if(root.TryGetProperty("payload",out var probePayload)&&probePayload.ValueKind==JsonValueKind.Object&&
                            probePayload.TryGetProperty("availabilityOnly",out var availabilityOnly)&&availabilityOnly.ValueKind==JsonValueKind.True)
                        {
                            // Same-window preparation only needs to decide whether to acquire a managed tool.
                            // It independently checks the configured tool before opening media.
                            status="ok";payload=new{usable=true,path=(string?)null,sha256=(string?)null,origin="host"};
                        }
                        else
                        {
                            await using var file=new FileStream(configured,FileMode.Open,FileAccess.Read,FileShare.Read,81920,true);
                            var sha=Convert.ToHexStringLower(await SHA256.HashDataAsync(file,cancellationToken).ConfigureAwait(false));
                            status="ok";payload=new{usable=true,path=configured,sha256=sha,origin="host"};
                        }
                    }
                }
                else if(action=="prepare-current-media")
                {
                    if(codec is null||_snapshot is null){status="unsupported";payload=new{message="Source snapshot is required"};}
                    else
                    {
                        var request=CurrentMediaPreparation.Decode(root);
                        if(currentMediaObservations is not null)
                        {
                            currentMediaObservation=new("source-host","current-media-request"){OperationId=request.OperationId};
                            if(root.GetProperty("payload").TryGetProperty("generationRequestId",out var diagnosticId)&&
                                diagnosticId.ValueKind==JsonValueKind.String&&Guid.TryParse(diagnosticId.GetString(),out var generationId))
                                generationRequestId=generationId.ToString("N");
                        }
                        var receipt=await CurrentMediaPreparation.RunAsync(session,_snapshot,request,dispatcher,codec,cancellationToken,currentMediaObservation).ConfigureAwait(false);
                        if(receipt.Ready)_snapshot=await dispatcher.InvokeAsync(()=>session.CurrentMediaReadyContext(request.OperationId),CancellationToken.None).ConfigureAwait(false)??_snapshot;
                        status=receipt.Ready?"ok":receipt.Status is "conflict"?"conflict":receipt.Status is "failed"?"failed":"unknown";payload=receipt;
                    }
                }
                else if(action=="query-current-media")
                {
                    var body=root.GetProperty("payload");
                    var receipt=await dispatcher.InvokeAsync(()=>session.QueryCurrentMedia(body.GetProperty("targetOperationId").GetString()??"",body.GetProperty("sourceSessionId").GetString()??"",
                        body.GetProperty("documentId").GetString()??"",body.GetProperty("documentRevision").GetString()??""),cancellationToken).ConfigureAwait(false);
                    status=receipt is null?"unknown":"ok";
                    payload=receipt is null?new{found=false,status="unknown",receipt=(object?)null}:new{found=true,status=receipt.Status,receipt=(object?)receipt};
                }
                else if(action=="query-apply")
                {
                    var query=root.GetProperty("payload");
                    var operation=query.GetProperty("targetOperationId").GetString();
                    if(string.IsNullOrWhiteSpace(operation))throw new InvalidDataException("Missing operation identity");
                    if(_snapshot is null||!query.TryGetProperty("sourceSessionId",out var sourceSession)||sourceSession.ValueKind!=JsonValueKind.String||sourceSession.GetString()!=session.SessionId)
                    {status="unknown";payload=new{found=false,status="unknown",message="Original session cannot be confirmed"};}
                    else
                    {
                        var receipt=await dispatcher.InvokeAsync(()=>session.QueryApply(operation),cancellationToken).ConfigureAwait(false);
                        status="ok";
                        // A missing in-memory entry is not proof that an earlier
                        // dispatch never reached a different or lost session.
                        payload=receipt is null?new{found=false,status="unknown",receipt=(object?)null}:
                            new{found=true,status=receipt.Status is "applied" or "in_progress"?receipt.Status:"unknown",receipt=(object?)new {
                                operationId=receipt.OperationId,displayed=receipt.Status=="applied",persisted=receipt.Saved,receipt.Status,receipt.Message,
                                afterRevision=receipt.AfterRevision,undoAvailable=receipt.Status=="applied"&&receipt.Undo=="host-native",
                                saveAsRequired=receipt.SaveAsRequired,suggestedFileName=receipt.SuggestedFileName,afterDocumentId=receipt.AfterDocumentId,
                                destinationDocumentId=receipt.DestinationDocumentId,destinationRevision=receipt.DestinationRevision}};
                    }
                }
                else if(action=="apply"||action=="undo")
                {
                    if(codec is null||_snapshot is null){status="unsupported";payload=new{message="Shared result mapping is not bound"};}
                    else
                    {
                        var snapshot=_snapshot;
                        // Decode and verify media hashes on the bridge worker, not
                        // the host UI thread. Apply still rechecks the live host
                        // session/document on the UI dispatcher immediately before mutation.
                        // Windows: retain a read-only source handle through the
                        // final hash and host mutation, preventing ordinary
                        // writers/replacement during this short commit window.
                        // This is not a preparation-to-apply lease, and Unix
                        // sharing semantics are different, so never infer one.
                        using var sourceGuard=action=="apply"&&OperatingSystem.IsWindows()&&
                            (root.GetProperty("payload").GetProperty("target").GetString() is "new-window" or "new" or "current-new-document")&&
                            !string.IsNullOrWhiteSpace(snapshot.MediaPath)
                                ?new FileStream(snapshot.MediaPath,FileMode.Open,FileAccess.Read,FileShare.Read):null;
                        ApplyCommand? command=null;
                        if(action=="apply")
                        {
                            observation?.Count("decodeCalls");
                            using(observation?.Measure("decode"))command=codec.DecodeApply(root,snapshot);
                        }
                        ApplyReceipt receipt;
                        if(action=="apply"&&command!.Mode=="new-window"&&!session.FixtureMediaPreparation)
                        {
                            var body=root.GetProperty("payload");var tool=body.GetProperty("mediaTool");
                            var toolPath=tool.GetProperty("path").GetString()??throw new InvalidDataException("Managed media tool path missing");
                            var toolSha=tool.GetProperty("sha256").GetString()??throw new InvalidDataException("Media tool identity missing");
                            var origin=tool.GetProperty("origin").GetString();
                            if(!Path.IsPathFullyQualified(toolPath)||!File.Exists(toolPath)||toolSha.Length!=64||!toolSha.All(char.IsAsciiHexDigit))throw new InvalidDataException("Media tool identity is invalid");
                            if(origin=="managed")
                            {
                                if(tool.GetProperty("sourceSessionId").GetString()!=snapshot.SessionId||tool.GetProperty("operationId").GetString()!=root.GetProperty("operationId").GetString())throw new InvalidDataException("Managed media lease session or operation differs");
                                if(!StringComparer.OrdinalIgnoreCase.Equals(toolSha,ExpectedToolSha()))throw new InvalidDataException("Managed media tool differs from published platform identity");
                            }
                            else if(origin=="host")
                            {
                                var configured=await dispatcher.InvokeAsync(()=>session.ConfiguredMediaTool(snapshot),cancellationToken).ConfigureAwait(false);
                                if(!string.Equals(configured,toolPath,OperatingSystem.IsWindows()?StringComparison.OrdinalIgnoreCase:StringComparison.Ordinal))throw new InvalidDataException("Host media tool changed");
                            }
                            else throw new InvalidDataException("Unknown media tool origin");
                            var transcriptDigest=body.GetProperty("resultDigest").GetString()??throw new InvalidDataException("Result identity missing");
                            using var toolGuard=OperatingSystem.IsWindows()?new FileStream(toolPath,FileMode.Open,FileAccess.Read,FileShare.Read):null;
                            var leaseChecks=0;
                            async Task<bool> MediaLease(CancellationToken ct)
                            {
                                if(OperatingSystem.IsWindows())return sourceGuard is not null;
                                if(Interlocked.Increment(ref leaseChecks)==1)return true; // DecodeApply just verified the source hash.
                                await using var media=new FileStream(snapshot.MediaPath!,FileMode.Open,FileAccess.Read,FileShare.Read,81920,true);
                                var actual=Convert.ToHexStringLower(await SHA256.HashDataAsync(media,ct).ConfigureAwait(false));
                                return StringComparer.OrdinalIgnoreCase.Equals(actual,command.InputIdentity);
                            }
                            async Task<IIndependentTargetClient> StartTarget(CancellationToken ct)
                                =>await IndependentTargetClient.StartAsync(Environment.ProcessPath??throw new InvalidOperationException("Host executable path unavailable"),ct,observation).ConfigureAwait(false);
                            receipt=await session.ApplyIndependentAsync(snapshot,command,transcriptDigest,toolPath,toolSha,dispatcher,StartTarget,MediaLease,cancellationToken,observation).ConfigureAwait(false);
                        }
                        else if(action=="apply"&&command!.Mode=="new-window")receipt=await session.ApplyWithMediaAsync(snapshot,command,dispatcher,cancellationToken).ConfigureAwait(false);
                        else if(action=="apply")receipt=await dispatcher.InvokeAsync(()=>session.Apply(snapshot,command!),cancellationToken).ConfigureAwait(false);
                        else receipt=await dispatcher.InvokeAsync(()=>session.Undo(codec.DecodeUndo(root,snapshot)),cancellationToken).ConfigureAwait(false);
                        // The shared UI currently interprets ok as saved. SE has
                        // displayed the result but has not saved it yet.
                        status=receipt.Status switch{"applied" or "undone" when !receipt.Saved=>"unknown","applied" or "undone"=>"ok","conflict"=>"conflict","unsupported"=>"unsupported",_=>"unknown"};
                        payload=new {operationId=receipt.OperationId,displayed=receipt.Status is "applied" or "undone",persisted=receipt.Saved,receipt.Status,receipt.Message,
                            afterRevision=receipt.AfterRevision,undoAvailable=receipt.Status=="applied"&&receipt.Undo=="host-native",
                            saveAsRequired=receipt.SaveAsRequired,suggestedFileName=receipt.SuggestedFileName,afterDocumentId=receipt.AfterDocumentId,
                            destinationDocumentId=receipt.DestinationDocumentId,destinationRevision=receipt.DestinationRevision};
                    }
                }
                else {status="unsupported";payload=new{message="Unsupported action"};}
            }
            catch(OperationCanceledException) when(cancellationToken.IsCancellationRequested)
            {
                // A cancelled transport has no response frame. Retain only a
                // clearly marked terminal diagnostic in the existing slot.
                if(diagnosticPrefix is not null&&observation is not null)
                {
                    try{using var cancelledRecord=new FileStream(diagnosticPrefix+".response.json",FileMode.CreateNew,FileAccess.Write,FileShare.Read);cancelledRecord.Write(JsonSerializer.SerializeToUtf8Bytes(new{
                        kind="diagnostic-terminal",sessionId,messageId,status="cancelled",responseCreated=false,
                        operationDiagnostics=observation.Envelope("cancelled")}));}
                    catch(IOException){}catch(UnauthorizedAccessException){}
                }
                throw;
            }
            catch(HostConflictException error){status="conflict";payload=new{message=error.Message};}
            catch(NotSupportedException error){status="unsupported";payload=new{message=error.Message};}
            catch(Exception error){status="failed";payload=new{message=error.Message};}
            if(action=="snapshot"&&diagnosticsDirectory is not null)
                NativeRevisionDiagnostics.RecordSnapshot(diagnosticsDirectory,++_diagnosticSnapshots,session.SessionId,messageId,status,capturedSnapshot,status=="ok"?null:payload);
            var response=JsonSerializer.SerializeToUtf8Bytes(new {protocolVersion=1,kind="response",sessionId,messageId,status,payload},new JsonSerializerOptions(JsonSerializerDefaults.Web));
            if(response.Length+1>MaxFrame)throw new InvalidDataException("Host response exceeds frame limit");
            if(diagnosticPrefix is not null)
            {
                var diagnosticResponse=response;
                if(observation is not null){var record=JsonNode.Parse(response)!.AsObject();record["operationDiagnostics"]=JsonSerializer.SerializeToNode(observation.Envelope(status));diagnosticResponse=JsonSerializer.SerializeToUtf8Bytes(record);}
                using var recorded=new FileStream(diagnosticPrefix+".response.json",FileMode.CreateNew,FileAccess.Write,FileShare.Read);recorded.Write(diagnosticResponse);
            }
            await output.WriteAsync(response,cancellationToken).ConfigureAwait(false);await output.WriteAsync(new byte[]{10},cancellationToken).ConfigureAwait(false);await output.FlushAsync(cancellationToken).ConfigureAwait(false);
            if(currentMediaObservation is not null&&currentMediaObservations is not null)
                TryRecordCurrentMedia(currentMediaObservations,currentMediaObservation,generationRequestId,status);
        }
    }
    internal static void TryRecordCurrentMedia(string directory,OperationObservation observation,string? generationRequestId,string status)
    {
        if(!Guid.TryParse(observation.OperationId,out var operation))return;
        try
        {
            Directory.CreateDirectory(directory);
            if((File.GetAttributes(directory)&FileAttributes.ReparsePoint)!=0)return;
            using var file=new FileStream(Path.Combine(directory,operation.ToString("N")+".current-media.timing.json"),
                FileMode.CreateNew,FileAccess.Write,FileShare.Read);
            file.Write(JsonSerializer.SerializeToUtf8Bytes(new{
                schema="OpenCC.SE.CurrentMediaObservation/1",operationId=operation.ToString("N"),
                generationRequestId,timing=observation.Snapshot(status)}));
        }
        catch(Exception error) when(error is IOException or UnauthorizedAccessException or ArgumentException or NotSupportedException or System.Security.SecurityException){}
    }
    internal static string ExpectedToolSha()
    {
        if(OperatingSystem.IsWindows()&&RuntimeInformation.OSArchitecture==Architecture.X64)return "3256173f3f8bffd7df12227c68adf68025edb1832273a9530688a7bb1ed8edec";
        if(OperatingSystem.IsMacOS()&&RuntimeInformation.OSArchitecture==Architecture.Arm64)return "591260c945d0eef150e3bf82b0ef988bd36a9cecc18ff05d6679617159f0a95e";
        throw new PlatformNotSupportedException("Published media tool unavailable for this platform");
    }
    private sealed class FrameReader(Stream input)
    {
        private readonly byte[] _buffer=new byte[8192];private int _position,_length;
        public async Task<byte[]?> Read(CancellationToken token)
        {
            using var bytes=new MemoryStream();
            while(true)
            {
                if(_position==_length){_length=await input.ReadAsync(_buffer,token).ConfigureAwait(false);_position=0;if(_length==0){if(bytes.Length==0)return null;throw new EndOfStreamException("Incomplete host request");}}
                var newline=Array.IndexOf(_buffer,(byte)10,_position,_length-_position);
                var end=newline<0?_length:newline;var count=end-_position;
                if(bytes.Length+count>MaxFrame-1)throw new InvalidDataException("Host request exceeds frame limit");
                bytes.Write(_buffer,_position,count);_position=end;
                if(newline>=0){_position++;return bytes.ToArray();}
            }
        }
    }
}
