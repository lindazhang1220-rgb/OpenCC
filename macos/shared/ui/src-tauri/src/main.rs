#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#[cfg(windows)] use std::{ffi::c_void, ptr};
use tauri::{Emitter, Manager, State};
mod bridge;
mod buzz_host;
mod native_media_choice;
mod audio;
mod worker;
mod source_guard_log;
mod runtime_identity;
mod runtime_paths;
mod export;
#[path = "../../../../../integrations/file-host/file_host.rs"]
mod file_host;
#[path = "../../../../../integrations/file-host/folder_preferences.rs"]
mod folder_preferences;
#[path = "../../../../../integrations/file-host/desktop_delivery.rs"]
mod desktop_delivery;
mod current_media;
#[path = "../../../../../integrations/stem-separation/stem_task.rs"]
mod stem_task;
#[path = "../../../../../integrations/stem-separation/stem_delivery.rs"]
mod stem_delivery;
mod url_media;
#[cfg(target_os="macos")] mod macos_channel;
#[path = "../../../../../integrations/file-host/workspace_entry.rs"]
mod workspace_entry;
#[path = "../../../../../integrations/streaming/live_close.rs"]
mod live_close;
#[path = "../../../../../integrations/streaming/recording_recovery.rs"]
mod recording_recovery;
mod streaming_profile;
mod live_audio;
mod live_dictation;
mod live_playback;
mod live_recording;
#[path = "../../../../../integrations/streaming/recording_timing.rs"]
mod recording_timing;

#[cfg(windows)]
#[link(name="kernel32")]
unsafe extern "system" {
    fn MapViewOfFile(mapping: *mut c_void, access: u32, high: u32, low: u32, bytes: usize) -> *const u8;
    fn UnmapViewOfFile(address: *const u8) -> i32;
    fn CloseHandle(handle: *mut c_void) -> i32;
    fn GetFileType(handle: *mut c_void) -> u32;
}

struct SourceContext(std::sync::Arc<current_media::SourceState>);
struct BridgeState(Option<std::sync::Arc<bridge::HostBridge>>);
struct FileHostState(Option<file_host::FileHost>);

#[tauri::command]
async fn return_file_host_result(host: State<'_, FileHostState>, transcript: serde_json::Value) -> Result<serde_json::Value, String> {
    let file_host = host.0.clone().ok_or("Missing file host session")?;
    tauri::async_runtime::spawn_blocking(move || file_host.save(&transcript, export::render_srt))
        .await.map_err(|error| error.to_string())?
}
struct WorkerManager(std::sync::Arc<worker::WorkerState>);
struct UrlMediaManager(std::sync::Arc<url_media::State>);

#[cfg(windows)] fn read_context(handle:usize,bytes:usize) -> Option<serde_json::Value> {
    let handle=handle as *mut c_void;
    if handle.is_null() || bytes==0 || bytes>2*1024*1024 || bytes%2!=0 { return None; }
    let view=unsafe { MapViewOfFile(handle,4,0,0,bytes+4) };
    if view.is_null() { unsafe { CloseHandle(handle); } return None; }
    let parsed=unsafe {
        let stored=ptr::read_unaligned(view.cast::<u32>()) as usize;
        if stored!=bytes { None } else {
            let words=std::slice::from_raw_parts(view.add(4).cast::<u16>(),bytes/2);
            String::from_utf16(words).ok().and_then(|s|serde_json::from_str(&s).ok())
        }
    };
    unsafe { UnmapViewOfFile(view); CloseHandle(handle); }
    parsed
}

#[cfg(windows)] fn read_launch() -> (Option<serde_json::Value>,Option<(usize,usize)>) {
    let args:Vec<String>=std::env::args().skip(1).collect();
    if !(args.len()==4||args.len()==8) || args[0]!="--context-handle" || args[2]!="--context-bytes" {return (None,None);}
    let (Ok(handle),Ok(bytes))=(args[1].parse::<usize>(),args[3].parse::<usize>()) else{return (None,None)};
    let context=read_context(handle,bytes);
    if args.len()!=8 || args[4]!="--bridge-read" || args[6]!="--bridge-write" {return (context,None);}
    let (Ok(read),Ok(write))=(args[5].parse::<usize>(),args[7].parse::<usize>()) else{return (context,None)};
    if read==0||write==0||read==write||read==handle||write==handle||unsafe{GetFileType(read as _)}!=3||unsafe{GetFileType(write as _)}!=3{return (context,None);}
    (context,Some((read,write)))
}

