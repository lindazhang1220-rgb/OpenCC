# Loaded only by the normal installer's optional UI observer, not by the engine.
if(-not ('OpenCC.Installer.ProgressObserver' -as [type])){
Add-Type -TypeDefinition @'
using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
namespace OpenCC.Installer {
 public sealed class ProgressObserver : IDisposable {
  readonly object gate=new object(); readonly IntPtr root,label,bar; readonly uint owner,start;
  readonly Timer timer; readonly bool log; readonly int originalStyle; readonly long originalLow,originalHigh,originalPosition; bool stopped; int rendering;
  string phase="preflight",caption="Checking installation options",lastText=""; long done,total=-1;
  public string LastText { get { return lastText; } }
  public bool UiEnabled { get; private set; }
  [DllImport("user32.dll")] static extern bool IsWindow(IntPtr hwnd);
  [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr hwnd,uint flags);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hwnd,out uint pid);
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr hwnd,StringBuilder name,int max);
  [DllImport("user32.dll",EntryPoint="GetWindowLongW")] static extern int GetWindowLong(IntPtr hwnd,int index);
  [DllImport("user32.dll",EntryPoint="SetWindowLongW")] static extern int SetWindowLong(IntPtr hwnd,int index,int value);
  [DllImport("user32.dll",CharSet=CharSet.Unicode,EntryPoint="SendMessageTimeoutW")] static extern IntPtr Text(IntPtr hwnd,uint msg,IntPtr w,string value,uint flags,uint timeout,out IntPtr result);
  [DllImport("user32.dll",EntryPoint="SendMessageTimeoutW")] static extern IntPtr Number(IntPtr hwnd,uint msg,IntPtr w,IntPtr value,uint flags,uint timeout,out IntPtr result);
  [DllImport("kernel32.dll")] static extern uint GetTickCount();
  static string ClassName(IntPtr hwnd){var b=new StringBuilder(80);GetClassName(hwnd,b,b.Capacity);return b.ToString();}
  bool ValidTarget(){uint a,b,c;GetWindowThreadProcessId(root,out a);GetWindowThreadProcessId(label,out b);GetWindowThreadProcessId(bar,out c);return IsWindow(root)&&IsWindow(label)&&IsWindow(bar)&&a==owner&&b==owner&&c==owner&&GetAncestor(label,2)==root&&GetAncestor(bar,2)==root;}
  public ProgressObserver(long window,long status,long meter,long startedTick,bool writeLog){
   root=new IntPtr(window);label=new IntPtr(status);bar=new IntPtr(meter);log=writeLog;
   caption=Local("check",caption);
   start=startedTick==0?GetTickCount():unchecked((uint)startedTick);
   GetWindowThreadProcessId(root,out owner);
   UiEnabled=owner!=0&&ValidTarget()&&ClassName(root)=="#32770"&&ClassName(label)=="Static"&&ClassName(bar)=="msctls_progress32";
   if(UiEnabled){IntPtr r;originalStyle=GetWindowLong(bar,-16);Number(bar,0x407,new IntPtr(1),IntPtr.Zero,2,100,out r);originalLow=r.ToInt64();Number(bar,0x407,IntPtr.Zero,IntPtr.Zero,2,100,out r);originalHigh=r.ToInt64();Number(bar,0x408,IntPtr.Zero,IntPtr.Zero,2,100,out r);originalPosition=r.ToInt64();SetWindowLong(bar,-16,originalStyle|8);}
   timer=new Timer(delegate{Render(false);},null,0,1000);
  }
  // These methods do no IO. Counts are advanced only after existing operations succeed.
  static string Local(string key,string fallback){return Environment.GetEnvironmentVariable("OPENCC_SETUP_"+key) ?? fallback;}
  static string PhaseLabel(string code,string title){
   if(code.StartsWith("verify")||code.Contains("check")||code=="dispatch")return Local("check",title);
   if(code.Contains("restore")||code.Contains("rollback")||code.Contains("remove")||code.Contains("uninstall"))return Local("restore",title);
   if(code.Contains("entry")||code.Contains("host"))return Local("connect",title);
   if(code.Contains("commit"))return Local("finishing",title);
   return Local("copy",title);
  }
  public void Begin(string code,string title,long count){lock(gate){if(stopped)return;phase=code;caption=PhaseLabel(code,EnglishCaption(code,title));total=count;done=0;}}
  static string EnglishCaption(string code,string original){switch(code){case "check-hosts":return "Checking applications and runtime";case "commit-install":return "Committing installation record";case "configure-runtime":return "Configuring and verifying runtime";case "dispatch":return "Checking action and selected applications";case "extract":return "Extracting and verifying files";case "install-maintenance":return "Installing maintenance scripts";case "install-payload":return "Installing plugin resources";case "install-runtime":return "Installing and checking runtime";case "integrate-host":return "Integrating selected applications";case "preflight":return "Checking installation options";case "recovery-required":return "Recovery incomplete; preserve backups";case "remove-empty-directories":return "Removing empty plugin directories";case "remove-owned":return "Removing owned plugin files";case "repair-check":return "Checking repair files and ownership";case "repair-files":return "Repairing and verifying plugin files";case "repair-preserve":return "Preserving damaged files";case "repair-rollback":return "Restoring files before repair";case "restore-host":return "Restoring application entry points";case "rollback":return "Restoring previous version";case "snapshot":return "Backing up existing version";case "upgrade-check":return "Checking installed version and applications";case "verify-archive":return "Verifying package integrity";case "verify-installed":return "Verifying installed version";case "verify-owned":return "Checking owned installed files";case "verify-payload":return "Verifying new files";case "verify-snapshot-input":return "Verifying existing files";default:return original;}}
  public void CompleteItem(){lock(gate){if(!stopped)done++;}}
  static string Elapsed(uint milliseconds){var seconds=milliseconds/1000;return seconds>=3600?String.Format("{0}:{1:00}:{2:00}",seconds/3600,(seconds/60)%60,seconds%60):String.Format("{0}:{1:00}",seconds/60,seconds%60);}
  public string Snapshot(){string c;long d,t;lock(gate){c=caption;d=done;t=total;}return Format(c,d,t,unchecked(GetTickCount()-start));}
  public static string Format(string title,long completed,long count,uint milliseconds){
   string units=count>0&&completed>=0&&completed<=count?String.Format(" {0}/{1} ({2}%)",completed,count,(long)(completed*100.0/count)):completed>0?String.Format(" {0}",completed):"…";
   return title+units+"  |  "+Elapsed(milliseconds);
  }
  void Render(bool final){
   if(Interlocked.Exchange(ref rendering,1)!=0)return;
   try{
    string p,c;long d,t;lock(gate){if(stopped&&!final)return;p=phase;c=caption;d=done;t=total;}
    uint elapsed=unchecked(GetTickCount()-start);string text=Format(c,d,t,elapsed);lastText=text;
    if(UiEnabled&&ValidTarget()){
     IntPtr r;Text(label,12,IntPtr.Zero,text,2,100,out r);
     bool measured=t>0&&d>=0&&d<=t;
     Number(bar,0x40a,new IntPtr(measured?0:1),new IntPtr(45),2,100,out r);
     if(measured)Number(bar,0x402,new IntPtr(originalLow+(long)(d*(originalHigh-originalLow)/(double)t)),IntPtr.Zero,2,100,out r);
    }
    // ASCII only: never change PowerShell's encoding used by child JSON clients.
    if(log)try{Console.WriteLine("OpenCC install phase={0} done={1} total={2} elapsed={3}",p,d,t,Elapsed(elapsed));}catch{}
   }catch{}finally{Interlocked.Exchange(ref rendering,0);}
  }
  public void Finish(bool succeeded){
   lock(gate){if(stopped)return;phase=succeeded?"files-complete":"stopped";caption=succeeded?Local("finishing","Finishing"):Local("failure","Installation incomplete.");done=0;total=-1;stopped=true;}
   using(var wait=new ManualResetEvent(false)){timer.Dispose(wait);wait.WaitOne(1500);}
   Render(true);
   if(UiEnabled&&ValidTarget()){IntPtr r;Number(bar,0x40a,IntPtr.Zero,IntPtr.Zero,2,100,out r);SetWindowLong(bar,-16,originalStyle);Number(bar,0x402,new IntPtr(originalPosition),IntPtr.Zero,2,100,out r);}
  }
  public void Dispose(){Finish(false);}
 }
}
'@
}
