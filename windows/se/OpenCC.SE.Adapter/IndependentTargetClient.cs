using System.Text.Json;
using System.Text.Json.Nodes;

namespace OpenCC.SE.Adapter;

// A single owned target for an operation already recorded by the parent.
// The caller must keep the source result and tool/media leases until receipt.
internal interface IIndependentTargetClient:IDisposable
{
    Task<IndependentTargetReady> PrepareAsync(IndependentTargetBinding binding,CancellationToken token=default);
    Task<ApplyReceipt> CommitAsync(IndependentTargetBinding binding,IndependentTargetReady ready,JsonArray rows,CancellationToken token=default);
}
internal sealed class IndependentTargetClient:IIndependentTargetClient
{
    private readonly IDisposable _owner;private readonly Stream _read,_write;private readonly Reader _reader;private readonly int _targetPid;private readonly OperationObservation? _observation;
    private static readonly JsonSerializerOptions JsonOptions=new(JsonSerializerDefaults.Web);
    private IndependentTargetClient(IDisposable owner,Stream read,Stream write,int targetPid,OperationObservation? observation=null){_owner=owner;_read=read;_write=write;_targetPid=targetPid;_reader=new Reader(read);_observation=observation;}
    internal static async Task<IndependentTargetClient> StartAsync(string executable,CancellationToken token=default,OperationObservation? observation=null)
    {
        if(OperatingSystem.IsWindows())
        {
            var channel=WindowsTargetChannel.Start(executable);
            return new(channel,channel.Read,channel.Write,channel.TargetPid,observation);
        }
        if(OperatingSystem.IsMacOS())
        {
            var channel=MacTargetChannel.Start(executable);
            try{var stream=await channel.AcceptAsync(TimeSpan.FromSeconds(20),token).ConfigureAwait(false);return new(channel,stream,stream,channel.TargetPid);}
            catch{channel.Dispose();throw;}
        }
        throw new PlatformNotSupportedException();
    }
    public async Task<IndependentTargetReady> PrepareAsync(IndependentTargetBinding binding,CancellationToken token=default)
    {
        if(binding.SourcePid!=Environment.ProcessId)throw new InvalidDataException("Source process identity differs");
        if(_observation is null)await Send(new{protocolVersion=1,action="prepare",binding},token).ConfigureAwait(false);
        else await Send(new{protocolVersion=1,action="prepare",binding,observeOperation=true},token).ConfigureAwait(false);
        var reply=await Receive(token).ConfigureAwait(false);
        _observation?.ReadChild(reply);
        if(reply.GetProperty("status").GetString()!="ready")throw new InvalidOperationException("Target media preparation did not complete"+(reply.TryGetProperty("message",out var message)?": "+message.GetString():""));
        var ready=reply.GetProperty("ready").Deserialize<IndependentTargetReady>(JsonOptions)??throw new InvalidDataException("Target ready receipt missing");
        if(!ReadyMatches(binding,ready,_targetPid))throw new InvalidDataException("Target ready identity differs");return ready;
    }
    public async Task<ApplyReceipt> CommitAsync(IndependentTargetBinding binding,IndependentTargetReady ready,JsonArray rows,CancellationToken token=default)
    {
        if(!ReadyMatches(binding,ready,_targetPid)||SeSession.ResultDigest("new",rows,null)!=binding.ParagraphDigest)throw new InvalidDataException("Target commit identity differs");
        await Send(new{protocolVersion=1,action="commit",ready,paragraphs=rows},token).ConfigureAwait(false);
        var reply=await Receive(token).ConfigureAwait(false);
        _observation?.ReadChild(reply);
        if(reply.GetProperty("sourceSessionId").GetString()!=binding.SourceSessionId||reply.GetProperty("operationId").GetString()!=binding.OperationId||
           reply.GetProperty("transcriptDigest").GetString()!=binding.TranscriptDigest||reply.GetProperty("targetPid").GetInt32()!=_targetPid)throw new InvalidDataException("Target receipt identity differs");
        var receipt=reply.GetProperty("receipt").Deserialize<ApplyReceipt>(JsonOptions)??throw new InvalidDataException("Target receipt missing");
        if(receipt.OperationId!=binding.OperationId||receipt.Saved||receipt.Status!=reply.GetProperty("status").GetString())throw new InvalidDataException("Target receipt state differs");
        return receipt;
    }
    internal static bool ReadyMatches(IndependentTargetBinding binding,IndependentTargetReady ready,int pid)
        =>ready.TargetPid==pid&&ready.SourceSessionId==binding.SourceSessionId&&ready.OperationId==binding.OperationId&&ready.TranscriptDigest==binding.TranscriptDigest&&
          string.Equals(ready.MediaPath,binding.MediaPath,OperatingSystem.IsWindows()?StringComparison.OrdinalIgnoreCase:StringComparison.Ordinal)&&ready.MediaSha256==binding.MediaSha256&&ready.VideoOffsetMs==binding.VideoOffsetMs&&
          !string.IsNullOrWhiteSpace(ready.ActualToolPath)&&Path.IsPathFullyQualified(ready.ActualToolPath)&&ready.ActualToolSha256 is {Length:64}&&ready.ActualToolSha256.All(char.IsAsciiHexDigit)&&(ready.ActualToolOrigin is "host" or "managed")&&
          (!string.Equals(ready.ActualToolPath,binding.MediaToolPath,OperatingSystem.IsWindows()?StringComparison.OrdinalIgnoreCase:StringComparison.Ordinal)||StringComparer.OrdinalIgnoreCase.Equals(ready.ActualToolSha256,binding.MediaToolSha256))&&
          (ready.ActualToolOrigin!="managed"||(string.Equals(ready.ActualToolPath,binding.MediaToolPath,OperatingSystem.IsWindows()?StringComparison.OrdinalIgnoreCase:StringComparison.Ordinal)&&StringComparer.OrdinalIgnoreCase.Equals(ready.ActualToolSha256,binding.MediaToolSha256)))&&
          (binding.ProcessingAudioOrdinal.HasValue?ready.ProcessingAudioOrdinal==binding.ProcessingAudioOrdinal&&ready.ContainerAudioStreamIndex is >=0&&ready.SelectedNativeAudioId is >=0&&
              (ready.AudioBindingState==NativeAudioSelection.NativeDecodingState||binding.ProcessingAudioOrdinal==0&&ready.AudioBindingState==NativeAudioSelection.SingleStreamBoundState):ready.ProcessingAudioOrdinal is null&&ready.ContainerAudioStreamIndex is null&&ready.SelectedNativeAudioId is null&&ready.AudioBindingState is null)&&
          !string.IsNullOrWhiteSpace(ready.TargetSessionId)&&!string.IsNullOrWhiteSpace(ready.TargetDocumentId)&&!string.IsNullOrWhiteSpace(ready.TargetRevision);
    private async Task Send(object request,CancellationToken token)
    {var bytes=JsonSerializer.SerializeToUtf8Bytes(request,JsonOptions);if(bytes.Length>=16*1024*1024)throw new InvalidDataException("Target request too large");await _write.WriteAsync(bytes,token).AsTask().WaitAsync(token).ConfigureAwait(false);await _write.WriteAsync(new byte[]{10},token).AsTask().WaitAsync(token).ConfigureAwait(false);await _write.FlushAsync(token).WaitAsync(token).ConfigureAwait(false);}
    private async Task<JsonElement> Receive(CancellationToken token)
    {var bytes=await _reader.Read(token).ConfigureAwait(false)??throw new EndOfStreamException("Target channel closed");using var doc=JsonDocument.Parse(bytes);var root=doc.RootElement;if(root.GetProperty("protocolVersion").GetInt32()!=1)throw new InvalidDataException("Target protocol differs");return root.Clone();}
    public void Dispose()=>_owner.Dispose();
    private sealed class Reader(Stream stream)
    {
        private readonly byte[] _buffer=new byte[8192];private int _position,_length;
        internal async Task<byte[]?> Read(CancellationToken token)
        {
            using var bytes=new MemoryStream();while(true){if(_position==_length){_length=await stream.ReadAsync(_buffer,token).AsTask().WaitAsync(token).ConfigureAwait(false);_position=0;if(_length==0){if(bytes.Length==0)return null;throw new EndOfStreamException();}}
                var end=Array.IndexOf(_buffer,(byte)10,_position,_length-_position);var stop=end<0?_length:end;var count=stop-_position;if(bytes.Length+count>=16*1024*1024)throw new InvalidDataException("Target response too large");
                bytes.Write(_buffer,_position,count);_position=stop;if(end>=0){_position++;return bytes.ToArray();}}
        }
    }
}
