using System.ComponentModel;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.Json;
using Microsoft.Win32.SafeHandles;

namespace OpenCC.SE.Adapter;

// Only the mapping and two child pipe ends appear in the explicit inheritance
// list. Document contents never appear in the command line or a named object.
internal sealed class WindowsChild : IHostChild
{
    private IntPtr _process;
    private readonly Stream _input,_output;
    private readonly CancellationTokenSource _cancel=new();
    private WindowsChild(IntPtr process,Stream input,Stream output,SeSession session,IHostUiDispatcher dispatcher,ISharedHostCodec? codec,
        string? diagnosticsDirectory,string? currentMediaObservations)
    {
        _process=process;_input=input;_output=output;
        _=Task.Run(async()=>{
            try{await new HostBridge(session,dispatcher,codec,diagnosticsDirectory,currentMediaObservations).ServeAsync(input,output,_cancel.Token).ConfigureAwait(false);}
            catch(Exception error) when(error is IOException or OperationCanceledException or ObjectDisposedException or InvalidDataException){Debug.WriteLine($"OpenCC host channel closed: {error.Message}");}
        });
    }
    public bool HasExited=>_process==IntPtr.Zero||WaitForSingleObject(_process,0)!=0x102;
    internal uint ExitCode { get { if(_process==IntPtr.Zero||!GetExitCodeProcess(_process,out var code))throw new Win32Exception(Marshal.GetLastWin32Error());return code; } }

    internal static WindowsChild Start(string executable,byte[] jsonUtf8,SeSession session,IHostUiDispatcher dispatcher,ISharedHostCodec? codec,string? diagnosticsDirectory=null)
    {
        if(!OperatingSystem.IsWindows())throw new PlatformNotSupportedException();
        var utf16=Encoding.Unicode.GetBytes(Encoding.UTF8.GetString(jsonUtf8));
        if(utf16.Length==0||utf16.Length>2*1024*1024)throw new InvalidDataException("Startup context is too large");
        IntPtr mapping=IntPtr.Zero,parentRead=IntPtr.Zero,parentWrite=IntPtr.Zero,childRead=IntPtr.Zero,childWrite=IntPtr.Zero,attributes=IntPtr.Zero,list=IntPtr.Zero,process=IntPtr.Zero,thread=IntPtr.Zero;
        Stream? input=null,output=null;var attributesInitialized=false;
        try
        {
            var security=new SecurityAttributes{Length=Marshal.SizeOf<SecurityAttributes>(),InheritHandle=1};
            mapping=CreateFileMapping(new IntPtr(-1),ref security,4,0,checked((uint)(utf16.Length+4)),null);Require(mapping);
            var view=MapViewOfFile(mapping,2,0,0,(nuint)(utf16.Length+4));Require(view);
            try{Marshal.WriteInt32(view,utf16.Length);Marshal.Copy(utf16,0,IntPtr.Add(view,4),utf16.Length);}finally{UnmapViewOfFile(view);}
            Require(CreatePipe(out parentRead,out childWrite,ref security,65536));
            Require(CreatePipe(out childRead,out parentWrite,ref security,65536));
            Require(SetHandleInformation(parentRead,1,0));Require(SetHandleInformation(parentWrite,1,0));
            nuint size=0;InitializeProcThreadAttributeList(IntPtr.Zero,1,0,ref size);
            if(size==0)throw new Win32Exception(Marshal.GetLastWin32Error());
            attributes=Marshal.AllocHGlobal(checked((int)size));Require(InitializeProcThreadAttributeList(attributes,1,0,ref size));attributesInitialized=true;
            list=Marshal.AllocHGlobal(IntPtr.Size*3);Marshal.WriteIntPtr(list,0,mapping);Marshal.WriteIntPtr(list,IntPtr.Size,childRead);Marshal.WriteIntPtr(list,IntPtr.Size*2,childWrite);
            Require(UpdateProcThreadAttribute(attributes,0,(IntPtr)0x00020002,list,(nuint)(IntPtr.Size*3),IntPtr.Zero,IntPtr.Zero));
            var startup=new StartupInfoEx{StartupInfo=new StartupInfo{Size=Marshal.SizeOf<StartupInfoEx>()},AttributeList=attributes};
            var command=new StringBuilder($"\"{executable}\" --context-handle {mapping.ToInt64()} --context-bytes {utf16.Length} --bridge-read {childRead.ToInt64()} --bridge-write {childWrite.ToInt64()}");
            Require(CreateProcess(executable,command,IntPtr.Zero,IntPtr.Zero,true,0x00080000,IntPtr.Zero,Path.GetDirectoryName(executable),ref startup,out var info));
            process=info.Process;thread=info.Thread;
            input=new FileStream(new SafeFileHandle(parentRead,true),FileAccess.Read,4096,false);parentRead=IntPtr.Zero;
            // The bridge flushes complete frames explicitly. Closing must not flush a buffered tail.
            output = new FileStream(new SafeFileHandle(parentWrite, true), FileAccess.Write, bufferSize: 1, isAsync: false);
            parentWrite = IntPtr.Zero;
            var child=new WindowsChild(process,input,output,session,dispatcher,codec,diagnosticsDirectory,
                CurrentMediaObservationDirectory(executable));process=IntPtr.Zero;input=null;output=null;return child;
        }
        finally
        {
            input?.Dispose();output?.Dispose();Close(thread);Close(process);Close(parentRead);Close(parentWrite);Close(childRead);Close(childWrite);Close(mapping);
            if(attributes!=IntPtr.Zero){if(attributesInitialized)DeleteProcThreadAttributeList(attributes);Marshal.FreeHGlobal(attributes);}if(list!=IntPtr.Zero)Marshal.FreeHGlobal(list);
        }
    }
    internal static string? CurrentMediaObservationDirectory(string executable)
    {
        try
        {
            var ui=Path.GetDirectoryName(Path.GetFullPath(executable));
            if(ui is null||!string.Equals(Path.GetFileName(ui),"ui",StringComparison.OrdinalIgnoreCase))return null;
            var install=Path.GetDirectoryName(ui);
            if(install is null)return null;
            // Normal installs already route the UI and worker's observations here.
            // Keep timing away from the optional content-bearing source diagnostics.
            var expected=Path.Combine(install,"observations");
            using var config=JsonDocument.Parse(File.ReadAllBytes(Path.Combine(ui,"validation-config.json")));
            if(config.RootElement.ValueKind!=JsonValueKind.Object||
                !config.RootElement.TryGetProperty("diagnosticsDirectory",out var value)||value.ValueKind!=JsonValueKind.String||
                value.GetString() is not { } configured||!Path.IsPathFullyQualified(configured))return null;
            return string.Equals(Path.GetFullPath(configured),expected,StringComparison.OrdinalIgnoreCase)?expected:null;
        }
        catch(Exception error) when(error is IOException or UnauthorizedAccessException or ArgumentException or NotSupportedException or System.Security.SecurityException or JsonException)
        {return null;}
    }
    public void Dispose()
    {
        try
        {
            using var output = _output;
            using var input = _input;
            _cancel.Cancel();
        }
        finally
        {
            var process = _process;
            _process = IntPtr.Zero;
            Close(process);
        }
    }
    private static void Close(IntPtr handle){if(handle!=IntPtr.Zero)CloseHandle(handle);}
    private static void Require(bool ok){if(!ok)throw new Win32Exception(Marshal.GetLastWin32Error());}
    private static void Require(IntPtr value){if(value==IntPtr.Zero)throw new Win32Exception(Marshal.GetLastWin32Error());}

