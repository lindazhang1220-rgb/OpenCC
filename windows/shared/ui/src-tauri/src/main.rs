#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::{ffi::c_void, ptr};
use tauri::{Emitter, Manager, State};
mod bridge;
mod buzz_host;
mod native_media_choice;
mod native_media_focus;
mod audio;
mod compute_device;
mod worker;
mod source_guard_log;
mod export;
#[path = "../../../../../integrations/file-host/file_host.rs"]
mod file_host;
#[path = "../../../../../integrations/file-host/folder_preferences.rs"]
mod folder_preferences;
#[path = "../../../../../integrations/file-host/desktop_delivery.rs"]
mod desktop_delivery;
mod potplayer;
mod current_media;
#[path = "../../../../../integrations/stem-separation/stem_task.rs"]
mod stem_task;
#[path = "../../../../../integrations/stem-separation/stem_delivery.rs"]
mod stem_delivery;
mod url_media;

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

fn read_context(handle:usize,bytes:usize) -> Option<serde_json::Value> {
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

fn read_launch() -> (Option<serde_json::Value>,Option<(usize,usize)>) {
    let args:Vec<String>=std::env::args().skip(1).collect();
    if !(args.len()==4||args.len()==8) || args[0]!="--context-handle" || args[2]!="--context-bytes" {return (None,None);}
    let (Ok(handle),Ok(bytes))=(args[1].parse::<usize>(),args[3].parse::<usize>()) else{return (None,None)};
    let context=read_context(handle,bytes);
    if args.len()!=8 || args[4]!="--bridge-read" || args[6]!="--bridge-write" {return (context,None);}
    let (Ok(read),Ok(write))=(args[5].parse::<usize>(),args[7].parse::<usize>()) else{return (context,None)};
    if read==0||write==0||read==write||read==handle||write==handle||unsafe{GetFileType(read as _)}!=3||unsafe{GetFileType(write as _)}!=3{return (context,None);}
    (context,Some((read,write)))
}

#[tauri::command]
fn get_source_context(context: State<'_,SourceContext>) -> Option<serde_json::Value> { context.0.snapshot() }

#[tauri::command]
async fn choose_input_media(window:tauri::WebviewWindow,bridge:State<'_,BridgeState>,context:State<'_,SourceContext>,title:String,operation_id:Option<String>)->Result<serde_json::Value,String>{
    if context.0.snapshot().as_ref().and_then(|v|v.get("source")).and_then(serde_json::Value::as_str).is_none_or(|v|!matches!(v,"Subtitle Edit"|"AutoSubs"|"Buzz"|"Standalone")){return Err("Media selection is not available for this host".into());}
    if context.0.snapshot().as_ref().and_then(|v|v.get("source")).and_then(serde_json::Value::as_str)==Some("AutoSubs"){
        let channel=bridge.0.clone().ok_or("host bridge unavailable")?;let operation=operation_id.ok_or("Native media choice operation is missing")?;
        return native_media_focus::choose(window,channel,operation,title).await;
    }
    let owner=window.hwnd().map_err(|_|"Media picker window unavailable")?.0 as isize;
    let context = context.0.clone();
    tauri::async_runtime::spawn_blocking(move||export::choose_media(owner,title).and_then(|path|Ok(match path{Some(path)=>{context.bind_desktop_media(path.to_str().ok_or("Media path could not be read")?)?;serde_json::json!({"status":"selected","path":path})},None=>serde_json::json!({"status":"cancelled"})}))).await.map_err(|_|"Media picker task failed".to_string())?
}

#[tauri::command]
fn folder_preferences()->folder_preferences::FolderPreferences{
    folder_preferences::snapshot(worker::default_model_directory().ok())
}

#[tauri::command]
async fn choose_folder_preference(window:tauri::WebviewWindow,kind:folder_preferences::FolderKind,title:String)->Result<folder_preferences::FolderPreferences,String>{
    let owner=window.hwnd().map_err(|_|"文件夹选择窗口不可用")?.0 as isize;
    tauri::async_runtime::spawn_blocking(move||{
        if let Some(path)=export::choose_folder(owner,title)? {
            folder_preferences::save(kind,&path)?;
        }
        Ok(folder_preferences())
    }).await.map_err(|_|"无法选择文件夹".to_string())?
}

#[tauri::command]
fn open_folder_preference(kind: folder_preferences::FolderKind) -> Result<folder_preferences::FolderPreferences, String> {
    folder_preferences::open(kind, worker::default_model_directory().ok())?;
    Ok(folder_preferences())
}

#[tauri::command]
fn reset_folder_preference(kind:folder_preferences::FolderKind)->Result<folder_preferences::FolderPreferences,String>{
    folder_preferences::reset(kind)?;
    Ok(folder_preferences())
}

#[tauri::command]
async fn save_result_srt(window:tauri::WebviewWindow,transcript:serde_json::Value)->Result<serde_json::Value,String>{
    let owner=window.hwnd().map_err(|_|"保存窗口不可用")?.0 as isize;
    tauri::async_runtime::spawn_blocking(move||export::save_srt(transcript,owner)).await.map_err(|_|"保存任务失败".to_string())?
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
#[tauri::command]
async fn scan_installed_hosts() -> Result<Vec<serde_json::Value>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        use std::os::windows::process::CommandExt;
        let root=worker::host_installation_root()?;
        let scanner=root.join("ScanInstalledHosts.ps1");
        if !scanner.is_file(){return Err("请使用 OpenCC Setup 扫描新宿主。".into());}
        let system=std::env::var_os("SystemRoot").ok_or("Windows system directory is unavailable")?;
        std::process::Command::new(std::path::PathBuf::from(system).join("System32/WindowsPowerShell/v1.0/powershell.exe"))
            .creation_flags(0x08000000).args(["-NoProfile","-NonInteractive","-ExecutionPolicy","Bypass","-File"])
            .arg(scanner).arg("-InstallRoot").arg(root).output()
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
async fn install_host_integration(app: tauri::AppHandle, host: String) -> Result<(), String> {
    use tauri::Manager;
    if !matches!(host.as_str(), "Aegisub" | "AutoSubs" | "SubtitleEdit" | "VLC" | "PotPlayer" | "Buzz" | "Audacity" | "StemDeck") {
        return Err("请重新扫描已安装宿主。".into());
    }
    worker::host_installation_root()?;
    let setup = app.path().local_data_dir().map_err(|_| "无法启动宿主接入。")?
        .join("OpenCC/Installer/OpenCCPluginSetup.exe");
    if !setup.is_file() { return Err("请重新运行当前版本的 OpenCC Setup。".into()); }
    tauri::async_runtime::spawn_blocking(move || {
        use std::os::windows::process::CommandExt;
        let status = std::process::Command::new(setup)
            .arg("/S")
            .arg(format!("/HOST={host}"))
            .creation_flags(0x08000000)
            .status()
            .map_err(|_| "无法启动宿主接入。".to_owned())?;
        let code = status.code().unwrap_or(1);
        match code {
            0 => Ok(()),
            73 => Err("请先关闭宿主，再点击安装。".into()),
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
async fn resource_sources(manager:State<'_,WorkerManager>,mode:String)->Result<serde_json::Value,String>{
    let worker=manager.0.clone();tauri::async_runtime::spawn_blocking(move||worker.sources(mode)).await.map_err(|_|"下载源设置失败".to_string())?
}
fn media_session(context: &SourceContext) -> Result<String, String> {
    let snapshot = context.0.snapshot().ok_or("来源不可用")?;
    match snapshot["source"].as_str() {
        Some("Subtitle Edit" | "AutoSubs" | "Standalone") => snapshot["sessionId"].as_str()
            .filter(|id| worker::valid_id(id)).map(str::to_owned).ok_or("来源会话不可用".into()),
        _ => Err("当前宿主没有声明此安全目标".into()),
    }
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
    let session = media_session(&context)?;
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
        let receipt = jobs.fetch(&cache, &session, &operation_id, &url, source, &worker::resolve_url_archive, |event| {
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
    let mode = arguments.next();
    let prepare_potplayer = mode.as_deref() == Some(std::ffi::OsStr::new("--prepare-potplayer-media"));
    if prepare_potplayer || mode.as_deref() == Some(std::ffi::OsStr::new("--launch-potplayer-media")) {
        let result = match (arguments.next(), arguments.next()) {
            (Some(media), None) => launch_potplayer_media(std::path::Path::new(&media), prepare_potplayer),
            _ => Err("Expected one PotPlayer local file".into()),
        };
        if let Err(error) = result {
            eprintln!("{error}");
            std::process::exit(2);
        }
        return;
    }
    if mode.as_deref() == Some(std::ffi::OsStr::new("--verify-worker-identity")) {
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
    if let Some(uri) = mode.as_deref().and_then(std::ffi::OsStr::to_str).filter(|arg| arg.starts_with("opencc-potplayer:")) {
        if arguments.next().is_none() {
            match file_host::FileHost::from_potplayer_uri(uri) {
                Ok(host) => build_application(Some(host.context()), None, false, Some(host)),
                Err(error) => eprintln!("OpenCC could not open the PotPlayer session: {error}"),
            }
        }
        return;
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

fn launch_potplayer_media(media: &std::path::Path, prepare_only: bool) -> Result<(), Box<dyn std::error::Error>> {
    if !media.is_absolute() || !media.is_file() {
        return Err("Open an offline local media file in PotPlayer first".into());
    }
    let cache = std::env::var_os("LOCALAPPDATA").ok_or("No local application data directory")?;
    let sessions = std::path::PathBuf::from(cache).join("OpenCC").join("PotPlayer");
    std::fs::create_dir_all(&sessions)?;
    let id = uuid::Uuid::new_v4().simple().to_string();
    let session = sessions.join(&id);
    std::fs::create_dir(&session)?;
    let request = session.join("request.json");
    let file = media.canonicalize()?;
    let receiver = potplayer::originating_target(media)
        .or_else(|| potplayer::originating_target(&file));
    let payload = serde_json::json!({
        "host": "PotPlayer", "sessionId": id, "mediaPath": media, "receiverId": receiver
    });
    std::fs::write(&request, serde_json::to_vec(&payload)?)?;
    if prepare_only {
        use std::io::Write;
        writeln!(std::io::stdout().lock(), "opencc-potplayer:{id}")?;
    } else {
        potplayer::launch_detached(&request)?;
    }
    Ok(())
}


fn read_native_host()->(Option<serde_json::Value>,Option<std::sync::Arc<bridge::HostBridge>>){

    let (context,handles)=read_launch();
    let session=context.as_ref().and_then(|v|v.get("sessionId")).and_then(serde_json::Value::as_str).filter(|s|!s.is_empty()&&s.len()<=128).map(str::to_owned);
    let bridge=match (handles,session){(Some((r,w)),Some(s))=>Some(unsafe{bridge::HostBridge::from_handles(r,w,s)}),(Some((r,w)),None)=>{unsafe{CloseHandle(r as _);CloseHandle(w as _);}None},_=>None};
    (context,bridge)
}

fn build_application(context:Option<serde_json::Value>,bridge:Option<std::sync::Arc<bridge::HostBridge>>,is_buzz:bool,file_host:Option<file_host::FileHost>){
    let closing_bridge=if is_buzz{bridge.clone()}else{None};
    tauri::Builder::default()
        .manage(std::sync::Arc::new(stem_task::StemManager::default()))
        .register_asynchronous_uri_scheme_protocol("opencc-stem", |context, request, responder| {
            let manager = context.app_handle().state::<std::sync::Arc<stem_task::StemManager>>().inner().clone();
            tauri::async_runtime::spawn_blocking(move || responder.respond(stem_task::audio_response(&manager, request)));
        })
        .manage(SourceContext(std::sync::Arc::new(current_media::SourceState::new(context.or_else(|| Some(current_media::SourceState::desktop_context())))))).manage(BridgeState(bridge)).manage(FileHostState(file_host)).manage(WorkerManager(std::sync::Arc::new(worker::WorkerState::default()))).manage(UrlMediaManager(std::sync::Arc::new(url_media::State::default())))
        .setup(move|app|{
            folder_preferences::initialize(app.path().app_data_dir()?, app.path().document_dir().ok(), app.path().download_dir().ok());
            if let Some(channel)=closing_bridge{
                if let Some(window)=app.get_webview_window("main"){window.set_title("OpenCC")?;}
                let handle=app.handle().clone();
                channel.on_close(Box::new(move||handle.exit(0)));
            }
            Ok(())
        })
        .on_window_event(move |_, event| {
            if is_buzz {
                match event {
                    tauri::WindowEvent::CloseRequested { .. } => eprintln!("OpenCC Buzz window: close requested"),
                    tauri::WindowEvent::Destroyed => eprintln!("OpenCC Buzz window: destroyed"),
                    _ => {}
                }
            }
        })
        .invoke_handler(tauri::generate_handler![stem_task::list_stem_models,stem_task::start_stem_separation,stem_task::cancel_stem_separation,stem_task::discard_stem_result,stem_task::accept_original_stems,stem_task::save_stem_result,stem_delivery::list_stem_targets,stem_task::send_stem_result,scan_installed_hosts,install_host_integration,folder_preferences,choose_folder_preference,open_folder_preference,reset_folder_preference,return_file_host_result,list_desktop_targets,send_desktop_result,get_source_context,choose_input_media,host_request,get_runtime_status,resource_sources,fetch_url_media,cancel_url_media,release_url_media,start_generation,start_text_translation,cancel_generation,retry_generation,record_apply,record_cancel,record_state_probe,verify_prepared,verify_direct,verify_last_direct,release_media,save_result_srt,ensure_media_tool,release_media_tool,cancel_media_tool,record_start])
        .run(tauri::generate_context!()).expect("OpenCC prototype failed");
}
