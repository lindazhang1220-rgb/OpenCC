using System.ComponentModel;
using System.Net.Sockets;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text;

namespace OpenCC.SE.Adapter;

// Mac host-side transport primitive for the shared Mac startup contract. This
// does not launch the UI or declare the complete Mac integration available.
internal sealed class MacHostChannel : IDisposable
{
    private const int SolLocal=0, LocalPeerPid=2;
    private const ushort TypeMask=0xf000, DirectoryType=0x4000, SocketFileType=0xc000;
    private readonly SafeSocketHandle _listener;
    private readonly object _listenerLock=new();
    private readonly string _directory;
    private readonly Identity _directoryIdentity, _socketIdentity;
    private int _disposed;
    internal string SocketPath {get;}
    private readonly record struct Identity(int Device,ulong Inode,uint Owner,ushort Mode);

    private MacHostChannel(SafeSocketHandle listener,string directory,string socket,Identity directoryIdentity,Identity socketIdentity)
        =>(_listener,_directory,SocketPath,_directoryIdentity,_socketIdentity)=(listener,directory,socket,directoryIdentity,socketIdentity);

    internal static MacHostChannel Create()
    {
        if(!OperatingSystem.IsMacOS()||RuntimeInformation.ProcessArchitecture!=Architecture.Arm64)
            throw new PlatformNotSupportedException("OpenCC Mac host channel requires macOS arm64");
        var uid=GetEffectiveUserId();var random=Convert.ToHexStringLower(RandomNumberGenerator.GetBytes(16));
        var dir=Path.Combine("/private/tmp",$"opencc-{uid}-{random}");var path=Path.Combine(dir,"s");
        if(Mkdir(dir,0x1c0)!=0)throw new Win32Exception(Marshal.GetLastPInvokeError()); // 0700, atomic
        SafeSocketHandle? listener=null;Identity? directoryIdentity=null,socketIdentity=null;
        try
        {
            var d=ReadIdentity(dir);directoryIdentity=d;
            if(d.Owner!=uid||(d.Mode&TypeMask)!=DirectoryType||(d.Mode&0x1ff)!=0x1c0)throw new UnauthorizedAccessException("Invalid private channel directory");
            // Bind natively so System.Net.Sockets does not record a pathname
            // for unconditional unlink when the listener closes.
            var fd=NativeSocket(1,1,0);if(fd<0)throw new Win32Exception(Marshal.GetLastPInvokeError());
            listener=new SafeSocketHandle((IntPtr)fd,true);
            var bytes=Encoding.UTF8.GetBytes(path);if(bytes.Length==0||bytes.Length>103)throw new InvalidDataException("Unix socket path too long");
            var address=new byte[106];address[0]=checked((byte)(bytes.Length+3));address[1]=1;bytes.CopyTo(address,2);
            if(NativeBind(fd,address,(uint)(bytes.Length+3))!=0||NativeListen(fd,1)!=0)throw new Win32Exception(Marshal.GetLastPInvokeError());
            var s=ReadIdentity(path);socketIdentity=s;
            if(s.Owner!=uid||(s.Mode&TypeMask)!=SocketFileType)throw new UnauthorizedAccessException("Invalid channel socket");
            var channel=new MacHostChannel(listener,dir,path,d,s);listener=null;return channel;
        }
        catch
        {
            listener?.Dispose();TryCleanup(dir,path,directoryIdentity,socketIdentity);throw;
        }
    }

    internal async Task<Socket> AcceptVerifiedAsync(int expectedPid,TimeSpan timeout,CancellationToken cancellationToken=default)
    {
        ObjectDisposedException.ThrowIf(Volatile.Read(ref _disposed)!=0,this);
        if(expectedPid<=0||timeout<=TimeSpan.Zero)throw new ArgumentOutOfRangeException(nameof(expectedPid));
        using var deadline=CancellationTokenSource.CreateLinkedTokenSource(cancellationToken);deadline.CancelAfter(timeout);
        var peer=await Task.Run(()=>AcceptNative(deadline.Token),CancellationToken.None).ConfigureAwait(false);
        try {VerifyPeer(peer,expectedPid,GetEffectiveUserId());return peer;}
        catch {peer.Dispose();throw;}
    }

    private Socket AcceptNative(CancellationToken token)
    {
        while(true)
        {
            token.ThrowIfCancellationRequested();
            lock(_listenerLock)
            {
                ObjectDisposedException.ThrowIf(Volatile.Read(ref _disposed)!=0,this);
                var fd=checked((int)_listener.DangerousGetHandle());var p=new PollDescriptor{Fd=fd,Events=1};
                var ready=NativePoll(ref p,1,100);
                if(ready<0){var error=Marshal.GetLastPInvokeError();if(error==4)continue;throw new Win32Exception(error);}
                if(ready==0)continue;
                if((p.ReturnedEvents&1)==0)throw new IOException("Mac listener poll failed");
                var accepted=NativeAccept(fd,IntPtr.Zero,IntPtr.Zero);if(accepted<0)throw new Win32Exception(Marshal.GetLastPInvokeError());
                var handle=new SafeSocketHandle((IntPtr)accepted,true);
                try{return new Socket(handle);}catch{handle.Dispose();throw;}
            }
        }
    }