#[cfg(target_os="macos")]
fn read_mac_launch(args: &[String])->Result<(serde_json::Value,std::sync::Arc<bridge::HostBridge>),String>{
    use std::{io::BufReader,path::Path,time::Duration};
    unsafe extern "C" {fn geteuid()->u32;fn getppid()->i32;}
    if args.len()!=6||args[0]!="--mac-host-socket"||args[2]!="--mac-host-parent"||args[4]!="--mac-session"{return Err("invalid launch parameters".into());}
    let pid=args[3].parse::<u32>().map_err(|_|"invalid parent identity")?;
    if pid<=1||unsafe{getppid()} as u32!=pid||!worker::valid_id(&args[5]){return Err("host process identity mismatch".into());}
    let stream=macos_channel::connect_verified(Path::new(&args[1]),pid,unsafe{geteuid()}).map_err(|e|e.to_string())?;
    stream.set_read_timeout(Some(Duration::from_secs(10))).map_err(|e|e.to_string())?;
    let mut reader=BufReader::new(stream.try_clone().map_err(|e|e.to_string())?);
    let raw=macos_channel::read_frame(&mut reader).map_err(|e|e.to_string())?;
    if raw.len()>2*1024*1024||!reader.buffer().is_empty(){return Err("invalid context frame".into());}
    let hello:serde_json::Value=serde_json::from_str(&raw).map_err(|_|"invalid context JSON")?;
    let context=hello.get("context").filter(|c|c.is_object()).ok_or("missing source context")?.clone();
    if hello.get("protocolVersion").and_then(serde_json::Value::as_u64)!=Some(1)||hello.get("kind").and_then(serde_json::Value::as_str)!=Some("hello")||hello.get("sessionId").and_then(serde_json::Value::as_str)!=Some(args[5].as_str())||context.get("sessionId").and_then(serde_json::Value::as_str)!=Some(args[5].as_str())||!matches!(context.get("source").and_then(serde_json::Value::as_str),Some("AutoSubs"|"Subtitle Edit")){return Err("context session mismatch".into());}
    stream.set_read_timeout(None).map_err(|e|e.to_string())?;
    let bridge=bridge::HostBridge::from_unix_stream(stream,args[5].clone()).map_err(|e|e.to_string())?;
    Ok((context,bridge))
}

