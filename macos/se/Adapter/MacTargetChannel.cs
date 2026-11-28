using System.Diagnostics;
using System.Globalization;
using System.Net.Sockets;
using System.Runtime.InteropServices;
using System.Text;

namespace OpenCC.SE.Adapter;

// A private socket with OS-verified PID/UID on both ends. The spawned editor
// remains a normal user window; disposing this channel never terminates it.
internal sealed class MacTargetChannel:IDisposable
{
    private readonly MacHostChannel _listener;
    private readonly Process _process;
    private NetworkStream? _stream;
    public int TargetPid=>_process.Id;
    private MacTargetChannel(MacHostChannel listener,Process process){_listener=listener;_process=process;}
    internal static MacTargetChannel Start(string executable)
    {
        if(!OperatingSystem.IsMacOS())throw new PlatformNotSupportedException();
        if(!Path.IsPathFullyQualified(executable)||!File.Exists(executable))throw new FileNotFoundException("Installed host executable not found",executable);
        var listener=MacHostChannel.Create();
        try
        {
            var info=new ProcessStartInfo(executable){UseShellExecute=false,WorkingDirectory=Path.GetDirectoryName(executable)!};
            var socketArg=Convert.ToBase64String(Encoding.UTF8.GetBytes(listener.SocketPath)).TrimEnd('=').Replace('+','-').Replace('/','_');
            info.ArgumentList.Add("--opencc-target-socket:"+socketArg);
            info.ArgumentList.Add("--opencc-target-parent:"+Environment.ProcessId.ToString(CultureInfo.InvariantCulture));
            return new(listener,Process.Start(info)??throw new InvalidOperationException("Cannot start independent SE process"));
        }
        catch{listener.Dispose();throw;}
    }
    internal async Task<NetworkStream> AcceptAsync(TimeSpan timeout,CancellationToken token=default)
    {
        if(_stream is not null)throw new InvalidOperationException("Target is already connected");
        var peer=await _listener.AcceptVerifiedAsync(_process.Id,timeout,token).ConfigureAwait(false);
        return _stream=new NetworkStream(peer,true);
    }
    internal static async Task<(NetworkStream Stream,int SourcePid)?> TryConnectChildAsync(string[] args,CancellationToken token=default)
    {
        if(!OperatingSystem.IsMacOS())return null;
        var sockets=args.Where(a=>a.StartsWith("--opencc-target-socket:",StringComparison.Ordinal)).ToArray();var parents=args.Where(a=>a.StartsWith("--opencc-target-parent:",StringComparison.Ordinal)).ToArray();
        if(sockets.Length==0&&parents.Length==0)return null;
        if(sockets.Length!=1||parents.Length!=1||!int.TryParse(parents[0]["--opencc-target-parent:".Length..],NumberStyles.None,CultureInfo.InvariantCulture,out var parentPid)||parentPid<=0||parentPid==Environment.ProcessId)
            throw new InvalidDataException("Invalid target socket context");
        var encoded=sockets[0]["--opencc-target-socket:".Length..].Replace('-','+').Replace('_','/');encoded=encoded.PadRight((encoded.Length+3)/4*4,'=');
        string socketPath;try{socketPath=new UTF8Encoding(false,true).GetString(Convert.FromBase64String(encoded));}catch(FormatException){throw new InvalidDataException("Invalid target socket encoding");}
        if(!Path.IsPathFullyQualified(socketPath))throw new InvalidDataException("Invalid target socket path");
        var socket=new Socket(AddressFamily.Unix,SocketType.Stream,ProtocolType.Unspecified);
        try
        {
            await socket.ConnectAsync(new UnixDomainSocketEndPoint(socketPath),token).ConfigureAwait(false);
            MacHostChannel.VerifyPeer(socket,parentPid,GetEffectiveUserId());
            return (new NetworkStream(socket,true),parentPid);
        }
        catch{socket.Dispose();throw;}
    }
    public void Dispose(){_stream?.Dispose();_listener.Dispose();_process.Dispose();}
    [DllImport("/usr/lib/libSystem.B.dylib",EntryPoint="geteuid")] private static extern uint GetEffectiveUserId();
}