    [StructLayout(LayoutKind.Sequential)] private struct SecurityAttributes{public int Length;public IntPtr SecurityDescriptor;public int InheritHandle;}
    [StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)] private struct StartupInfo
    {
        public int Size;public string? Reserved,Desktop,Title;public int X,Y,XSize,YSize,XCountChars,YCountChars,FillAttribute,Flags;public short ShowWindow,Reserved2;public IntPtr ReservedPointer,StdInput,StdOutput,StdError;
    }
    [StructLayout(LayoutKind.Sequential)] private struct StartupInfoEx{public StartupInfo StartupInfo;public IntPtr AttributeList;}
    [StructLayout(LayoutKind.Sequential)] private struct ProcessInformation{public IntPtr Process,Thread;public int ProcessId,ThreadId;}
    [DllImport("kernel32.dll",SetLastError=true,CharSet=CharSet.Unicode,EntryPoint="CreateFileMappingW")] private static extern IntPtr CreateFileMapping(IntPtr file,ref SecurityAttributes security,uint protect,uint high,uint low,string? name);
    [DllImport("kernel32.dll",SetLastError=true)] private static extern IntPtr MapViewOfFile(IntPtr mapping,uint access,uint high,uint low,nuint bytes);
    [DllImport("kernel32.dll")] private static extern bool UnmapViewOfFile(IntPtr view);
    [DllImport("kernel32.dll",SetLastError=true)] private static extern bool CreatePipe(out IntPtr read,out IntPtr write,ref SecurityAttributes security,uint size);
    [DllImport("kernel32.dll",SetLastError=true)] private static extern bool SetHandleInformation(IntPtr handle,uint mask,uint flags);
    [DllImport("kernel32.dll",SetLastError=true)] private static extern bool InitializeProcThreadAttributeList(IntPtr list,int count,int flags,ref nuint size);
    [DllImport("kernel32.dll",SetLastError=true)] private static extern bool UpdateProcThreadAttribute(IntPtr list,uint flags,IntPtr attribute,IntPtr value,nuint size,IntPtr previous,IntPtr returnedSize);
    [DllImport("kernel32.dll")] private static extern void DeleteProcThreadAttributeList(IntPtr list);
    [DllImport("kernel32.dll",SetLastError=true,CharSet=CharSet.Unicode,EntryPoint="CreateProcessW")] private static extern bool CreateProcess(string executable,StringBuilder command,IntPtr processAttributes,IntPtr threadAttributes,bool inheritHandles,uint flags,IntPtr environment,string? directory,ref StartupInfoEx startup,out ProcessInformation information);
    [DllImport("kernel32.dll")] private static extern bool CloseHandle(IntPtr handle);
    [DllImport("kernel32.dll")] private static extern uint WaitForSingleObject(IntPtr handle,uint milliseconds);
    [DllImport("kernel32.dll",SetLastError=true)] private static extern bool GetExitCodeProcess(IntPtr handle,out uint exitCode);
}
