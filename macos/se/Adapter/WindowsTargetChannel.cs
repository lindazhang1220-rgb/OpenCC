using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Text;
using Microsoft.Win32.SafeHandles;

namespace OpenCC.SE.Adapter;

// Windows target-only inherited pipes. No subtitle text or secret is present
// on the command line. Dispose releases handles, never terminates the SE UI.
internal sealed class WindowsTargetChannel:IDisposable
{
    private IntPtr _process;
    public int TargetPid {get;}
    public Stream Read {get;}
    public Stream Write {get;}
    private WindowsTargetChannel(IntPtr process,int pid,Stream read,Stream write){_process=process;TargetPid=pid;Read=read;Write=write;}
    internal static WindowsTargetChannel Start(string executable)
    {
        if(!OperatingSystem.IsWindows())throw new PlatformNotSupportedException();
        if(!Path.IsPathFullyQualified(executable)||!File.Exists(executable))throw new FileNotFoundException("Installed host executable not found",executable);
        IntPtr parentRead=IntPtr.Zero,parentWrite=IntPtr.Zero,childRead=IntPtr.Zero,childWrite=IntPtr.Zero,sourceHandle=IntPtr.Zero,attributes=IntPtr.Zero,list=IntPtr.Zero,process=IntPtr.Zero,thread=IntPtr.Zero;
        Stream? input=null,output=null;var initialized=false;
        try
        {
            var security=new SecurityAttributes{Length=Marshal.SizeOf<SecurityAttributes>(),InheritHandle=1};
            Require(CreatePipe(out parentRead,out childWrite,ref security,65536));Require(CreatePipe(out childRead,out parentWrite,ref security,65536));
            Require(SetHandleInformation(parentRead,1,0));Require(SetHandleInformation(parentWrite,1,0));
            sourceHandle=OpenProcess(0x1000,true,checked((uint)Environment.ProcessId));Require(sourceHandle!=IntPtr.Zero);
            nuint size=0;InitializeProcThreadAttributeList(IntPtr.Zero,1,0,ref size);if(size==0)throw new Win32Exception(Marshal.GetLastWin32Error());
            attributes=Marshal.AllocHGlobal(checked((int)size));Require(InitializeProcThreadAttributeList(attributes,1,0,ref size));initialized=true;
            list=Marshal.AllocHGlobal(IntPtr.Size*3);Marshal.WriteIntPtr(list,0,childRead);Marshal.WriteIntPtr(list,IntPtr.Size,childWrite);Marshal.WriteIntPtr(list,IntPtr.Size*2,sourceHandle);
            Require(UpdateProcThreadAttribute(attributes,0,(IntPtr)0x00020002,list,(nuint)(IntPtr.Size*3),IntPtr.Zero,IntPtr.Zero));
            var startup=new StartupInfoEx{StartupInfo=new StartupInfo{Size=Marshal.SizeOf<StartupInfoEx>()},AttributeList=attributes};
            // Keep each value in the same argument: SE treats existing positional
            // paths as subtitle files. A Windows colon also precludes a file name.
            var command=new StringBuilder($"\"{executable}\" --opencc-target-read:{childRead.ToInt64()} --opencc-target-write:{childWrite.ToInt64()} --opencc-source-process:{sourceHandle.ToInt64()}");
            Require(CreateProcess(executable,command,IntPtr.Zero,IntPtr.Zero,true,0x08080000,IntPtr.Zero,Path.GetDirectoryName(executable),ref startup,out var info));
            process=info.Process;thread=info.Thread;
            input=new FileStream(new SafeFileHandle(parentRead,true),FileAccess.Read,4096,false);parentRead=IntPtr.Zero;
            output=new FileStream(new SafeFileHandle(parentWrite,true),FileAccess.Write,4096,false);parentWrite=IntPtr.Zero;
            var channel=new WindowsTargetChannel(process,checked((int)info.ProcessId),input,output);process=IntPtr.Zero;input=null;output=null;return channel;
        }
        finally
        {
            input?.Dispose();output?.Dispose();Close(thread);Close(process);Close(parentRead);Close(parentWrite);Close(childRead);Close(childWrite);Close(sourceHandle);
            if(attributes!=IntPtr.Zero){if(initialized)DeleteProcThreadAttributeList(attributes);Marshal.FreeHGlobal(attributes);}if(list!=IntPtr.Zero)Marshal.FreeHGlobal(list);
        }
    }
    internal static (Stream Read,Stream Write,int SourcePid)? TryOpenChild(string[] args)
    {
        if(!OperatingSystem.IsWindows())return null;
        var reads=args.Where(a=>a.StartsWith("--opencc-target-read:",StringComparison.Ordinal)).ToArray();
        var writes=args.Where(a=>a.StartsWith("--opencc-target-write:",StringComparison.Ordinal)).ToArray();
        var sources=args.Where(a=>a.StartsWith("--opencc-source-process:",StringComparison.Ordinal)).ToArray();
        if(reads.Length==0&&writes.Length==0&&sources.Length==0)return null;
        if(reads.Length!=1||writes.Length!=1||sources.Length!=1||
           !long.TryParse(reads[0]["--opencc-target-read:".Length..],out var r)||!long.TryParse(writes[0]["--opencc-target-write:".Length..],out var w)||!long.TryParse(sources[0]["--opencc-source-process:".Length..],out var s)||r<=0||w<=0||s<=0||r==w||r==s||w==s)
            throw new InvalidDataException("Invalid target pipe handles");
        var read=new SafeFileHandle((IntPtr)r,true);var write=new SafeFileHandle((IntPtr)w,true);using var source=new SafeFileHandle((IntPtr)s,true);
        try
        {
            if(GetFileType(read.DangerousGetHandle())!=3||GetFileType(write.DangerousGetHandle())!=3)throw new InvalidDataException("Target handles are not pipes");
            var sourcePid=GetProcessId(source.DangerousGetHandle());if(sourcePid==0||sourcePid==Environment.ProcessId)throw new InvalidDataException("Target source process identity is invalid");
            return (new FileStream(read,FileAccess.Read,4096,false),new FileStream(write,FileAccess.Write,4096,false),checked((int)sourcePid));
        }
        catch{read.Dispose();write.Dispose();throw;}
    }
    public void Dispose(){Read.Dispose();Write.Dispose();Close(_process);_process=IntPtr.Zero;}
    private static void Close(IntPtr h){if(h!=IntPtr.Zero)CloseHandle(h);}
    private static void Require(bool ok){if(!ok)throw new Win32Exception(Marshal.GetLastWin32Error());}
    [StructLayout(LayoutKind.Sequential)] private struct SecurityAttributes{public int Length;public IntPtr SecurityDescriptor;public int InheritHandle;}
    [StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)] private struct StartupInfo
    {public int Size;public string? Reserved,Desktop,Title;public int X,Y,XSize,YSize,XCountChars,YCountChars,FillAttribute,Flags;public short ShowWindow,Reserved2;public IntPtr ReservedPointer,StdInput,StdOutput,StdError;}
    [StructLayout(LayoutKind.Sequential)] private struct StartupInfoEx{public StartupInfo StartupInfo;public IntPtr AttributeList;}
    [StructLayout(LayoutKind.Sequential)] private struct ProcessInformation{public IntPtr Process,Thread;public uint ProcessId,ThreadId;}
    [DllImport("kernel32.dll",SetLastError=true)] private static extern bool CreatePipe(out IntPtr read,out IntPtr write,ref SecurityAttributes security,uint size);
    [DllImport("kernel32.dll",SetLastError=true)] private static extern bool SetHandleInformation(IntPtr handle,uint mask,uint flags);
    [DllImport("kernel32.dll",SetLastError=true)] private static extern IntPtr OpenProcess(uint access,bool inherit,uint processId);
    [DllImport("kernel32.dll",SetLastError=true)] private static extern uint GetProcessId(IntPtr process);
    [DllImport("kernel32.dll",SetLastError=true)] private static extern bool InitializeProcThreadAttributeList(IntPtr list,int count,int flags,ref nuint size);
    [DllImport("kernel32.dll",SetLastError=true)] private static extern bool UpdateProcThreadAttribute(IntPtr list,uint flags,IntPtr attribute,IntPtr value,nuint size,IntPtr previous,IntPtr returnedSize);
    [DllImport("kernel32.dll")] private static extern void DeleteProcThreadAttributeList(IntPtr list);
    [DllImport("kernel32.dll",SetLastError=true,CharSet=CharSet.Unicode,EntryPoint="CreateProcessW")] private static extern bool CreateProcess(string executable,StringBuilder command,IntPtr processAttributes,IntPtr threadAttributes,bool inheritHandles,uint flags,IntPtr environment,string? directory,ref StartupInfoEx startup,out ProcessInformation info);
    [DllImport("kernel32.dll")] private static extern bool CloseHandle(IntPtr handle);
    [DllImport("kernel32.dll",SetLastError=true)] private static extern uint GetFileType(IntPtr handle);
}
