use std::{mem::size_of,sync::{Arc,mpsc}};
use serde_json::{json,Value};
use windows_sys::Win32::{Foundation::{CloseHandle,GetLastError,HWND,INVALID_HANDLE_VALUE,WAIT_TIMEOUT},System::{Diagnostics::ToolHelp::{CreateToolhelp32Snapshot,Process32FirstW,Process32NextW,PROCESSENTRY32W,TH32CS_SNAPPROCESS},Threading::{GetCurrentProcessId,OpenProcess,WaitForSingleObject,PROCESS_QUERY_LIMITED_INFORMATION,PROCESS_SYNCHRONIZE}},UI::WindowsAndMessaging::{AllowSetForegroundWindow,EnumWindows,GetForegroundWindow,GetWindow,GetWindowThreadProcessId,IsIconic,IsWindowVisible,SetForegroundWindow,ShowWindow,GW_OWNER,SW_HIDE,SW_RESTORE,SW_SHOW,SW_SHOWNOACTIVATE}};

fn foreground()->Value{
    let window=unsafe{GetForegroundWindow()};let mut pid=0;unsafe{GetWindowThreadProcessId(window,&mut pid);}
    json!({"pid":pid,"window":window as usize})
}
// One local diagnostic per normal choice phase, no probe or extra host action.
// Read only the same installed diagnostics setting used by record_start.
fn record(operation:&str,phase:&str,value:Value){
    let write=||->Result<(),String>{
        use std::{fs,path::PathBuf,io::Write};
        let base=std::env::current_exe().map_err(|e|e.to_string())?;let base=base.parent().ok_or("Missing application directory")?;
        let cfg:Value=serde_json::from_slice(&fs::read(base.join("validation-config.json")).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
        let root=PathBuf::from(cfg.get("diagnosticsDirectory").and_then(Value::as_str).ok_or("Missing diagnostics directory")?);if !root.is_absolute(){return Err("Invalid diagnostics directory".into());}
        let folder=root.join("native-media-focus");fs::create_dir_all(&folder).map_err(|e|e.to_string())?;
        let mut file=fs::OpenOptions::new().write(true).create_new(true).open(folder.join(format!("{operation}-{phase}.json"))).map_err(|e|e.to_string())?;
        serde_json::to_writer(&mut file,&value).map_err(|e|e.to_string())?;file.flush().map_err(|e|e.to_string())
    };if let Err(error)=write(){eprintln!("Native media focus {phase} diagnostic unavailable: {error}");}
}

// Identity comes from the OS parent and an owned process handle, never a webview
// PID/window argument. The existing private native-choice channel stays intact.
fn parent_pid()->Result<u32,String>{
    let snapshot=unsafe{CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS,0)};
    if snapshot==INVALID_HANDLE_VALUE{return Err("Host process snapshot unavailable".into());}
    let current=unsafe{GetCurrentProcessId()};let mut entry=PROCESSENTRY32W::default();entry.dwSize=size_of::<PROCESSENTRY32W>() as u32;
    let mut parent=None;
    if unsafe{Process32FirstW(snapshot,&mut entry)}!=0{loop{if entry.th32ProcessID==current{parent=Some(entry.th32ParentProcessID);break;}if unsafe{Process32NextW(snapshot,&mut entry)}==0{break;}}}
    unsafe{CloseHandle(snapshot);}
    parent.filter(|&pid|pid>1&&pid!=current).ok_or("Original host process unavailable".into())
}
struct OwnerWindow{pid:u32,window:HWND}
unsafe extern "system" fn find_owner(window:HWND,context:isize)->i32{
    let owner=unsafe{&mut *(context as *mut OwnerWindow)};let mut pid=0;
    unsafe{GetWindowThreadProcessId(window,&mut pid);}
    if pid==owner.pid&&unsafe{IsWindowVisible(window)}!=0&&unsafe{GetWindow(window,GW_OWNER)}.is_null(){owner.window=window;0}else{1}
}
struct Focus{parent:u32,process:isize,shared:isize,operation:String,was_visible:bool}
impl Drop for Focus{fn drop(&mut self){unsafe{CloseHandle(self.process as _);}}}
impl Focus{
    fn begin(shared:isize,operation:String)->Result<Self,String>{
        if !crate::worker::valid_id(&operation){return Err("Invalid native media choice operation".into());}
        let mut shared_pid=0;unsafe{GetWindowThreadProcessId(shared as HWND,&mut shared_pid);}
        if shared_pid!=unsafe{GetCurrentProcessId()}||unsafe{IsWindowVisible(shared as HWND)}==0{return Err("Shared media picker window identity or visibility changed".into());}
        let parent=parent_pid()?;let process=unsafe{OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION|PROCESS_SYNCHRONIZE,0,parent)};
        if process.is_null(){return Err("Original host process unavailable".into());}
        let focus=Self{parent,process:process as isize,shared,operation,was_visible:unsafe{IsWindowVisible(shared as HWND)}!=0};
        if unsafe{WaitForSingleObject(process,0)}!=WAIT_TIMEOUT{return Err("Original host has closed".into());}
        let mut owner=OwnerWindow{pid:parent,window:std::ptr::null_mut()};
        unsafe{EnumWindows(Some(find_owner),&mut owner as *mut OwnerWindow as isize);}
        if owner.window.is_null(){return Err("Original host window unavailable".into());}
        // Foreground requests may legitimately be denied. They must never block
        // the original native picker. Hide only this existing Shared window so
        // that it cannot cover the parent's picker; restore it on every outcome.
        let before=foreground();let allowed=unsafe{AllowSetForegroundWindow(parent)};
        let allow_error=if allowed==0{Some(unsafe{GetLastError()})}else{None};
        if focus.was_visible{unsafe{ShowWindow(shared as HWND,SW_HIDE);}}
        if unsafe{IsWindowVisible(shared as HWND)}!=0{return Err("Shared media picker window did not yield visibility".into());}
        let after_hide=foreground();
        if unsafe{IsIconic(owner.window)}!=0{unsafe{ShowWindow(owner.window,SW_RESTORE);}}
        let activated=unsafe{SetForegroundWindow(owner.window)};
        record(&focus.operation,"begin",json!({"schema":"OpenCC.NativeMediaFocus/1","phase":"begin","sharedPid":unsafe{GetCurrentProcessId()},"parentPid":parent,"sharedWindow":shared,"ownerWindow":owner.window as usize,"foregroundBefore":before,"allowSetForegroundWindow":{"returned":allowed,"lastErrorOnFailure":allow_error},"sharedTemporarilyHidden":focus.was_visible&&unsafe{IsWindowVisible(shared as HWND)}==0,"foregroundAfterHide":after_hide,"setForegroundWindow":{"returned":activated,"lastError":null,"errorContract":"No extended-error contract; no stale GetLastError reported"},"foregroundAfterRequest":foreground(),"nativePickerPermitted":true}));
        Ok(focus)
    }
    fn restore(self)->Result<(),String>{
        let before=foreground();let active=before["pid"].as_u64().unwrap_or(0) as u32;
        let window=self.shared as HWND;let mut pid=0;unsafe{GetWindowThreadProcessId(window,&mut pid);}
        if pid!=unsafe{GetCurrentProcessId()}||!self.was_visible{return Ok(());}
        let return_focus=active==0||active==self.parent||active==pid;
        unsafe{ShowWindow(window,if return_focus{SW_SHOW}else{SW_SHOWNOACTIVATE});}
        let activated=if return_focus{unsafe{SetForegroundWindow(window)}}else{0};
        record(&self.operation,"return",json!({"schema":"OpenCC.NativeMediaFocus/1","phase":"return","parentPid":self.parent,"sharedPid":pid,"sharedWindow":self.shared,"foregroundBefore":before,"sharedVisible":unsafe{IsWindowVisible(window)}!=0,"unrelatedAppFocusPreserved":!return_focus,"setForegroundWindow":{"attempted":return_focus,"returned":activated,"lastError":null},"foregroundAfterRequest":foreground()}));Ok(())
    }
}