#[tauri::command]
fn get_source_context(context: State<'_,SourceContext>) -> Option<serde_json::Value> { context.0.snapshot() }

async fn native_media_focus(window:&tauri::WebviewWindow,begin:bool)->Result<(),String>{
    let (sender,receiver)=std::sync::mpsc::sync_channel(1);
    window.run_on_main_thread(move||{let _=sender.send(export::native_media_focus(begin));}).map_err(|_|"Media picker window unavailable")?;
    tauri::async_runtime::spawn_blocking(move||receiver.recv().map_err(|_|"Media picker focus task closed")?).await.map_err(|_|"Media picker focus task failed".to_string())?
}

#[tauri::command]
async fn choose_input_media(window:tauri::WebviewWindow,bridge:State<'_,BridgeState>,context:State<'_,SourceContext>,title:String,operation_id:Option<String>)->Result<serde_json::Value,String>{
    if context.0.snapshot().as_ref().and_then(|v|v.get("source")).and_then(serde_json::Value::as_str).is_none_or(|v|!matches!(v,"Subtitle Edit"|"AutoSubs"|"Buzz"|"Standalone")){return Err("Media selection is not available for this host".into());}
    if context.0.snapshot().as_ref().and_then(|v|v.get("source")).and_then(serde_json::Value::as_str)==Some("AutoSubs"){
        let channel=bridge.0.clone().ok_or("host bridge unavailable")?;let operation=operation_id.ok_or("Native media choice operation is missing")?;
        native_media_focus(&window,true).await?;
        let result=tauri::async_runtime::spawn_blocking(move||native_media_choice::choose(channel,operation,title)).await.map_err(|_|"Native media choice task failed".to_string()).and_then(|result|result);
        // Always return after selected, cancelled, host failure or join failure.
        // A focus failure must not discard the actual native choice result.
        if let Err(error)=native_media_focus(&window,false).await{eprintln!("{error}");}
        return result;
    }
    let (sender,receiver)=std::sync::mpsc::sync_channel(1);
    window.run_on_main_thread(move||{let _=sender.send(export::choose_media(title));}).map_err(|_|"Media picker window unavailable")?;
    let context = context.0.clone();
    tauri::async_runtime::spawn_blocking(move||{let path=receiver.recv().map_err(|_|"Media picker closed")??;Ok(match path{Some(path)=>{context.bind_desktop_media(path.to_str().ok_or("Media path could not be read")?)?;serde_json::json!({"status":"selected","path":path})},None=>serde_json::json!({"status":"cancelled"})})}).await.map_err(|_|"Media picker task failed".to_string())?
}

#[tauri::command]
fn folder_preferences(window:tauri::WebviewWindow)->folder_preferences::FolderPreferences{
    folder_preferences::snapshot_for(runtime_paths::default_model_directory().ok(), streaming_profile::is_live_window(&window))
}

#[tauri::command]
async fn choose_folder_preference(window:tauri::WebviewWindow,kind:folder_preferences::FolderKind,title:String)->Result<folder_preferences::FolderPreferences,String>{
    let kind=kind.in_workspace(streaming_profile::is_live_window(&window))?;
    let (sender,receiver)=std::sync::mpsc::sync_channel(1);
    window.run_on_main_thread(move||{let _=sender.send(export::choose_folder(title));})
        .map_err(|_|"文件夹选择窗口不可用")?;
    tauri::async_runtime::spawn_blocking(move||{
        if let Some(path)=receiver.recv().map_err(|_|"文件夹选择窗口已关闭")?? {
            folder_preferences::save(kind,&path)?;
        }
        Ok(folder_preferences(window))
    }).await.map_err(|_|"无法选择文件夹".to_string())?
}

#[tauri::command]
fn open_folder_preference(window:tauri::WebviewWindow,kind: folder_preferences::FolderKind) -> Result<folder_preferences::FolderPreferences, String> {
    let kind=kind.in_workspace(streaming_profile::is_live_window(&window))?;
    folder_preferences::open(kind, runtime_paths::default_model_directory().ok())?;
    Ok(folder_preferences(window))
}

#[tauri::command]
fn reset_folder_preference(window:tauri::WebviewWindow,kind:folder_preferences::FolderKind)->Result<folder_preferences::FolderPreferences,String>{
    let kind=kind.in_workspace(streaming_profile::is_live_window(&window))?;
    folder_preferences::reset(kind)?;
    Ok(folder_preferences(window))
}

#[tauri::command]
async fn save_result_srt(window:tauri::WebviewWindow,transcript:serde_json::Value)->Result<serde_json::Value,String>{
    let (sender,receiver)=std::sync::mpsc::sync_channel(1);
    window.run_on_main_thread(move||{let _=sender.send(export::choose_path());}).map_err(|_|"保存窗口不可用")?;
    tauri::async_runtime::spawn_blocking(move||{let path=receiver.recv().map_err(|_|"保存窗口已关闭")??;export::save_srt(transcript,path)}).await.map_err(|_|"保存任务失败".to_string())?
}
#[tauri::command]
async fn host_request(bridge:State<'_,BridgeState>,context:State<'_,SourceContext>,host:State<'_,FileHostState>,action:String,payload:serde_json::Value,operation_id:Option<String>)->Result<serde_json::Value,String>{
    if action == "snapshot" {
        if let Some(file_host) = &host.0 {
            return Ok(file_host.snapshot());
        }
        if let Some(snapshot) = context.0.desktop_snapshot() {
            return Ok(snapshot);
        }
    }
    let bridge=bridge.0.clone().ok_or("host bridge unavailable")?;
    let source=context.0.clone();
    tauri::async_runtime::spawn_blocking(move||source.request(action,payload,operation_id,|action,payload,operation|bridge.request(action,payload,operation))).await.map_err(|_|"host request task failed".to_string())?
}
fn installed_host_tool() -> Result<std::path::PathBuf, String> {
    let home=std::env::var_os("HOME").ok_or("Missing home directory")?;
    let installed=std::path::PathBuf::from(home).join("Applications/OpenCC.app/Contents/MacOS/OpenCCPluginInstaller");
    let embedded=std::env::current_exe().ok().and_then(|exe| {
        let contents=exe.ancestors().nth(5)?;
        (contents.file_name()?.to_str()? == "Contents").then(|| contents.join("MacOS/OpenCCPluginInstaller"))
    });
    let scanner=embedded.filter(|path| path.is_file()).unwrap_or(installed);
    Ok(scanner)
}

#[tauri::command]
async fn scan_installed_hosts() -> Result<Vec<serde_json::Value>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let scanner=installed_host_tool()?;
        let check=std::process::Command::new(&scanner).arg("--self-check").output().ok()
            .filter(|result| result.status.success() && result.stdout.len() <= 4096)
            .and_then(|result| serde_json::from_slice::<serde_json::Value>(&result.stdout).ok());
        if !check.is_some_and(|value|value["installedHostScan"] == true) {
            return Err("请使用 OpenCC Setup 扫描新宿主。".into());
        }
        std::process::Command::new(scanner).arg("--scan-installed-hosts").output()
            .map_err(|_| "无法扫描已安装宿主。".to_string())
            .and_then(|result| {
                if !result.status.success() || result.stdout.len() > 128 * 1024 {
                    return Err("请使用 OpenCC Setup 扫描新宿主。".into());
                }
                serde_json::from_slice(&result.stdout).map_err(|_| "无法扫描已安装宿主。".to_string())
            })
    }).await.map_err(|_| "无法扫描已安装宿主。".to_string())?
}

