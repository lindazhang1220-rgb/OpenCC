using System.Diagnostics;
using System.Net.Sockets;
using System.Text.Json;

namespace OpenCC.SE.Adapter;

// Uses the same HostBridge-1 requests as Windows, over the shared Mac contract.
// The caller must have verified executable identity before Start.
internal sealed class MacChild : IHostChild
{
    private readonly MacHostChannel _channel;
    private readonly Process _process;
    private readonly CancellationTokenSource _cancel=new();
    private NetworkStream? _stream;
    private int _disposed;
    public bool HasExited {get {try{return _process.HasExited;}catch(InvalidOperationException){return true;}}}

    private MacChild(MacHostChannel channel,Process process,byte[] hello,SeSession session,IHostUiDispatcher dispatcher,ISharedHostCodec codec,string? diagnosticsDirectory)
    {
        _channel=channel;_process=process;
        _=Task.Run(async()=>
        {
            try
            {
                var peer=await _channel.AcceptVerifiedAsync(_process.Id,TimeSpan.FromSeconds(10),_cancel.Token).ConfigureAwait(false);
                var stream=new NetworkStream(peer,true);Interlocked.Exchange(ref _stream,stream);
                if(_cancel.IsCancellationRequested){stream.Dispose();return;}
                await stream.WriteAsync(hello,_cancel.Token).ConfigureAwait(false);
                await stream.WriteAsync(new byte[]{10},_cancel.Token).ConfigureAwait(false);
                await stream.FlushAsync(_cancel.Token).ConfigureAwait(false);
                await new HostBridge(session,dispatcher,codec,diagnosticsDirectory).ServeAsync(stream,stream,_cancel.Token).ConfigureAwait(false);
            }
            catch(Exception error) when(error is IOException or OperationCanceledException or ObjectDisposedException or InvalidDataException or UnauthorizedAccessException or System.ComponentModel.Win32Exception or SocketException)
            {Debug.WriteLine($"OpenCC Mac host channel closed: {error.Message}");}
            finally {Interlocked.Exchange(ref _stream,null)?.Dispose();_channel.Dispose();}
        });
    }

    internal static MacChild Start(string executable,byte[] contextUtf8,SeSession session,IHostUiDispatcher dispatcher,ISharedHostCodec codec,string? diagnosticsDirectory=null)
    {
        if(!OperatingSystem.IsMacOS())throw new PlatformNotSupportedException();
        if(contextUtf8.Length==0||contextUtf8.Length>2*1024*1024)throw new InvalidDataException("Startup context too large");
        using var context=JsonDocument.Parse(contextUtf8);
        if(context.RootElement.ValueKind!=JsonValueKind.Object||context.RootElement.GetProperty("sessionId").GetString()!=session.SessionId||
           context.RootElement.GetProperty("source").GetString()!="Subtitle Edit")throw new InvalidDataException("Startup context identity differs");
        var hello=JsonSerializer.SerializeToUtf8Bytes(new {protocolVersion=1,kind="hello",sessionId=session.SessionId,context=context.RootElement});
        if(hello.Length+1>2*1024*1024)throw new InvalidDataException("Startup hello too large");
        var channel=MacHostChannel.Create();Process? process=null;
        try
        {
            var info=new ProcessStartInfo(executable){UseShellExecute=false,WorkingDirectory=Path.GetDirectoryName(executable)!};
            info.ArgumentList.Add("--mac-host-socket");info.ArgumentList.Add(channel.SocketPath);
            info.ArgumentList.Add("--mac-host-parent");info.ArgumentList.Add(Environment.ProcessId.ToString(System.Globalization.CultureInfo.InvariantCulture));
            info.ArgumentList.Add("--mac-session");info.ArgumentList.Add(session.SessionId);
            process=Process.Start(info)??throw new InvalidOperationException("Cannot start OpenCC window");
            var child=new MacChild(channel,process,hello,session,dispatcher,codec,diagnosticsDirectory);process=null;return child;
        }
        catch {if(process is not null){try{if(!process.HasExited)process.Kill();}catch(InvalidOperationException){}process.Dispose();}channel.Dispose();throw;}
    }
    public void Dispose()
    {
        if(Interlocked.Exchange(ref _disposed,1)!=0)return;
        _cancel.Cancel();Interlocked.Exchange(ref _stream,null)?.Dispose();_channel.Dispose();
        try {if(!_process.HasExited)_process.Kill();}catch(InvalidOperationException){}catch(System.ComponentModel.Win32Exception){}
        _process.Dispose();
    }
}
