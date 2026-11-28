using System.ComponentModel;
using System.IO.Pipes;
using System.Net.Sockets;
using System.Runtime.InteropServices;
using System.Runtime.Versioning;
using Microsoft.Win32.SafeHandles;

namespace OpenCC.WorkerClient;

/// Two private channels keep cancellation independent of a blocked event write.
internal abstract class WorkerTransport : IDisposable
{
    public abstract string Endpoint { get; }
    public abstract Stream Control { get; }
    public abstract Stream Events { get; }
    public abstract Task ConnectAsync(int workerPid, CancellationToken cancellationToken);
    public abstract void CloseChannels();
    public abstract void Dispose();

    public static WorkerTransport Create()
    {
        if (OperatingSystem.IsWindows()) return new WindowsTransport();
        if (OperatingSystem.IsMacOS()) return new MacTransport();
        throw new PlatformNotSupportedException("The OpenCC worker transport supports Windows and macOS");
    }

    private sealed class WindowsTransport : WorkerTransport
    {
        public override string Endpoint { get; } = "opencc-se-" + Guid.NewGuid().ToString("N");
        private readonly NamedPipeServerStream _control;
        private readonly NamedPipeServerStream _events;
        public override Stream Control => _control;
        public override Stream Events => _events;

        public WindowsTransport()
        {
            _control = NewPipe(Endpoint + "-control");
            try { _events = NewPipe(Endpoint + "-events"); }
            catch { _control.Dispose(); throw; }
        }

        public override async Task ConnectAsync(int workerPid, CancellationToken cancellationToken)
        {
            await Task.WhenAll(_control.WaitForConnectionAsync(cancellationToken),
                _events.WaitForConnectionAsync(cancellationToken)).ConfigureAwait(false);
            VerifyClient(_control, workerPid);
            VerifyClient(_events, workerPid);
        }

        public override void CloseChannels() { _control.Dispose(); _events.Dispose(); }
        public override void Dispose() => CloseChannels();

        private static NamedPipeServerStream NewPipe(string name) => new(name, PipeDirection.InOut, 1,
            PipeTransmissionMode.Byte, PipeOptions.Asynchronous | PipeOptions.CurrentUserOnly, 8192, 8192);

        private static void VerifyClient(NamedPipeServerStream pipe, int expected)
        {
            if (!GetNamedPipeClientProcessId(pipe.SafePipeHandle, out var actual))
                throw new Win32Exception(Marshal.GetLastWin32Error());
            if (actual != expected) throw new InvalidDataException("Named pipe was connected by a different process");
        }

        [DllImport("kernel32.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool GetNamedPipeClientProcessId(SafePipeHandle pipe, out uint processId);
    }

    [SupportedOSPlatform("macos")]
    private sealed class MacTransport : WorkerTransport
    {
        // Darwin sun_path is 104 bytes. Use a bounded ASCII path rather than the
        // much longer per-user TMPDIR; mkdir creates it exclusively with mode 0700.
        public override string Endpoint { get; } = "/private/tmp/opencc-se-" + Guid.NewGuid().ToString("N");
        private Socket? _controlListener;
        private Socket? _eventListener;
        private NetworkStream? _control;
        private NetworkStream? _events;
        private bool _directoryOwned;
        public override Stream Control => _control ?? throw new InvalidOperationException("Worker control channel is not connected");
        public override Stream Events => _events ?? throw new InvalidOperationException("Worker event channel is not connected");

        public MacTransport()
        {
            if (mkdir(Endpoint, 0x1c0) != 0) throw new Win32Exception(Marshal.GetLastWin32Error());
            _directoryOwned = true;
            try
            {
                _controlListener = Listen("control");
                _eventListener = Listen("events");
            }
            catch { Dispose(); throw; }
        }

        private Socket Listen(string channel)
        {
            var listener = new Socket(AddressFamily.Unix, SocketType.Stream, ProtocolType.Unspecified);
            try
            {
                listener.Bind(new UnixDomainSocketEndPoint(Path.Combine(Endpoint, channel)));
                listener.Listen(1);
                return listener;
            }
            catch { listener.Dispose(); throw; }
        }

        public override async Task ConnectAsync(int workerPid, CancellationToken cancellationToken)
        {
            // The worker connects control then events. Both listeners already
            // exist; the same bounded startup token covers both connections.
            _control = await AcceptAsync(_controlListener!, workerPid, cancellationToken).ConfigureAwait(false);
            _events = await AcceptAsync(_eventListener!, workerPid, cancellationToken).ConfigureAwait(false);
            _controlListener!.Dispose();
            _eventListener!.Dispose();
        }

        private static async Task<NetworkStream> AcceptAsync(Socket listener, int expectedPid, CancellationToken token)
        {
            var socket = await listener.AcceptAsync(token).ConfigureAwait(false);
            try
            {
                uint size = sizeof(int);
                if (getsockopt(socket.SafeHandle, 0, 2, out var pid, ref size) != 0 || size != sizeof(int) ||
                    getpeereid(socket.SafeHandle, out var uid, out _) != 0)
                    throw new Win32Exception(Marshal.GetLastWin32Error());
                if (pid != expectedPid || uid != geteuid())
                    throw new InvalidDataException("Unix socket was connected by a different worker or user");
                return new NetworkStream(socket, ownsSocket: true);
            }
            catch { socket.Dispose(); throw; }
        }

        public override void CloseChannels()
        {
            _control?.Dispose();
            _events?.Dispose();
            _controlListener?.Dispose();
            _eventListener?.Dispose();
        }

        public override void Dispose()
        {
            CloseChannels();
            if (!_directoryOwned) return;
            // Never recursively remove a temp tree. Socket disposal unlinks its
            // own endpoints; unexpected remaining contents are preserved.
            try { Directory.Delete(Endpoint, recursive: false); }
            catch (IOException) { }
            catch (UnauthorizedAccessException) { }
            _directoryOwned = false;
        }

        [DllImport("/usr/lib/libSystem.B.dylib", SetLastError = true)]
        private static extern int mkdir([MarshalAs(UnmanagedType.LPUTF8Str)] string path, uint mode);
        [DllImport("/usr/lib/libSystem.B.dylib", SetLastError = true)]
        private static extern int getsockopt(SafeSocketHandle socket, int level, int option, out int value, ref uint length);
        [DllImport("/usr/lib/libSystem.B.dylib", SetLastError = true)]
        private static extern int getpeereid(SafeSocketHandle socket, out uint uid, out uint gid);
        [DllImport("/usr/lib/libSystem.B.dylib")]
        private static extern uint geteuid();
    }
}