#[tauri::command]
async fn install_host_integration(host: String) -> Result<(), String> {
    if !matches!(host.as_str(), "Aegisub" | "AutoSubs" | "SubtitleEdit" | "VLC" | "IINA" | "Buzz" | "Audacity" | "StemDeck") {
        return Err("请重新扫描已安装宿主。".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let status=std::process::Command::new(installed_host_tool()?)
            .args(["--install-host", &host]).output()
            .map_err(|_| "无法启动宿主接入。")?.status;
        match status.code() {
            Some(0) => Ok(()),
            Some(73) => Err("请先关闭宿主，再点击安装。".into()),
            _ => Err("未能接入宿主。请重新扫描后重试。".into()),
        }
    }).await.map_err(|_| "无法启动宿主接入。".to_owned())?
}

#[tauri::command]
async fn list_desktop_targets(context: State<'_, SourceContext>, path: String) -> Result<Vec<serde_json::Value>, String> {
    if !context.0.matches_desktop_media(&path, None) { return Ok(Vec::new()); }
    let origin = context.0.snapshot().filter(|ctx| ctx["source"] == "VLC")
        .and_then(|ctx| ctx["sessionId"].as_str().map(str::to_owned));
    tauri::async_runtime::spawn_blocking(move || desktop_delivery::targets(&path, origin.as_deref()))
        .await.map_err(|_| "Unable to check receiving windows".into())
}

#[tauri::command]
async fn send_desktop_result(
    context: State<'_, SourceContext>, target_id: String, path: String, transcript: serde_json::Value,
    source_sha256: Option<String>, translated: Option<bool>, prepared_audio: Option<serde_json::Value>,
    confirmed_media: Option<String>,
) -> Result<serde_json::Value, String> {
    let session = transcript.pointer("/inputIdentity/sourceSessionId").and_then(serde_json::Value::as_str)
        .ok_or("The result has no source session")?;
    if !context.0.matches_desktop_media(&path, Some(session)) {
        return Err("The result no longer belongs to the selected media.".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        desktop_delivery::send_transcript(&target_id, &path, desktop_delivery::TimedResult {
            confirmed_media: confirmed_media.as_deref(),
            transcript: &transcript, source_sha256: source_sha256.as_deref(),
            prepared_audio: prepared_audio.as_ref(), translated: translated.unwrap_or(false),
        })
    }).await.map_err(|_| "Unable to send to the receiving window".to_owned())?
}