pub async fn choose(window:tauri::WebviewWindow,channel:Arc<crate::bridge::HostBridge>,operation:String,title:String)->Result<Value,String>{
    let shared=window.hwnd().map_err(|_|"Media picker window unavailable")?.0 as isize;
    let (sender,receiver)=mpsc::sync_channel(1);
    let focus_operation=operation.clone();
    window.run_on_main_thread(move||{let _=sender.send(Focus::begin(shared,focus_operation));}).map_err(|_|"Media picker window unavailable")?;
    let focus=tauri::async_runtime::spawn_blocking(move||receiver.recv().map_err(|_|"Media picker focus task closed")?).await.map_err(|_|"Media picker focus task failed".to_string())??;
    let result=tauri::async_runtime::spawn_blocking(move||crate::native_media_choice::choose(channel,operation,title)).await.map_err(|_|"Native media choice task failed".to_string()).and_then(|result|result);
    // Restore after selected, cancelled, native/host error and task join error.
    // A focus failure never changes or discards the actual media choice result.
    let (sender,receiver)=mpsc::sync_channel(1);
    if window.run_on_main_thread(move||{let _=sender.send(focus.restore());}).is_ok(){
        match tauri::async_runtime::spawn_blocking(move||receiver.recv()).await{Ok(Ok(Ok(())))=>{},_=>eprintln!("Shared media picker return focus unavailable")}
    }
    result
}