    internal static void VerifyPeer(Socket peer,int expectedPid,uint expectedUid)
    {
        if(!OperatingSystem.IsMacOS()||RuntimeInformation.ProcessArchitecture!=Architecture.Arm64)throw new PlatformNotSupportedException();
        var fd=checked((int)peer.SafeHandle.DangerousGetHandle());
        if(GetPeerEid(fd,out var uid,out _)!=0)throw new Win32Exception(Marshal.GetLastPInvokeError());
        uint length=sizeof(int);
        if(GetSocketOption(fd,SolLocal,LocalPeerPid,out var pid,ref length)!=0)throw new Win32Exception(Marshal.GetLastPInvokeError());
        if(length!=sizeof(int)||pid<=0||pid!=expectedPid||uid!=expectedUid)throw new UnauthorizedAccessException("Mac channel peer PID or UID differs");
    }

    public void Dispose(){if(Interlocked.Exchange(ref _disposed,1)!=0)return;lock(_listenerLock){_listener.Dispose();}TryCleanup(_directory,SocketPath,_directoryIdentity,_socketIdentity);}
    private static void TryCleanup(string directory,string socket,Identity? expectedDirectory,Identity? expectedSocket)
    {
        // Identity is rechecked before unlinking; never recurse or remove paths
        // which this channel cannot prove it created.
        try
        {
            if(expectedDirectory is null||ReadIdentity(directory)!=expectedDirectory)return;
            if(expectedSocket is not null)
            {
                try
                {
                    if(ReadIdentity(socket)!=expectedSocket)return;
                    File.Delete(socket);
                }
                // .NET may unlink its Unix socket during listener.Dispose.
                // Only the already-verified empty owner directory is removed.
                catch(Win32Exception error) when(error.NativeErrorCode==2){}
            }
            Directory.Delete(directory,false);
        }
        catch(IOException){}catch(UnauthorizedAccessException){}catch(Win32Exception){}
    }
    private static Identity ReadIdentity(string path)
    {
        // Darwin arm64 struct stat64: dev@0, mode@4, ino@8, uid@16. Allocate
        // extra space for the complete native structure; do not marshal a
        // truncated struct into storage owned by the runtime.
        var buffer=Marshal.AllocHGlobal(512);
        try
        {
            if(LStat(path,buffer)!=0)throw new Win32Exception(Marshal.GetLastPInvokeError());
            return new(Marshal.ReadInt32(buffer,0),unchecked((ulong)Marshal.ReadInt64(buffer,8)),unchecked((uint)Marshal.ReadInt32(buffer,16)),unchecked((ushort)Marshal.ReadInt16(buffer,4)));
        }
        finally {Marshal.FreeHGlobal(buffer);}
    }
    [DllImport("/usr/lib/libSystem.B.dylib",EntryPoint="geteuid")] private static extern uint GetEffectiveUserId();
    [DllImport("/usr/lib/libSystem.B.dylib",EntryPoint="mkdir",SetLastError=true)] private static extern int Mkdir(string path,uint mode);
    [DllImport("/usr/lib/libSystem.B.dylib",EntryPoint="lstat",SetLastError=true)] private static extern int LStat(string path,IntPtr buffer);
    [DllImport("/usr/lib/libSystem.B.dylib",EntryPoint="getpeereid",SetLastError=true)] private static extern int GetPeerEid(int socket,out uint uid,out uint gid);
    [DllImport("/usr/lib/libSystem.B.dylib",EntryPoint="getsockopt",SetLastError=true)] private static extern int GetSocketOption(int socket,int level,int option,out int value,ref uint length);
    [StructLayout(LayoutKind.Sequential)] private struct PollDescriptor {public int Fd;public short Events;public short ReturnedEvents;}
    [DllImport("/usr/lib/libSystem.B.dylib",EntryPoint="socket",SetLastError=true)] private static extern int NativeSocket(int domain,int type,int protocol);
    [DllImport("/usr/lib/libSystem.B.dylib",EntryPoint="bind",SetLastError=true)] private static extern int NativeBind(int socket,byte[] address,uint length);
    [DllImport("/usr/lib/libSystem.B.dylib",EntryPoint="listen",SetLastError=true)] private static extern int NativeListen(int socket,int backlog);
    [DllImport("/usr/lib/libSystem.B.dylib",EntryPoint="poll",SetLastError=true)] private static extern int NativePoll(ref PollDescriptor descriptors,uint count,int timeout);
    [DllImport("/usr/lib/libSystem.B.dylib",EntryPoint="accept",SetLastError=true)] private static extern int NativeAccept(int socket,IntPtr address,IntPtr length);
}