#[tauri::command]
async fn get_runtime_status(manager:State<'_,WorkerManager>)->Result<serde_json::Value,String>{
    let worker=manager.0.clone();tauri::async_runtime::spawn_blocking(move||worker.inspect()).await.map_err(|_|"模型目录读取失败".to_string())?
}
#[tauri::command]
async fn resource_sources(window:tauri::WebviewWindow,manager:State<'_,WorkerManager>,mode:String)->Result<serde_json::Value,String>{
    let live=streaming_profile::is_live_window(&window);
    let worker=manager.0.clone();tauri::async_runtime::spawn_blocking(move||worker.sources_for(mode,live)).await.map_err(|_|"下载源设置失败".to_string())?
}
fn media_url_target(context: &SourceContext) -> Result<(String, url_media::OutputName), String> {
    let snapshot = context.0.snapshot().ok_or("来源不可用")?;
    let output_name = match snapshot["source"].as_str() {
        Some("AutoSubs") => url_media::OutputName::AutoSubsProject,
        Some("Subtitle Edit" | "Standalone") => url_media::OutputName::VideoTitle,
        _ => return Err("当前宿主没有声明此安全目标".into()),
    };
    let session = snapshot["sessionId"].as_str()
        .filter(|id| worker::valid_id(id)).ok_or("来源会话不可用")?;
    Ok((session.to_owned(), output_name))
}
fn media_session(context: &SourceContext) -> Result<String, String> {
    media_url_target(context).map(|(session, _)| session)
}

#[tauri::command]
async fn fetch_url_media(
    window: tauri::WebviewWindow,
    context: State<'_, SourceContext>,
    worker: State<'_, WorkerManager>,
    jobs: State<'_, UrlMediaManager>,
    operation_id: String,
    url: String,
) -> Result<serde_json::Value, String> {
    let (session, output_name) = media_url_target(&context)?;
    if !worker::valid_id(&operation_id) {
        return Err("任务身份无效".into());
    }
    let worker = worker.0.clone();
    let jobs = jobs.0.clone();
    let context = context.0.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let cache = worker::url_media_cache()?;
        let mode = worker.sources("read".into())?;
        let source = match mode["status"]["mode"].as_str() {
            Some("huggingface") => url_media::Source::HuggingFace,
            Some("modelscope") => url_media::Source::ModelScope,
            _ => url_media::Source::Auto,
        };
        let receipt = jobs.fetch(&cache, &session, &operation_id, &url, source, output_name, &worker::resolve_url_archive, |event| {
            let _ = window.emit("opencc-url-media", event);
        })?;
        if context.desktop_snapshot().is_some() {
            let path = receipt["filePath"].as_str().ok_or("Downloaded media path is unavailable")?;
            context.bind_desktop_media(path)?;
        }
        Ok(receipt)
    }).await.map_err(|_| "媒体准备任务失败".to_owned())?
}

#[tauri::command]
fn cancel_url_media(context: State<'_, SourceContext>, jobs: State<'_, UrlMediaManager>, operation_id: String) -> Result<bool, String> {
    jobs.0.cancel(&media_session(&context)?, &operation_id)
}

#[tauri::command]
fn release_url_media(context: State<'_, SourceContext>, jobs: State<'_, UrlMediaManager>, lease_id: String) -> Result<bool, String> {
    jobs.0.release(&media_session(&context)?, &lease_id)
}

