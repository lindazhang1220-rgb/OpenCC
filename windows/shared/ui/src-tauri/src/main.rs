#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::{ffi::c_void, ptr};
use tauri::{Emitter, Manager, State};
mod bridge;
mod buzz_host;
mod native_media_choice;
mod native_media_focus;
mod audio;
mod worker;
mod source_guard_log;
mod export;
mod current_media;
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
    if context.0.snapshot().as_ref().and_then(|v|v.get("source")).and_then(serde_json::Value::as_str).is_none_or(|v|!matches!(v,"Subtitle Edit"|"AutoSubs"|"Buzz")){return Err("Media selection is not available for this host".into());}
    if context.0.snapshot().as_ref().and_then(|v|v.get("source")).and_then(serde_json::Value::as_str)==Some("AutoSubs"){
        let channel=bridge.0.clone().ok_or("host bridge unavailable")?;let operation=operation_id.ok_or("Native media choice operation is missing")?;
        return native_media_focus::choose(window,channel,operation,title).await;
    }
    let owner=window.hwnd().map_err(|_|"Media picker window unavailable")?.0 as isize;
    tauri::async_runtime::spawn_blocking(move||export::choose_media(owner,title).map(|path|match path{Some(path)=>serde_json::json!({"status":"selected","path":path}),None=>serde_json::json!({"status":"cancelled"})})).await.map_err(|_|"Media picker task failed".to_string())?
}

#[tauri::command]
async fn save_result_srt(window:tauri::WebviewWindow,transcript:serde_json::Value)->Result<serde_json::Value,String>{
    let owner=window.hwnd().map_err(|_|"保存窗口不可用")?.0 as isize;
    tauri::async_runtime::spawn_blocking(move||export::save_srt(transcript,owner)).await.map_err(|_|"保存任务失败".to_string())?
}

#[tauri::command]
async fn host_request(bridge:State<'_,BridgeState>,context:State<'_,SourceContext>,action:String,payload:serde_json::Value,operation_id:Option<String>)->Result<serde_json::Value,String>{
    let bridge=bridge.0.clone().ok_or("host bridge unavailable")?;
    let source=context.0.clone();
    tauri::async_runtime::spawn_blocking(move||source.request(action,payload,operation_id,|action,payload,operation|bridge.request(action,payload,operation))).await.map_err(|_|"host request task failed".to_string())?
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
        Some("Subtitle Edit" | "AutoSubs") => snapshot["sessionId"].as_str()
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
    tauri::async_runtime::spawn_blocking(move || {
        let cache = worker::url_media_cache()?;
        let mode = worker.sources("read".into())?;
        let source = match mode["status"]["mode"].as_str() {
            Some("huggingface") => url_media::Source::HuggingFace,
            Some("modelscope") => url_media::Source::ModelScope,
            _ => url_media::Source::Auto,
        };
        jobs.fetch(&cache, &session, &operation_id, &url, source, &worker::resolve_url_archive, |event| {
            let _ = window.emit("opencc-url-media", event);
        })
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
    build_application(context,bridge,is_buzz);
}

fn read_native_host()->(Option<serde_json::Value>,Option<std::sync::Arc<bridge::HostBridge>>){

    let (context,handles)=read_launch();
    let session=context.as_ref().and_then(|v|v.get("sessionId")).and_then(serde_json::Value::as_str).filter(|s|!s.is_empty()&&s.len()<=128).map(str::to_owned);
    let bridge=match (handles,session){(Some((r,w)),Some(s))=>Some(unsafe{bridge::HostBridge::from_handles(r,w,s)}),(Some((r,w)),None)=>{unsafe{CloseHandle(r as _);CloseHandle(w as _);}None},_=>None};
    (context,bridge)
}

fn build_application(context:Option<serde_json::Value>,bridge:Option<std::sync::Arc<bridge::HostBridge>>,is_buzz:bool){
    let closing_bridge=if is_buzz{bridge.clone()}else{None};
    tauri::Builder::default().manage(SourceContext(std::sync::Arc::new(current_media::SourceState::new(context)))).manage(BridgeState(bridge)).manage(WorkerManager(std::sync::Arc::new(worker::WorkerState::default()))).manage(UrlMediaManager(std::sync::Arc::new(url_media::State::default())))
        .setup(move|app|{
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
        .invoke_handler(tauri::generate_handler![get_source_context,choose_input_media,host_request,get_runtime_status,resource_sources,fetch_url_media,cancel_url_media,release_url_media,start_generation,start_text_translation,cancel_generation,retry_generation,record_apply,record_cancel,record_state_probe,verify_prepared,verify_direct,verify_last_direct,release_media,save_result_srt,ensure_media_tool,release_media_tool,cancel_media_tool,record_start])
        .run(tauri::generate_context!()).expect("OpenCC prototype failed");
}
