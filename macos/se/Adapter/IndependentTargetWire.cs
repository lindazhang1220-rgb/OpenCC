using System.Security.Cryptography;
using System.Security.AccessControl;
using System.Security.Principal;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace OpenCC.SE.Adapter;

// The stream MUST already be authenticated by the platform target channel.
// This protocol never accepts or acts on a PID supplied only by JSON.
internal static class IndependentTargetWire
{
    private const int MaxFrame=16*1024*1024;
    private static readonly JsonSerializerOptions JsonOptions=new(JsonSerializerDefaults.Web);
    internal static async Task ServeAsync(SeSession target,IHostUiDispatcher dispatcher,Stream read,Stream write,int verifiedSourcePid,CancellationToken token=default,Func<Guid,bool>? hostVerifier=null,string? startupPrivateDirectory=null,bool closeUncommittedOnFailure=false,NativeTargetStatus? presentation=null)
    {
        var reader=new FrameReader(read);IndependentTarget? coordinator=null;string? privateDir=null;
        try
        {
            var request=await ReadObject(reader,token).ConfigureAwait(false);
            if(request.GetProperty("protocolVersion").GetInt32()!=1||request.GetProperty("action").GetString()!="prepare")throw new InvalidDataException("Expected target prepare");
            var binding=request.GetProperty("binding").Deserialize<IndependentTargetBinding>(JsonOptions)??throw new InvalidDataException("Missing target binding");
            if(binding.SourcePid!=verifiedSourcePid||verifiedSourcePid<=0||verifiedSourcePid==Environment.ProcessId)throw new UnauthorizedAccessException("Verified source identity differs");
            privateDir=startupPrivateDirectory??CreatePrivateDirectory();binding=binding with {PrivateDirectory=privateDir};
            coordinator=new IndependentTarget(target,dispatcher,binding,presentation is null?null:presentation.SetPhaseAsync);var held=coordinator;var ownedDir=privateDir;
            await dispatcher.InvokeAsync(()=>{_ = target.ReadContext();target.Disposed+=()=>{try{var settings=held.PrivateSettingsPath;held.Dispose();if(startupPrivateDirectory is null){if(settings is not null&&Path.GetDirectoryName(settings)==ownedDir&&Path.GetFileName(settings).StartsWith("settings-",StringComparison.Ordinal))File.Delete(settings);Directory.Delete(ownedDir,false);}}catch(IOException){}catch(UnauthorizedAccessException){}};return true;},token).ConfigureAwait(false);
            var ready=await coordinator.PrepareAsync(token,hostVerifier).ConfigureAwait(false);
            if(presentation is not null)await presentation.SetPhaseAsync("ready").ConfigureAwait(false);
            await Write(write,new{protocolVersion=1,status="ready",ready},token).ConfigureAwait(false);
            while(true)
            {
                var bytes=await reader.Read(token).ConfigureAwait(false);if(bytes is null)return;
                using var json=JsonDocument.Parse(bytes);var root=json.RootElement;
                if(root.GetProperty("protocolVersion").GetInt32()!=1||root.GetProperty("action").GetString()!="commit")throw new InvalidDataException("Expected target commit");
                var authorization=root.GetProperty("ready").Deserialize<IndependentTargetReady>(JsonOptions)??throw new InvalidDataException("Missing target authorization");
                var rows=JsonNode.Parse(root.GetProperty("paragraphs").GetRawText()) as JsonArray??throw new InvalidDataException("Missing target paragraphs");
                if(presentation is not null)await presentation.SetPhaseAsync("applying").ConfigureAwait(false);
                var receipt=await coordinator.CommitAsync(authorization,rows,token).ConfigureAwait(false);
                if(presentation is not null)await presentation.StopAsync().ConfigureAwait(false);
                await Write(write,new{protocolVersion=1,status=receipt.Status,sourceSessionId=binding.SourceSessionId,operationId=binding.OperationId,transcriptDigest=binding.TranscriptDigest,targetPid=Environment.ProcessId,receipt},token).ConfigureAwait(false);
            }
        }
        catch(Exception error) when(error is IOException or UnauthorizedAccessException or InvalidDataException or InvalidOperationException or NotSupportedException or JsonException)
        {
            try{await Write(write,new{protocolVersion=1,status="unknown",message=error.Message},CancellationToken.None).ConfigureAwait(false);}catch(IOException){}catch(ObjectDisposedException){}
        }
        finally
        {
            if(presentation is not null)
                try{await presentation.StopAsync().ConfigureAwait(false);}catch(Exception error){System.Diagnostics.Debug.WriteLine("OpenCC native status cleanup ended: "+error.Message);}
            // Mac startup explicitly opts in only after the existing PID/UID
            // authentication and beforeLoaded ownership checks. Send the
            // original error first. User edits and any native commit attempt
            // always leave the editor under the user's control.
            if(closeUncommittedOnFailure&&coordinator is not null)
                try{await coordinator.CloseUncommittedAsync().ConfigureAwait(false);}
                catch(Exception error){System.Diagnostics.Debug.WriteLine("OpenCC uncommitted target close skipped: "+error.Message);}
        }
        // A committed editor retains its tool lease and private settings until
        // its own normal close, including when its receipt was disconnected.
    }
    internal static string CreatePrivateDirectory()
    {
        var path=Path.Combine(Path.GetTempPath(),"opencc-se-target-"+Environment.ProcessId+"-"+Convert.ToHexStringLower(RandomNumberGenerator.GetBytes(16)));
        if(OperatingSystem.IsWindows())
        {
            var owner=WindowsIdentity.GetCurrent().User??throw new UnauthorizedAccessException("Target user identity unavailable");
            var security=new DirectorySecurity();security.SetAccessRuleProtection(true,false);security.SetOwner(owner);
            security.AddAccessRule(new FileSystemAccessRule(owner,FileSystemRights.FullControl,InheritanceFlags.ContainerInherit|InheritanceFlags.ObjectInherit,PropagationFlags.None,AccessControlType.Allow));
            new DirectoryInfo(path).Create(security);
        }
        else Directory.CreateDirectory(path,UnixFileMode.UserRead|UnixFileMode.UserWrite|UnixFileMode.UserExecute);
        if((File.GetAttributes(path)&FileAttributes.ReparsePoint)!=0)throw new IOException("Target private directory is a link");return path;
    }
    private static async Task<JsonElement> ReadObject(FrameReader reader,CancellationToken token)
    {var bytes=await reader.Read(token).ConfigureAwait(false)??throw new EndOfStreamException();using var json=JsonDocument.Parse(bytes);return json.RootElement.Clone();}
    private static async Task Write(Stream output,object value,CancellationToken token)
    {var bytes=JsonSerializer.SerializeToUtf8Bytes(value,JsonOptions);if(bytes.Length>=MaxFrame)throw new InvalidDataException("Target response too large");await output.WriteAsync(bytes,token).ConfigureAwait(false);await output.WriteAsync(new byte[]{10},token).ConfigureAwait(false);await output.FlushAsync(token).ConfigureAwait(false);}
    private sealed class FrameReader(Stream stream)
    {
        private readonly byte[] _buffer=new byte[8192];private int _position,_length;
        internal async Task<byte[]?> Read(CancellationToken token)
        {
            using var bytes=new MemoryStream();
            while(true){if(_position==_length){_length=await stream.ReadAsync(_buffer,token).ConfigureAwait(false);_position=0;if(_length==0){if(bytes.Length==0)return null;throw new EndOfStreamException();}}
                var end=Array.IndexOf(_buffer,(byte)10,_position,_length-_position);var stop=end<0?_length:end;var count=stop-_position;
                if(bytes.Length+count>=MaxFrame)throw new InvalidDataException("Target frame too large");bytes.Write(_buffer,_position,count);_position=stop;
                if(end>=0){_position++;return bytes.ToArray();}}
        }
    }
}