#[tauri::command]
async fn start_generation(app:tauri::AppHandle,manager:State<'_,WorkerManager>,context:State<'_,SourceContext>,media_path:String,request_id:String,selection:serde_json::Value)->Result<(),String>{
    let source_context=context.0.snapshot();
    let source=source_context.as_ref().ok_or("来源不可用")?;
    let session=source.get("sessionId").and_then(serde_json::Value::as_str).ok_or("来源会话不可用")?.to_owned();
    if source.pointer("/media/filePath").and_then(serde_json::Value::as_str)!=Some(media_path.as_str()){return Err("来源媒体已变化，请重新打开 OpenCC".into());}
    let worker=manager.0.clone();tauri::async_runtime::spawn_blocking(move||worker.start(app,media_path,session,request_id,selection)).await.map_err(|_|"任务启动失败".to_string())?
}
#[tauri::command]
async fn verify_prepared(manager:State<'_,WorkerManager>,context:State<'_,SourceContext>,prepared:serde_json::Value)->Result<(),String>{
    context.0.verify_digest(&prepared,"sourceSha256")?;
    let source_context=context.0.snapshot();
    let source=source_context.as_ref().and_then(|v|v.pointer("/media/filePath")).and_then(serde_json::Value::as_str).ok_or("来源媒体不可用")?.to_owned();
    let worker=manager.0.clone();tauri::async_runtime::spawn_blocking(move||worker.verify_prepared(prepared,&source)).await.map_err(|_|"来源核验失败".to_string())?
}
#[tauri::command]
async fn verify_direct(manager:State<'_,WorkerManager>,context:State<'_,SourceContext>,identity:serde_json::Value)->Result<(),String>{
    context.0.verify_digest(&identity,"normalizedSha256")?;
    let source_context=context.0.snapshot();
    let source=source_context.as_ref().and_then(|v|v.pointer("/media/filePath")).and_then(serde_json::Value::as_str).ok_or("来源媒体不可用")?.to_owned();
    let worker=manager.0.clone();tauri::async_runtime::spawn_blocking(move||worker.verify_direct(identity,&source)).await.map_err(|_|"来源核验失败".to_string())?
}
#[tauri::command]
async fn verify_last_direct(manager:State<'_,WorkerManager>,context:State<'_,SourceContext>)->Result<(),String>{
    let source_context=context.0.snapshot();
    let source=source_context.as_ref().and_then(|v|v.pointer("/media/filePath")).and_then(serde_json::Value::as_str).ok_or("来源媒体不可用")?.to_owned();
    let worker=manager.0.clone();tauri::async_runtime::spawn_blocking(move||worker.verify_last_direct(&source)).await.map_err(|_|"来源核验失败".to_string())?
}
#[tauri::command]
fn release_media(manager:State<'_,WorkerManager>)->Result<(),String>{manager.0.release_media()}
#[tauri::command]
async fn ensure_media_tool(manager:State<'_,WorkerManager>,context:State<'_,SourceContext>,operation_id:String)->Result<serde_json::Value,String>{
    let source_context=context.0.snapshot();
    let session=source_context.as_ref().and_then(|v|v.get("sessionId")).and_then(serde_json::Value::as_str).ok_or("来源会话不可用")?.to_owned();
    let worker=manager.0.clone();tauri::async_runtime::spawn_blocking(move||worker.ensure_media_tool(session,operation_id)).await.map_err(|_|"媒体工具准备失败".to_string())?
}
#[tauri::command]
fn release_media_tool(manager:State<'_,WorkerManager>,lease_id:String)->Result<(),String>{manager.0.release_media_tool(&lease_id)}
#[tauri::command]
fn cancel_media_tool(manager:State<'_,WorkerManager>,context:State<'_,SourceContext>,operation_id:String)->Result<(),String>{
    let source_context=context.0.snapshot();
    let session=source_context.as_ref().and_then(|v|v.get("sessionId")).and_then(serde_json::Value::as_str).ok_or("来源会话不可用")?;
    manager.0.cancel_media_tool(session,&operation_id)
}
#[tauri::command]
async fn cancel_generation(manager:State<'_,WorkerManager>,request_id:String)->Result<(),String>{
    let worker=manager.0.clone();tauri::async_runtime::spawn_blocking(move||worker.cancel(request_id)).await.map_err(|_|"取消任务失败".to_string())?
}
#[tauri::command]
async fn start_text_translation(app:tauri::AppHandle,manager:State<'_,WorkerManager>,buzz_source:State<'_,SourceContext>,request_id:String,options:serde_json::Value,cues:serde_json::Value)->Result<(),String>{
    if buzz_source.0.snapshot().as_ref().is_some_and(|source|source["source"]=="Buzz"){return Err("Buzz only accepts new file tasks".into());}
    let worker=manager.0.clone();tauri::async_runtime::spawn_blocking(move||worker.translate(app,request_id,options,cues)).await.map_err(|_|"翻译任务启动失败".to_string())?
}
#[tauri::command]
async fn retry_generation(manager:State<'_,WorkerManager>,request_id:String,selection:serde_json::Value)->Result<(),String>{
    let worker=manager.0.clone();tauri::async_runtime::spawn_blocking(move||worker.retry(request_id,selection)).await.map_err(|_|"重试任务失败".to_string())?
}

#[tauri::command]
async fn record_start(stage:String,has_random_uuid:bool,has_structured_clone:bool,has_subtle_digest:bool,source_guard:Option<serde_json::Value>)->Result<(),String>{
    tauri::async_runtime::spawn_blocking(move||match source_guard{Some(record)=>worker::record_source_guard(stage,record),None=>worker::record_start(stage,has_random_uuid,has_structured_clone,has_subtle_digest)}).await.map_err(|_|"start observation task failed".to_string())?
}
#[tauri::command]
async fn record_apply(request_id:String,operation_id:String,started_utc:String,finished_utc:String,elapsed_ms:f64,status:String,displayed:Option<bool>,persisted:Option<bool>,submitted_utc:Option<String>,submit_to_reply_ms:Option<f64>,host_error:Option<String>)->Result<(),String>{
    tauri::async_runtime::spawn_blocking(move||worker::record_apply(request_id,operation_id,started_utc,finished_utc,elapsed_ms,status,displayed,persisted,submitted_utc,submit_to_reply_ms,host_error)).await.map_err(|_|"apply observation task failed".to_string())?
}

#[tauri::command]
async fn record_cancel(request_id:String,phase:String,requested_utc:String,ack_received:bool,cancel_accepted:Option<bool>,terminal_status:Option<String>,worker_exited:Option<bool>,apply_attempted:bool)->Result<(),String>{
    tauri::async_runtime::spawn_blocking(move||worker::record_cancel(request_id,phase,requested_utc,ack_received,cancel_accepted,terminal_status,worker_exited,apply_attempted)).await.map_err(|_|"cancel observation task failed".to_string())?
}

#[tauri::command]
async fn record_state_probe(request_id:String,state_probe:Option<serde_json::Value>)->Result<(),String>{
    tauri::async_runtime::spawn_blocking(move||worker::record_state_probe(request_id,state_probe)).await.map_err(|_|"state probe task failed".to_string())?
}

fn main() {
    let mut arguments = std::env::args_os().skip(1);
    if arguments.next().as_deref() == Some(std::ffi::OsStr::new("--verify-worker-identity")) {
        let result = match (arguments.next(), arguments.next()) {
            (Some(path), None) => worker::verify_worker_identity(std::path::Path::new(&path)),
            _ => Err("Expected one Worker executable path".into()),
        };
        match result {
            Ok(()) => std::process::exit(0),
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(2);
            }
        }
    }
    if let Some(launch) = file_host::FileHost::from_args() {
        match launch {
            Ok(host) => build_application(Some(host.context()), None, false, Some(host)),
            Err(error) => eprintln!("OpenCC could not open the file host session: {error}"),
        }
        return;
    }
    let buzz=match buzz_host::read_launch(){
        Some(Ok(launch))=>Some(launch),
        Some(Err(error))=>{eprintln!("OpenCC could not connect to Buzz: {error}");return;},
        None=>None,
    };
    let is_buzz=buzz.is_some();
    let (context,bridge)=if let Some((context,bridge))=buzz{
        (Some(context),Some(bridge))
    }else{
        read_native_host()
    };
    build_application(context,bridge,is_buzz,None);
}

fn read_native_host()->(Option<serde_json::Value>,Option<std::sync::Arc<bridge::HostBridge>>){

    #[cfg(windows)]
    let (context,handles)=read_launch();
    #[cfg(windows)]
    let session=context.as_ref().and_then(|v|v.get("sessionId")).and_then(serde_json::Value::as_str).filter(|s|!s.is_empty()&&s.len()<=128).map(str::to_owned);
    #[cfg(windows)]
    let bridge=match (handles,session){(Some((r,w)),Some(s))=>Some(unsafe{bridge::HostBridge::from_handles(r,w,s)}),(Some((r,w)),None)=>{unsafe{CloseHandle(r as _);CloseHandle(w as _);}None},_=>None};
    #[cfg(target_os="macos")]
    let (context, bridge) = {
        let args: Vec<_> = std::env::args().skip(1).collect();
        if args.is_empty() || matches!(args.as_slice(), [arg] if arg.starts_with("-psn_")) {
            (None, None)
        } else {
            match read_mac_launch(&args) {
                Ok((context, bridge)) => (Some(context), Some(bridge)),
                Err(error) => {
                    eprintln!("OpenCC host connection failed: {error}");
                    std::process::exit(1);
                }
            }
        }
    };
    (context,bridge)
}

fn build_application(context:Option<serde_json::Value>,bridge:Option<std::sync::Arc<bridge::HostBridge>>,is_buzz:bool,file_host:Option<file_host::FileHost>){
    #[cfg(target_os="macos")] let closing_bridge=bridge.clone();
    let standalone = context.is_none() && bridge.is_none() && file_host.is_none();
    let startup = tauri::generate_context!();
    let show_home = standalone && streaming_profile::available();
    let page = if show_home { workspace_entry::Page::Home } else { workspace_entry::Page::Offline };
    let workspace = match workspace_entry::Workspace::new(&startup.config().identifier, standalone, page) {
        Ok(workspace) => workspace,
        Err(error) => { streaming_profile::prompt(page, error); return; }
    };
    let builder=tauri::Builder::default()
        .manage(workspace)
        .manage(std::sync::Arc::new(stem_task::StemManager::default()))
        .register_asynchronous_uri_scheme_protocol("opencc-stem", |context, request, responder| {
            let manager = context.app_handle().state::<std::sync::Arc<stem_task::StemManager>>().inner().clone();
            tauri::async_runtime::spawn_blocking(move || responder.respond(stem_task::audio_response(&manager, request)));
        })
        .manage(SourceContext(std::sync::Arc::new(current_media::SourceState::new(context.or_else(|| Some(current_media::SourceState::desktop_context())))))).manage(BridgeState(bridge)).manage(FileHostState(file_host)).manage(WorkerManager(std::sync::Arc::new(worker::WorkerState::default()))).manage(UrlMediaManager(std::sync::Arc::new(url_media::State::default())));
    #[cfg(target_os="macos")]
    let builder=builder.setup(move|app|{
        runtime_paths::initialize(app.path().app_data_dir()?).map_err(std::io::Error::other)?;
        if let Ok(local) = app.path().app_local_data_dir() { recording_recovery::initialize(local); }
        folder_preferences::initialize(app.path().app_data_dir()?, app.path().document_dir().ok(), app.path().download_dir().ok());
        if show_home { streaming_profile::add_menu(app)?; }
        if let Some(channel)=closing_bridge {
            if is_buzz { if let Some(window)=app.get_webview_window("main") { window.set_title("OpenCC")?; } }
            let handle=app.handle().clone();
            channel.on_close(Box::new(move||{handle.exit(0);}));
        }
        Ok(())
    });
    builder
        .on_window_event(move |window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" && window.get_webview_window("main")
                    .is_some_and(|main| live_close::requested(&main)) {
                    api.prevent_close();
                }
            }
            if matches!(event,tauri::WindowEvent::Destroyed) { live_dictation::close(); live_playback::close(); }
        })
        .invoke_handler(workspace_entry::guard(tauri::generate_handler![stem_task::list_stem_models,stem_task::start_stem_separation,stem_task::cancel_stem_separation,stem_task::discard_stem_result,stem_task::accept_original_stems,stem_task::save_stem_result,stem_delivery::list_stem_targets,stem_task::send_stem_result,scan_installed_hosts,install_host_integration,folder_preferences,choose_folder_preference,open_folder_preference,reset_folder_preference,return_file_host_result,list_desktop_targets,send_desktop_result,get_source_context,choose_input_media,host_request,get_runtime_status,resource_sources,fetch_url_media,cancel_url_media,release_url_media,start_generation,start_text_translation,cancel_generation,retry_generation,record_apply,record_cancel,record_state_probe,record_start,verify_prepared,verify_direct,verify_last_direct,release_media,save_result_srt,ensure_media_tool,release_media_tool,cancel_media_tool,workspace_entry::workspace_language,workspace_entry::current_workspace,workspace_entry::select_workspace,live_close::resolve_live_close,live_close::recover_live_recordings,live_audio::list_live_inputs,live_dictation::set_live_shortcut,live_dictation::dismiss_live_dictation,live_playback::prepare_live_recording,live_playback::start_live_microphone,live_playback::stop_live_microphone,live_playback::live_caption_action,live_recording::save_live_recording,streaming_profile::get_streaming_profile,streaming_profile::streaming_models,streaming_profile::set_streaming_options,streaming_profile::live_model_resources,streaming_profile::prepare_live_model,streaming_profile::cancel_live_model]))
        .build(startup).expect("OpenCC startup failed")
        .run(|app, event| {
            // Cmd+Q and Quit from the Dock can bypass the red close button.
            if let tauri::RunEvent::ExitRequested { api, .. } = event {
                if app.get_webview_window("main").is_some_and(|main| live_close::requested(&main)) {
                    api.prevent_exit();
                }
            }
        });
}
