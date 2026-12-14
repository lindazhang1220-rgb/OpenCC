#[path = "../../../../../integrations/streaming/model_source_hint.rs"]
mod model_source_hint;

use crate::audio::{file_sha256,validate_wav};
use serde_json::{json,Value};
use std::{fs,io::{BufRead,BufReader,Read,Write},os::windows::{process::CommandExt,fs::{OpenOptionsExt,MetadataExt}},path::{Path,PathBuf},
    process::{Child,ChildStdin,Command,Stdio},sync::Mutex,thread};
use tauri::{AppHandle,Emitter};
const MAX_FRAME:usize=16*1024*1024;
const WORKER_HASH:&str="794f4a17e353e2e961d071a7746f8a60bc52b1400138737aec2db7eebe650358";
const BUNDLE_WORKER_HASH:&str="901a6e246838859ca2d63a80dfcc224042f2e8eb7b9a12ee992af7b697f8b814";
const RUMBLE_RESOURCE_WORKER_HASH:&str="1202b168f2f37d90c572722b56fbae7f869b8cf6dfba7e4a1ac59e3306771129";
const CONTROLLER_RESOURCE_WORKER_HASH:&str="b2b1eb903c84de491741dbbc47a1d9e3376b30dfa9db6b2c1dba9bd224d10541";
const LIVE_ALIGNMENT_WORKER_HASH:&str="b766ffb45ca3ed2b8147e27c09185f4a92a4175dc4f6d9ac05411bae397d26be";
const LIVE_PREPARE_WORKER_HASH:&str="193f242fe0cb82067eb4c852e157133c3faa666b040ff192eb977bbcdf9350a1";
// This worker also serves ordinary subtitle generation. Build with
// --features worker-http and verify automaticHttpPreparation via --inspect.
const LIVE_FINAL_WORD_WORKER_HASH:&str="fe8ca5d0a1e26356f96dff63250d613756958f20a56ee717e61ce4c4475164f2";
const LIVE_PAUSE_WORKER_HASH:&str="366394e246739c729038db2485c86f0748828748b722cee2b7b2ded9a275029e";
const LIVE_SOURCE_WORKER_HASH:&str="070b56ba906b9fe4c9b310b03d0313a49b3882e695bc4242b22eb8c867602aba";
const ORUKEET_RESOURCE_WORKER_HASH:&str="7349c87ef6a8f731af0cb01e4990f9e595de6c646d522ad953beb839408c90e6";
struct Process {child:Child,input:ChildStdin,last:Option<(Value,Value,Value)>}
struct MediaGuard{_files:Vec<fs::File>,source:String,source_sha:String,audio:Option<(String,String)>}
struct ToolProcess{child:Child,input:Option<ChildStdin>,lease_id:String,session:String,operation:String,ready:bool}

impl ToolProcess {
    fn finish(mut self, cancel: bool) {
        if let Some(mut input) = self.input.take() {
            let action = if cancel || !self.ready { "cancel" } else { "release" };
            let _ = writeln!(input, "{action}:{}", self.lease_id);
            let _ = input.flush();
        }
        thread::spawn(move || {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
            while std::time::Instant::now() < deadline {
                match self.child.try_wait() {
                    Ok(Some(_)) => return,
                    Ok(None) => thread::sleep(std::time::Duration::from_millis(40)),
                    Err(_) => break,
                }
            }
            let _ = self.child.kill();
            let _ = self.child.wait();
        });
    }
}
pub struct WorkerState {inner:Mutex<Option<Process>>,catalog:Mutex<Option<Value>>,media_guard:Mutex<Option<MediaGuard>>,tool_guard:Mutex<Option<ToolProcess>>}
impl Default for WorkerState{fn default()->Self{Self{inner:Mutex::new(None),catalog:Mutex::new(None),media_guard:Mutex::new(None),tool_guard:Mutex::new(None)}}}
fn error(message:&str)->String{message.to_string()}
pub(crate) fn read_guard(path:&Path)->Result<fs::File,String>{
    let meta=fs::symlink_metadata(path).map_err(|_|"来源文件不可用")?;
    if !meta.is_file()||meta.file_attributes()&0x400!=0{return Err("来源文件不支持安全核验".into());}
    fs::OpenOptions::new().read(true).share_mode(1).open(path).map_err(|_|"来源文件正在修改，无法安全送回".into())
}
pub fn valid_id(id:&str)->bool{!id.is_empty()&&id.len()<=128&&id.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'-'||b==b'_')}
// Resource preparation and capability checks use the same installed binary.
// Share the guarded verification with the model loader. Only an actual digest
// mismatch can take the compatibility path for a previous supported Worker.
fn worker_digest(path: &Path) -> Result<String, String> {
    let pin = [(path.to_path_buf(), LIVE_FINAL_WORD_WORKER_HASH.to_owned())];
    match crate::streaming_profile::verified_assets::verify(&pin) {
        Ok(()) => Ok(LIVE_FINAL_WORD_WORKER_HASH.to_owned()),
        Err(reason) if reason == "live_digest_mismatch" => file_sha256(path),
        Err(_) => Err("识别组件身份不匹配".into()),
    }
}

fn live_model_support_for_verified_worker(path: &Path) -> Result<(usize, bool), String> {
    match worker_digest(path)?.as_str() {
        WORKER_HASH => Ok((4, false)),
        BUNDLE_WORKER_HASH => Ok((5, false)),
        RUMBLE_RESOURCE_WORKER_HASH => Ok((6, false)),
        CONTROLLER_RESOURCE_WORKER_HASH => Ok((6, true)),
        ORUKEET_RESOURCE_WORKER_HASH | LIVE_SOURCE_WORKER_HASH | LIVE_ALIGNMENT_WORKER_HASH | LIVE_PAUSE_WORKER_HASH | LIVE_PREPARE_WORKER_HASH | LIVE_FINAL_WORD_WORKER_HASH => Ok((7, true)),
        _ => Err("识别组件身份不匹配".into()),
    }
}

pub fn verify_worker_identity(path: &Path) -> Result<(), String> {
    live_model_support_for_verified_worker(path).map(|_| ())
}

pub(crate) fn installed_live_model_resources() -> Result<(usize, bool), String> {
    let worker = configured_path(&installed_configuration()?, "workerExecutable")?;
    live_model_support_for_verified_worker(&worker)
}

fn installed_configuration()->Result<Value,String>{
    let exe=std::env::current_exe().map_err(|e|e.to_string())?;
    let base=exe.parent().ok_or("Missing application directory")?;
    serde_json::from_slice(&fs::read(base.join("validation-config.json")).map_err(|_|"验证资源配置不可用")?).map_err(|_|"验证资源配置无效".into())
}
fn configured_path(cfg:&Value,key:&str)->Result<PathBuf,String>{
    let path=PathBuf::from(cfg.get(key).and_then(Value::as_str).ok_or("验证资源配置不完整")?);
    if !path.is_absolute(){return Err("验证资源路径无效".into());}
    Ok(path)
}
pub fn host_installation_root()->Result<PathBuf,String>{
    let worker=configured_path(&installed_configuration()?, "workerExecutable")?;
    let root=worker.parent().and_then(Path::parent).ok_or("无效的 OpenCC 安装位置。")?;
    if !root.join("install-state.json").is_file(){return Err("请使用 OpenCC Setup 扫描新宿主。".into());}
    Ok(root.to_owned())
}
pub fn default_model_directory()->Result<PathBuf,String>{
    configured_path(&installed_configuration()?, "cacheDirectory")
}
pub(crate) fn live_resource_paths() -> Result<(PathBuf, PathBuf), String> {
    let cfg = installed_configuration()?;
    let cache = match crate::folder_preferences::live_model_directory() {
        Some(path) => path,
        None => configured_path(&cfg, "cacheDirectory")?,
    };
    Ok((configured_path(&cfg, "resourceDirectory")?, cache))
}
fn managed_resource_config(cfg:&Value,live:bool)->Result<(PathBuf,PathBuf,PathBuf,PathBuf),String>{
    let get=|key|configured_path(cfg,key);
    let selected = if live { crate::folder_preferences::live_model_directory() }
        else { crate::folder_preferences::active_model_directory() };
    let cache=match selected {
        Some(path)=>path,
        None=>get("cacheDirectory")?,
    };
    let worker=get("workerExecutable")?;let resources=get("resourceDirectory")?;let runner=get("taskHostExecutable")?;
    if !worker.is_file()||!runner.is_file()||!resources.join("distribution.json").is_file(){
        return Err(if live {"live_installation_invalid"} else {"验证所需资源不可用"}.into());
    }
    if !cache.is_dir(){return Err("验证所需资源不可用".into());}
    verify_task_files(cfg,&runner).map_err(|error| if live {"live_installation_invalid".to_owned()} else {error})?;
    let physical=fs::canonicalize(&cache).map_err(|e|e.to_string())?;
    crate::folder_preferences::validate_model_directory(&physical)?;
    verify_worker_identity(&worker).map_err(|error| if live {"live_installation_invalid".to_owned()} else {error})?;
    Ok((runner,worker,resources,cache))
}

fn verify_task_files(cfg:&Value,runner:&Path)->Result<(),String>{
    let runtime=runner.parent().ok_or("任务运行时目录无效")?;let files=cfg.get("taskHostFiles").and_then(Value::as_array).ok_or("任务运行时清单不可用")?;
    if files.is_empty()||files.len()>512{return Err("任务运行时清单无效".into());}
    let mut names=std::collections::HashSet::new();
    // Offline and Live both prepare resources with this runtime. Reuse the
    // guarded model verifier for large binaries. Hash small files directly
    // so they don't displace model identities from its bounded cache.
    let mut large = Vec::new();
    for item in files{
        let name=item.get("name").and_then(Value::as_str).ok_or("任务运行时清单无效")?;
        let expected=item.get("sha256").and_then(Value::as_str).ok_or("任务运行时清单无效")?;
        if name.is_empty()||Path::new(name).file_name().and_then(|v|v.to_str())!=Some(name)||!names.insert(name.to_ascii_lowercase())||expected.len()!=64{return Err("任务运行时清单无效".into());}
        let path = runtime.join(name);
        if fs::metadata(&path).is_ok_and(|m| m.len() >= 256 * 1024) {
            large.push((path, expected.to_owned()));
        } else if file_sha256(&path)?!=expected{return Err("任务运行时身份不匹配".into());}
    }
    if !names.contains("taskhostrunner.exe")||!names.contains("taskhostrunner.dll")||!names.contains("opencc.plugin.taskhost.dll")||!names.contains("opencc.workerclient.dll")||!names.contains("coreclr.dll") {return Err("任务运行时清单不完整".into());}
    if !large.is_empty() {
        crate::streaming_profile::verified_assets::verify(&large)
            .map_err(|_| "任务运行时身份不匹配")?;
    }
    Ok(())
}

#[test]
fn malformed_runtime_inventory_requires_live_repair() {
    let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    fs::create_dir(&root).unwrap();
    let catalog = root.join("distribution.json");
    fs::write(&catalog, b"{}").unwrap();
    let binary = std::env::current_exe().unwrap();
    let cfg = serde_json::json!({
        "workerExecutable":binary, "taskHostExecutable":binary,
        "resourceDirectory":root, "cacheDirectory":root,
        "taskHostFiles":{"value":[],"Count":220}
    });
    assert_eq!(managed_resource_config(&cfg,true).unwrap_err(),"live_installation_invalid");
    assert_eq!(managed_resource_config(&cfg,false).unwrap_err(),"任务运行时清单不可用");
    fs::remove_file(catalog).unwrap();
    fs::remove_dir(root).unwrap();
}
fn config()->Result<(PathBuf,PathBuf,PathBuf,PathBuf,PathBuf),String>{
    config_for(false)
}
fn config_for(live:bool)->Result<(PathBuf,PathBuf,PathBuf,PathBuf,PathBuf),String>{
    let cfg=installed_configuration()?;
    let diagnostics=configured_path(&cfg,"diagnosticsDirectory")?;
    let (runner,worker,resources,cache)=managed_resource_config(&cfg,live)?;
    Ok((runner,worker,resources,cache,diagnostics))
}
pub fn url_media_cache() -> Result<PathBuf, String> {
    let (_, _, _, cache, _) = config()?;
    Ok(cache)
}

pub fn resolve_url_archive(
    request: &crate::url_media::ArchiveRequest<'_>,
    cancelled: &std::sync::atomic::AtomicBool,
    notify: &dyn Fn(Value),
) -> Result<PathBuf, String> {
    let chosen = match request.source {
        crate::url_media::Source::Auto => "auto",
        crate::url_media::Source::HuggingFace => "huggingface",
        crate::url_media::Source::ModelScope => "modelscope",
    };
    let expected_ext = if cfg!(windows) { "private-tools.zip" } else { "private-tools.tar.gz" };
    if request.sha256.len() != 64 || !request.sha256.bytes().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        || request.object_path != format!("objects/{}/{expected_ext}", request.sha256)
    {
        return Err("The requested video tools do not match the published archive identity".into());
    }
    let cache = request.cache_directory;
    let (receipt, _) = run_resource_task("--url-tool-archive", Some(cache), &[chosen], cancelled, &|a| {
        notify(json!({
            "phase":"downloading-tools","source":a["download"]["provider"],"previousSource":a["download"]["previousProvider"],
            "state":a["download"]["state"],"downloadedBytes":a["bytesDone"],"totalBytes":a["bytesTotal"],
            "speedBytesPerSecond":a["download"]["rateBytesPerSecond"],
        }));
    })?;
    let path = PathBuf::from(receipt["path"].as_str().ok_or("The video archive path is missing")?);
    if receipt["kind"] != "urlToolArchive" || receipt["sha256"].as_str() != Some(request.sha256)
        || receipt["bytes"].as_u64() != Some(request.bytes) || !path.is_absolute()
    {
        return Err("The video archive does not match its published identity".into());
    }
    let owned = cache.join("url-tool-archives").join(request.sha256).join(expected_ext);
    if path.canonicalize().map_err(|e| e.to_string())? != owned.canonicalize().map_err(|e| e.to_string())? {
        return Err("The archive is outside its managed video tools cache".into());
    }
    Ok(path)
}

pub(crate) fn run_resource_task(
    task: &str,
    cache_override: Option<&Path>,
    arguments: &[&str],
    cancelled: &std::sync::atomic::AtomicBool,
    notify: &dyn Fn(&Value),
) -> Result<(Value, PathBuf), String> {
    use std::{sync::{atomic::Ordering, mpsc}, time::{Duration, Instant}};
    if cancelled.load(Ordering::Acquire) { return Err("Cancelled".into()); }
    let live = matches!(task, "--live-recording-resources" | "--live-models" | "--live-cuda-runtime" | "--live-cuda-engine");
    let (runner, worker, resources, active_cache, diagnostics) = config_for(live)?;
    if task == "--live-recording-resources" && !matches!(worker_digest(&worker)?.as_str(), LIVE_PREPARE_WORKER_HASH | LIVE_FINAL_WORD_WORKER_HASH) {
        return Err("live_recording_worker_update".into());
    }
    let cache = cache_override.unwrap_or(&active_cache);
    if task == "--live-models" && crate::folder_preferences::source_root(cache, true, false)? != cache
        && !matches!(worker_digest(&worker)?.as_str(), LIVE_SOURCE_WORKER_HASH | LIVE_ALIGNMENT_WORKER_HASH | LIVE_PAUSE_WORKER_HASH | LIVE_PREPARE_WORKER_HASH | LIVE_FINAL_WORD_WORKER_HASH) {
        return Err("请更新 OpenCC Live 后使用所选下载来源。".into());
    }
    let mut command = Command::new(&runner);
    command.arg(&worker).arg(&diagnostics).arg(task).arg(cache).arg(&resources).args(arguments)
        .current_dir(runner.parent().ok_or("Task host directory unavailable")?)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    let mut child = command.spawn().map_err(|e| e.to_string())?;
    let mut input = child.stdin.take();
    let stdout = child.stdout.take().ok_or("Resource task has no progress stream")?;
    let (sender, receiver) = mpsc::sync_channel(8);
    let reader = thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        loop {
            let mut line = Vec::new();
            match (&mut reader).take(64 * 1024 + 1).read_until(b'\n', &mut line) {
                Ok(0) => break,
                Ok(n) if n <= 64 * 1024 && line.last() == Some(&b'\n') => {
                    let reply = serde_json::from_slice::<Value>(&line).map_err(|_| "Invalid resource task reply");
                    if sender.send(reply).is_err() { break; }
                }
                _ => {
                    let _ = sender.send(Err("Resource task reply exceeds its bound"));
                    break;
                }
            }
        }
    });
    let outcome = (|| -> Result<Value, String> {
        let mut cancelling = None;
        loop {
            if cancelled.load(Ordering::Acquire) && cancelling.is_none() {
                if let Some(mut stream) = input.take() { let _ = stream.write_all(b"cancel\n"); }
                cancelling = Some(Instant::now());
            }
            if cancelling.is_some_and(|start| start.elapsed() > Duration::from_secs(3)) {
                let _ = child.kill();
                return Err("Cancelled".into());
            }
            let frame = match receiver.recv_timeout(Duration::from_millis(100)) {
                Ok(frame) => frame?,
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => return Err("The resource task exited early".into()),
            };
            match frame["kind"].as_str() {
                Some("ready") => return Ok(frame["receipt"].clone()),
                Some("error") => return Err(frame["error"].as_str().unwrap_or("Resource preparation failed").to_owned()),
                Some("progress") if cancelling.is_none() => notify(&frame["activity"]),
                _ => {}
            }
        }
    })();
    if outcome.is_err() {
        if let Some(mut stream) = input.take() { let _ = stream.write_all(b"cancel\n"); }
    }
    drop(input);
    drop(receiver);
    let mut exited = None;
    let drain = Instant::now();
    while drain.elapsed() < Duration::from_secs(3) {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            exited = Some(status);
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    if exited.is_none() {
        let _ = child.kill();
        let _ = child.wait();
    }
    let _ = reader.join();
    if cancelled.load(Ordering::Acquire) { return Err("Cancelled".into()); }
    let receipt = outcome?;
    if !exited.is_some_and(|status| status.success()) {
        return Err("The resource task exited unsuccessfully".into());
    }
    let mut receipt = receipt;
    if let ("--live-models", ["inspect", request]) = (task, arguments) {
        model_source_hint::annotate(&mut receipt, &resources, request);
    }
    Ok((receipt, cache.to_owned()))
}

fn start_process(runner:&Path,worker:&Path,diagnostics:&Path,app:AppHandle)->Result<Process,String>{
    let mut child=Command::new(runner).arg(worker).arg(diagnostics).current_dir(runner.parent().ok_or("Missing task host directory")?)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(0x08000000).spawn().map_err(|e|e.to_string())?;
    let input=child.stdin.take().ok_or("Task host input unavailable")?;let output=child.stdout.take().ok_or("Task host output unavailable")?;
    thread::spawn(move||{let mut reader=BufReader::new(output);loop{let mut line=Vec::new();match (&mut reader).take((MAX_FRAME+1) as u64).read_until(b'\n',&mut line){
        Ok(0)=>break,Ok(_)=>{},Err(_)=>break};if line.len()>MAX_FRAME||line.last()!=Some(&b'\n'){break;}
        match serde_json::from_slice::<Value>(&line){Ok(frame)=>{let _=app.emit("opencc-worker",frame);},Err(_)=>break,}}
        let _=app.emit("opencc-worker",json!({"kind":"hostExited"}));});
    Ok(Process{child,input,last:None})
}
fn send(process:&mut Process,value:Value)->Result<(),String>{let mut bytes=serde_json::to_vec(&value).map_err(|e|e.to_string())?;bytes.push(b'\n');if bytes.len()>MAX_FRAME{return Err("任务请求过大".into());}process.input.write_all(&bytes).and_then(|_|process.input.flush()).map_err(|e|e.to_string())}
const MEDIA_TOOL_ARCHIVE:&str="19ccdb1d6cfd4b07a14b6a4d51fb7a24c1de4672aec1485a0d0703bb7ec5ba8b";
const MEDIA_TOOL_SHA256:&str="3256173f3f8bffd7df12227c68adf68025edb1832273a9530688a7bb1ed8edec";

// Use OpenCC's exact managed tool and keep it read-locked from start through
// subtitle alignment. Never search PATH or trust a path provided by the UI.
pub(crate) struct RecordingTool {
    pub(crate) path: PathBuf,
    _guard: fs::File,
}
impl RecordingTool {
    pub(crate) fn checked(path: PathBuf) -> Result<Self, String> {
        let guard = read_guard(&path)?;
        if !path.is_absolute() || crate::streaming_profile::verified_assets::verify(
            &[(path.clone(), MEDIA_TOOL_SHA256.to_owned())]).is_err() {
            return Err("live_recording_tool".into());
        }
        Ok(Self { path, _guard: guard })
    }
}
impl WorkerState {
    pub(crate) fn recording_tool(&self, cache:&Path, id:&str) -> Result<RecordingTool,String> {
        let tool = cache.join("media-tools").join(format!("ffmpeg-{MEDIA_TOOL_ARCHIVE}")).join("ffmpeg.exe");
        if tool.is_file() { return RecordingTool::checked(tool); }
        let receipt = self.ensure_tool_for(id.to_owned(),id.to_owned(),true)?;
        let checked = RecordingTool::checked(tool);
        self.release_media_tool(receipt["leaseId"].as_str().ok_or("live_recording_tool")?)?;
        checked
    }
    pub fn ensure_media_tool(&self,session:String,operation:String)->Result<Value,String>{
        self.ensure_tool_for(session,operation,false)
    }
    fn ensure_tool_for(&self,session:String,operation:String,live:bool)->Result<Value,String>{
        if !valid_id(&session)||!valid_id(&operation){return Err("媒体工具任务身份无效".into());}
        let (runner,worker,resources,cache,diagnostics)=config_for(live)?;
        let lease_id=format!("tool-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_|"时钟不可用")?.as_nanos());
        let output={
            let mut slot=self.tool_guard.lock().map_err(|_|"媒体工具状态不可用")?;
            if slot.is_some(){return Err("媒体工具正在交接".into());}
            let mut child=Command::new(&runner).args([worker.as_os_str(),diagnostics.as_os_str(),std::ffi::OsStr::new("--media-tool"),cache.as_os_str(),resources.as_os_str(),std::ffi::OsStr::new(&session),std::ffi::OsStr::new(&operation),std::ffi::OsStr::new(&lease_id)])
                .current_dir(runner.parent().ok_or("任务目录不可用")?).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(0x08000000).spawn().map_err(|e|e.to_string())?;
            let output=child.stdout.take().ok_or("媒体工具通信不可用")?;let input=child.stdin.take().ok_or("媒体工具通信不可用")?;
            *slot=Some(ToolProcess{child,input:Some(input),lease_id:lease_id.clone(),session:session.clone(),operation:operation.clone(),ready:false});output
        };
        let result=(||{
            let mut bytes=Vec::new();BufReader::new(output).take(8193).read_until(b'\n',&mut bytes).map_err(|_|"媒体工具准备中断")?;
            if bytes.len()>8192||bytes.last()!=Some(&b'\n'){return Err("媒体工具准备失败，请检查下载源".to_string());}
            let receipt:Value=serde_json::from_slice(&bytes).map_err(|_|"媒体工具回执无效")?;
            let archive=MEDIA_TOOL_ARCHIVE;
            let expected=cache.join("media-tools").join(format!("ffmpeg-{archive}")).join("ffmpeg.exe");
            let reported=PathBuf::from(receipt.get("path").and_then(Value::as_str).ok_or("媒体工具路径缺失")?);
            if receipt["schema"]!="OpenCC.MediaToolLease/1"||receipt["sourceSessionId"]!=session||receipt["operationId"]!=operation||receipt["leaseId"]!=lease_id||receipt["platform"]!="windows-x64"||receipt["origin"]!="managed"||receipt["archiveSha256"]!=archive||receipt["sha256"]!=MEDIA_TOOL_SHA256||fs::canonicalize(&reported).map_err(|_|"媒体工具路径无效")?!=fs::canonicalize(&expected).map_err(|_|"媒体工具缓存无效")?{return Err("媒体工具身份不匹配".into());}
            let mut slot=self.tool_guard.lock().map_err(|_|"媒体工具状态不可用")?;
            let held=slot.as_mut().filter(|v|v.lease_id==lease_id).ok_or("媒体工具交接已取消")?;
            if held.child.try_wait().map_err(|_|"媒体工具进程不可用")?.is_some(){return Err("媒体工具租约已结束".into());}held.ready=true;
            Ok(receipt)
        })();
        if result.is_err(){let _=self.release_media_tool(&lease_id);}result
    }
    pub fn release_media_tool(&self,id:&str)->Result<(),String>{
        let mut slot=self.tool_guard.lock().map_err(|_|"媒体工具状态不可用")?;
        if slot.as_ref().is_some_and(|v|v.lease_id!=id){return Err("媒体工具租约身份不匹配".into());}
        let held = slot.take();
        drop(slot);
        if let Some(held) = held { held.finish(false); }
        Ok(())
    }
    pub fn cancel_media_tool(&self,session:&str,operation:&str)->Result<(),String>{
        let mut slot=self.tool_guard.lock().map_err(|_|"媒体工具状态不可用")?;
        if slot.as_ref().is_some_and(|v|v.session!=session||v.operation!=operation){return Err("媒体工具任务身份不匹配".into());}
        let held = slot.take();
        drop(slot);
        if let Some(held) = held { held.finish(true); }
        Ok(())
    }
    pub fn verify_prepared(&self,prepared:Value,source:&str)->Result<(),String>{
        {let mut state=self.inner.lock().map_err(|_|error("任务状态不可用"))?;let p=state.as_mut().ok_or("媒体任务已退出")?;if p.child.try_wait().map_err(|e|e.to_string())?.is_some(){return Err("媒体任务已退出".into());}}
        if prepared.get("sourcePath").and_then(Value::as_str)!=Some(source){return Err("来源媒体已变化".into());}
        let original=PathBuf::from(source);let normalized=PathBuf::from(prepared.get("normalizedWavPath").and_then(Value::as_str).ok_or("准备音频不可用")?);
        let source_sha=prepared.get("sourceSha256").and_then(Value::as_str).ok_or("来源摘要不可用")?;let audio_sha=prepared.get("normalizedSha256").and_then(Value::as_str).ok_or("音频摘要不可用")?;
        let base=std::env::current_exe().map_err(|e|e.to_string())?.parent().ok_or("任务目录不可用")?.to_path_buf();
        let cfg:Value=serde_json::from_slice(&fs::read(base.join("validation-config.json")).map_err(|_|"任务配置不可用")?).map_err(|_|"任务配置无效")?;
        let work=PathBuf::from(cfg.get("diagnosticsDirectory").and_then(Value::as_str).ok_or("任务目录不可用")?).join("media-work");
        let root=fs::canonicalize(work).map_err(|_|error("媒体准备目录不可用"))?;let path=fs::canonicalize(normalized).map_err(|_|error("准备音频不可用"))?;
        if !path.starts_with(root){return Err("准备音频目录无效".into());}
        let mut guard=self.media_guard.lock().map_err(|_|error("来源核验不可用"))?;
        if let Some(existing)=guard.as_ref(){return if existing.source==source&&existing.source_sha==source_sha&&existing.audio.as_ref()==Some(&(path.to_string_lossy().to_string(),audio_sha.to_string())){Ok(())}else{Err("来源核验正在进行".into())};}
        let original_guard=read_guard(&original)?;let audio_guard=read_guard(&path)?;
        if file_sha256(&original)?!=source_sha||file_sha256(&path)?!=audio_sha{return Err("来源或准备音频已变化".into());}
        *guard=Some(MediaGuard{_files:vec![original_guard,audio_guard],source:source.to_string(),source_sha:source_sha.to_string(),audio:Some((path.to_string_lossy().to_string(),audio_sha.to_string()))});Ok(())
    }
    pub fn verify_direct(&self,identity:Value,source:&str)->Result<(),String>{
        if identity.get("normalizedWavPath").and_then(Value::as_str)!=Some(source)||identity.get("clipStartMs").and_then(Value::as_i64)!=Some(0)||identity.get("audioTrack").and_then(Value::as_u64)!=Some(0)||identity.get("clipEndMs").is_none_or(|v|!v.is_null()){return Err("来源音频身份不匹配".into());}
        let expected=identity.get("normalizedSha256").and_then(Value::as_str).ok_or("音频摘要不可用")?;
        let mut guard=self.media_guard.lock().map_err(|_|error("来源核验不可用"))?;
        if let Some(held)=guard.as_ref(){return if held.source==source&&held.source_sha==expected&&held.audio.is_none(){Ok(())}else{Err("来源核验正在进行".into())};}
        // Only an explicit later resend/retry reaches this branch; the normal
        // first application reuses the lease and hash captured at task start.
        let path=PathBuf::from(source);let held=read_guard(&path)?;
        if file_sha256(&path)?!=expected{return Err("来源音频已变化".into());}
        *guard=Some(MediaGuard{_files:vec![held],source:source.to_string(),source_sha:expected.to_string(),audio:None});Ok(())
    }
    pub fn verify_last_direct(&self,source:&str)->Result<(),String>{
        let input={let state=self.inner.lock().map_err(|_|error("任务状态不可用"))?;state.as_ref().and_then(|p|p.last.as_ref()).map(|v|v.0.clone()).ok_or("原文检查点不可用")?};
        self.verify_direct(input,source)
    }
    pub fn release_media(&self)->Result<(),String>{self.media_guard.lock().map_err(|_|error("来源核验不可用"))?.take();Ok(())}
    pub fn sources(&self,mode:String)->Result<Value,String>{
        self.sources_for(mode, false)
    }
    pub fn sources_for(&self,mode:String,live:bool)->Result<Value,String>{
        if !matches!(mode.as_str(),"read"|"auto"|"huggingface"|"modelscope"){return Err("下载源无效".into());}
        let configured=installed_configuration().and_then(|cfg|managed_resource_config(&cfg,live));
        let (runner,worker,resources,cache)=match configured {
            Ok(paths)=>paths,
            Err(_) if mode=="read"=>return Ok(json!({"unavailable":true})),
            Err(error)=>return Err(error),
        };
        if live && mode != "read" && !matches!(worker_digest(&worker)?.as_str(), LIVE_SOURCE_WORKER_HASH | LIVE_ALIGNMENT_WORKER_HASH | LIVE_PAUSE_WORKER_HASH | LIVE_PREPARE_WORKER_HASH | LIVE_FINAL_WORD_WORKER_HASH) {
            return Err("LIVE_SOURCE_UPDATE_REQUIRED".into());
        }
        let cache=crate::folder_preferences::source_root(&cache, live, mode != "read")?;
        // The positional directory is required by the shared runner ABI.
        // Its --sources command never uses it to create an offline job.
        let output=Command::new(&runner).arg(&worker).arg(&cache).arg("--sources").arg(&cache).arg(&resources).arg(mode)
            .current_dir(runner.parent().ok_or("Missing task host directory")?).creation_flags(0x08000000).output().map_err(|e|e.to_string())?;
        if !output.status.success(){return Err(format!("下载源设置失败：{}",String::from_utf8_lossy(&output.stderr)));}
        if output.stdout.len()>MAX_FRAME{return Err("下载源状态过大".into());}
        serde_json::from_slice(&output.stdout).map_err(|e|e.to_string())
    }
    pub fn inspect(&self)->Result<Value,String>{
        let (runner,worker,resources,cache,diagnostics)=config()?;
        let output=Command::new(&runner).arg(&worker).arg(&diagnostics).arg("--inspect").arg(&cache).arg(&resources)
            .current_dir(runner.parent().ok_or("Missing task host directory")?).creation_flags(0x08000000).output().map_err(|e|e.to_string())?;
        if !output.status.success(){return Err(format!("模型目录读取失败：{}",String::from_utf8_lossy(&output.stderr)));}
        if output.stdout.len()>MAX_FRAME{return Err("模型目录过大".into());}
        let mut result:Value=serde_json::from_slice(&output.stdout).map_err(|e|e.to_string())?;
        if let Ok(distribution)=fs::read(resources.join("distribution.json")) {
            annotate_photon_delivery(&mut result, &distribution);
        }
        let cuda_devices = u64::from(crate::compute_device::cuda_device_count());
        if let Some(profiles) = result["status"]["profiles"].as_array_mut() {
            for profile in profiles.iter_mut().filter(|profile| profile["backend"] == "cuda") {
                if !profile["device"].as_u64().is_some_and(|device| device < cuda_devices) {
                    profile["product_available"] = json!(false);
                }
            }
        }
        let catalog=result.get("status").filter(|v|v.get("configured").and_then(Value::as_bool)==Some(true) && v.get("profiles").and_then(Value::as_array).is_some()).ok_or("模型目录不可用")?.clone();
        *self.catalog.lock().map_err(|_|error("模型目录状态不可用"))?=Some(catalog);
        Ok(result)
    }
    pub fn start(&self,app:AppHandle,path:String,session:String,id:String,selection:Value)->Result<(),String>{
        if !valid_id(&session)||!valid_id(&id){return Err("来源或任务身份无效".into());}
        let file=PathBuf::from(path);if !file.is_absolute()||!file.is_file(){return Err("请选择可用的媒体文件".into());}
        let (runner,worker,resources,cache,diagnostics)=config()?;
        let media=selection.get("media").cloned().unwrap_or_else(||json!({"audioTrack":0,"clipStartMs":0,"clipEndMs":null}));
        let track=media.get("audioTrack").and_then(Value::as_u64).filter(|n|*n<=255).ok_or("音轨无效")?;
        let start=media.get("clipStartMs").and_then(Value::as_i64).filter(|n|*n>=0).ok_or("开始时间无效")?;
        let end=match media.get("clipEndMs"){None|Some(Value::Null)=>None,Some(v)=>Some(v.as_i64().filter(|n|*n>start).ok_or("结束时间无效")?)};
        let direct=track==0&&start==0&&end.is_none()&&validate_wav(&file).is_ok();
        let options=selection.get("options").filter(|v|v.is_object()).ok_or("识别设置无效")?.clone();
        let translation=selection.get("translation").cloned().unwrap_or(Value::Null);
        let formatting=selection.get("formatting").filter(|v|v.is_object()).ok_or("字幕设置无效")?.clone();
        {let catalog=self.catalog.lock().map_err(|_|error("模型目录状态不可用"))?;validate_selection(catalog.as_ref().ok_or("请先读取模型目录")?,&options,&translation)?;}
        let mut direct_guard=None;
        let (kind,task,input)=if direct{
            let held=read_guard(&file)?;validate_wav(&file)?;let sha=file_sha256(&file)?;
            direct_guard=Some(MediaGuard{_files:vec![held],source:file.to_string_lossy().to_string(),source_sha:sha.clone(),audio:None});
            let input=json!({"normalizedWavPath":file.to_string_lossy(),"normalizedSha256":sha,"sourceSessionId":session,"audioTrack":0,"clipStartMs":0,"clipEndMs":null});
            ("start",json!({"cacheDirectory":cache.to_string_lossy(),"resourceDirectory":resources.to_string_lossy(),"request":{"input":input,"options":options,"translation":translation,"formatting":formatting}}),input)
        }else{
            let root=diagnostics.join("media-work");fs::create_dir_all(&root).map_err(|e|e.to_string())?;
            let work=root.join(&id);if work.exists(){return Err("媒体准备任务已存在".into());}
            ("prepareStart",json!({"ffmpegPath":"","ffmpegSha256":"","sourcePath":file,"workDirectory":work,"audioTrack":track,"clipStartMs":start,"clipEndMs":end,"sourceSessionId":session,"cacheDirectory":cache,"resourceDirectory":resources,"options":options,"translation":translation,"formatting":formatting}),json!({"prepared":true,"media":media}))
        };
        let mut state=self.inner.lock().map_err(|_|error("任务状态不可用"))?;
        let restart=match state.as_mut(){Some(p)=>p.child.try_wait().map_err(|e|e.to_string())?.is_some(),None=>true};
        if restart{*state=Some(start_process(&runner,&worker,&diagnostics,app)?);}
        let process=state.as_mut().ok_or("任务进程不可用")?;
        let mut media_slot=self.media_guard.lock().map_err(|_|error("来源核验不可用"))?;
        if media_slot.is_some(){return Err("请先关闭上次结果".into());}
        send(process,json!({"kind":kind,"requestId":id,"task":task}))?;
        process.last=Some((input,options,formatting));
        if let Some(held)=direct_guard{*media_slot=Some(held);}
        Ok(())
    }
    pub fn cancel(&self,id:String)->Result<(),String>{let mut state=self.inner.lock().map_err(|_|error("任务状态不可用"))?;send(state.as_mut().ok_or("任务进程不可用")?,json!({"kind":"cancel","requestId":id}))}
    pub fn translate(&self,app:AppHandle,id:String,options:Value,cues:Value)->Result<(),String>{
        if !valid_id(&id){return Err("任务身份无效".into());}
        {let catalog=self.catalog.lock().map_err(|_|error("模型目录状态不可用"))?;validate_text_selection(catalog.as_ref().ok_or("请先读取模型目录")?,&options)?;}
        let rows=cues.as_array().filter(|v|!v.is_empty()&&v.len()<=10000).ok_or("字幕为空或过多")?;
        if rows.iter().any(|r|r.get("id").and_then(Value::as_str).is_none_or(|s|s.is_empty())||r.get("text").and_then(Value::as_str).is_none_or(|s|s.trim().is_empty())||r.get("startMs").and_then(Value::as_i64).is_none_or(|x|x<0)||r.get("endMs").and_then(Value::as_i64).is_none_or(|e|e<r["startMs"].as_i64().unwrap_or(0))){return Err("字幕内容或时间无效".into());}
        let (runner,worker,resources,cache,diagnostics)=config()?;
        let task=json!({"cacheDirectory":cache.to_string_lossy(),"resourceDirectory":resources.to_string_lossy(),"options":options,"cues":cues});
        let mut state=self.inner.lock().map_err(|_|error("任务状态不可用"))?;
        let restart=match state.as_mut(){Some(p)=>p.child.try_wait().map_err(|e|e.to_string())?.is_some(),None=>true};
        if restart{*state=Some(start_process(&runner,&worker,&diagnostics,app)?);}
        let process=state.as_mut().ok_or("任务进程不可用")?;
        send(process,json!({"kind":"translate","requestId":id,"task":task}))
    }
    pub fn retry(&self,id:String,selection:Value)->Result<(),String>{
        if !valid_id(&id){return Err("任务身份无效".into());}
        let requested=selection.get("options").ok_or("识别设置无效")?;
        let translation=selection.get("translation").filter(|t|t.is_object()).ok_or("无可重试的翻译设置")?;
        let formatting=selection.get("formatting").ok_or("字幕设置无效")?;
        {let catalog=self.catalog.lock().map_err(|_|error("模型目录状态不可用"))?;validate_selection(catalog.as_ref().ok_or("请先读取模型目录")?,requested,translation)?;}
        let mut state=self.inner.lock().map_err(|_|error("任务状态不可用"))?;let process=state.as_mut().ok_or("任务进程不可用")?;
        let (input,options,old_formatting)=process.last.clone().ok_or("原文检查点不可用")?;
        if &options!=requested||&old_formatting!=formatting{return Err("识别或字幕设置已变化，请重新开始".into());}
        let requested_media=selection.get("media").cloned().unwrap_or_else(||json!({"audioTrack":0,"clipStartMs":0,"clipEndMs":null}));
        let previous_media=if input.get("prepared").and_then(Value::as_bool)==Some(true){input.get("media").cloned().ok_or("来源设置不可用")?}else{json!({"audioTrack":input["audioTrack"],"clipStartMs":input["clipStartMs"],"clipEndMs":input["clipEndMs"]})};
        if requested_media!=previous_media{return Err("音轨或区间已变化，请重新开始".into());}
        let model=translation.get("modelId").and_then(Value::as_str).ok_or("无可重试的翻译设置")?;
        let target=translation.get("targetLanguage").and_then(Value::as_str).ok_or("无可重试的目标语言")?;
        let kind=if input.get("prepared").and_then(Value::as_bool)==Some(true){"retryPrepared"}else{"retry"};
        send(process,json!({"kind":kind,"requestId":id,"input":input,"options":options,"modelId":model,"targetLanguage":target,"backend":options["backend"],"device":options["device"]}))
    }
}
// The Worker remains authoritative for choosing and preparing the actual provider.
// A grouped inspection row describes the compatibility provider at the top level.
fn annotate_photon_delivery(result: &mut Value, distribution: &[u8]) {
    use sha2::{Digest, Sha256};

    let cpu = &result["cpuHardware"];
    if cpu["architecture"] != "x86_64" {
        return;
    }
    let baseline = cpu["avx2"] == true && cpu["fma"] == true;
    let dflash = cpu["avx_vnni"] == true && cpu["f16c"] == true;
    let hardware_can_run = |provider: &str| {
        baseline && (!matches!(provider, "photon-native-v1-qwen17" | "photon-native-v1-qwen17_lang_v1") || dflash)
    };
    if let Some(profiles) = result["status"]["profiles"].as_array_mut() {
        for row in profiles {
            let provider = row["provider"].as_str().unwrap_or("");
            if row["platform"] == "windows-x86_64" && row["backend"] == "cpu"
                && row["accepted"] == true && row["product_available"] != false
                && provider.starts_with("photon-native-v1-") && !hardware_can_run(provider)
            {
                row["product_available"] = json!(false);
                row["product_unavailable_reason"] = json!("cpu_instruction_set");
            }
        }
    }
    if !baseline {
        return;
    }
    if result["status"]["catalog_sha256"] != format!("{:x}", Sha256::digest(distribution)) {
        return;
    }
    let Ok(distribution) = serde_json::from_slice::<Value>(distribution) else { return };
    let Some(entries) = distribution["entries"].as_array() else { return };
    let Some(profiles) = result["status"]["profiles"].as_array_mut() else { return };
    for row in profiles {
        if row["accepted"] != true || row["product_available"] == false
            || row["platform"] != "windows-x86_64" || row["backend"] != "cpu"
            || row["delivery_ready"] != false || row["input_metadata_complete"] != true
            || (row["task"] != "asr" && row["task"] != "mt")
        {
            continue;
        }
        let Some(variants) = row["provider_variants"].as_array() else { continue };
        let Some(photon) = variants.iter().find(|v| v["variant"] == "photon" && v["delivery_ready"] == true) else { continue };
        let Some(provider) = photon["provider"].as_str() else { continue };
        let Some(engine) = provider.strip_prefix("photon-native-v1-") else { continue };
        if !hardware_can_run(provider) {
            continue;
        }
        let supported = if row["task"] == "asr" {
            match engine {
                "qwen17_lang_v1" | "qwen06_lang_v1" | "whisper_turbo" | "orukeet_timing_v1" | "canary"
                    | "cohere_general" | "cohere_arabic" | "gigaam" => true,
                _ => false,
            }
        } else {
            true
        };
        if !supported {
            continue;
        }
        let mut matching = entries.iter().map(|entry| &entry["profile"]).filter(|p| {
            p["accepted"] == true && p["platform"] == row["platform"] && p["backend"] == row["backend"]
                && p["device"] == row["device"] && p["task"] == row["task"] && p["model_id"] == row["model_id"]
                && p["provider_variant"] == "photon" && p["provider"] == provider
                && p["library_sha256"] == photon["library_sha256"]
        });
        let Some(profile) = matching.next() else { continue };
        if matching.next().is_some() {
            continue;
        }
        let language_keys = |key| profile[key].as_object().map(|map| map.keys().cloned().collect::<Vec<_>>()).unwrap_or_default();
        row["photon_delivery"] = json!({
            "sources": language_keys("language_values"),
            "targets": language_keys("target_language_values"),
            "auto_language": profile["auto_language"] == true,
            "prepared": photon["prepared"] == true
        });
    }
}

fn request_delivery_available(profile: &Value, options: &Value, source: &str, target: Option<&str>) -> bool {
    if profile["delivery_ready"] != false {
        return true;
    }
    let route = &profile["photon_delivery"];
    let contains = |field: &str, language: &str| route[field].as_array().is_some_and(|values| values.iter().any(|v| v == language));
    if profile["task"] == "mt" {
        return source == "zh" && target == Some("en") && contains("sources", "zh") && contains("targets", "en");
    }
    if profile["task"] != "asr" || !options["advanced"].is_null() {
        return false;
    }
    let decoder = options["decoderLanguage"].as_str().unwrap_or(source);
    if decoder == "auto" {
        route["auto_language"] == true
    } else {
        contains("sources", decoder)
    }
}

fn selection_string<'a>(v:&'a Value,k:&str)->Result<&'a str,String>{v.get(k).and_then(Value::as_str).filter(|s|!s.is_empty()).ok_or_else(||format!("缺少{k}"))}
fn mt_support(profile:&Value,key:&str,language:&str)->bool{
        let Some(codes)=profile.get(key).and_then(Value::as_array) else{return false};
        if codes.iter().any(|v|v==language){return true;}
        let aliases:Vec<Vec<String>>=serde_json::from_str(include_str!("mt-language-aliases.json")).unwrap_or_default();
        aliases.iter().any(|group|group.iter().any(|s|s==language)&&group.iter().any(|alias|codes.iter().any(|code|code==alias)))
}
fn validate_text_selection(catalog:&Value,options:&Value)->Result<(),String>{
    let model=selection_string(options,"modelId")?;let source=selection_string(options,"sourceLanguage")?;let target=selection_string(options,"targetLanguage")?;let backend=selection_string(options,"backend")?;
    let device=options.get("device").and_then(Value::as_u64).ok_or("设备无效")?;
    let profiles=catalog["profiles"].as_array().ok_or("模型目录无效")?;
    let rows:Vec<&Value>=profiles.iter().filter(|p|p["task"]=="mt"&&p["model_id"]==model&&p["backend"]==backend&&p["device"].as_u64()==Some(device)&&p["accepted"]==true&&request_delivery_available(p,options,source,Some(target))&&p["product_available"]!=false).collect();
    if rows.len()!=1||source=="auto"||source==target||!mt_support(rows[0],"sources",source)||!mt_support(rows[0],"targets",target)||rows[0]["target_language_scopes"][target]["resolved"]==false{return Err("翻译模型、设备或语言组合不可用".into());}
    Ok(())
}
fn validate_selection(catalog:&Value,options:&Value,translation:&Value)->Result<(),String>{
    let model=selection_string(options,"modelId")?;let language=selection_string(options,"sourceLanguage")?;let backend=selection_string(options,"backend")?;
    let device=options.get("device").and_then(Value::as_u64).ok_or("设备无效")?;
    let profiles=catalog.get("profiles").and_then(Value::as_array).ok_or("模型目录无效")?;
    let find=|task:&str,id:&str|->Result<&Value,String>{let rows:Vec<&Value>=profiles.iter().filter(|p|p["task"]==task&&p["model_id"]==id&&p["backend"]==backend&&p["device"].as_u64()==Some(device)&&p["accepted"]==true&&request_delivery_available(p,options,language,translation["targetLanguage"].as_str())&&p["product_available"]!=false).collect();if rows.len()!=1{Err("所选模型或设备不可用".into())}else{Ok(rows[0])}};
    let asr=find("asr",model)?;
    if language=="auto" {if asr["auto_language"]!=true||asr["source_language_required"]==true{return Err("该模型不支持自动识别语言".into());}}
    else if !asr["sources"].as_array().is_some_and(|v|v.iter().any(|x|x==language)) {
        let hint=asr["source_hint_sources"].as_array().is_some_and(|v|v.iter().any(|x|x==language));
        if !hint||options["decoderLanguage"]!="auto"||options["sourceLanguageHint"]["language"]!=language||options["sourceLanguageHint"]["provenance"]!="user"{return Err("该模型不支持所选语言".into());}
    }
    if options.get("enableDiarize").and_then(Value::as_bool)==Some(true){
        if let Some(id)=options.get("diarModel").and_then(Value::as_str){let candidates:Vec<&Value>=profiles.iter().filter(|p|p["task"]=="diar"&&p["model_id"]==id&&p["accepted"]==true&&p["product_available"]!=false&&(p["backend"]!="cpu")== (backend!="cpu")&&p.get("delivery_ready").and_then(Value::as_bool)!=Some(false)).collect();if candidates.len()!=1{return Err("说话人模型不可用".into());}}
    }
    if let Some(sources)=asr.get("subtitle_sources").and_then(Value::as_array){
        if (language=="auto"&&sources.is_empty())||(language!="auto"&&!sources.iter().any(|x|x==language)){return Err("该模型不支持所选语言的字幕时间轴".into());}
    }
    if asr["family"] == "index_echo" {
        let target = selection_string(translation, "targetLanguage")?;
        if selection_string(translation, "modelId")? != model
            || asr["native_translation_task"] != "asr"
            || !mt_support(asr, "targets", target)
            || target == language {
            return Err("翻译模型不支持该语言组合".into());
        }
    } else if !translation.is_null() {
        let mt = find("mt", selection_string(translation, "modelId")?)?;
        let target = selection_string(translation, "targetLanguage")?;
        if target == language || !mt_support(mt, "targets", target)
            || language != "auto" && !mt_support(mt, "sources", language)
            || mt["target_language_scopes"][target]["resolved"] == false {
            return Err("翻译模型不支持该语言组合".into());
        }
    }
    Ok(())
}
pub fn record_source_guard(stage:String,record:Value)->Result<(),String>{
    let base=std::env::current_exe().map_err(|e|e.to_string())?.parent().ok_or("Missing application directory")?.to_path_buf();
    let cfg:Value=serde_json::from_slice(&fs::read(base.join("validation-config.json")).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    let root=PathBuf::from(cfg.get("diagnosticsDirectory").and_then(Value::as_str).ok_or("Missing diagnostics directory")?);
    crate::source_guard_log::write(&root,&stage,record)
}
pub fn record_start(stage:String,has_random_uuid:bool,has_structured_clone:bool,has_subtle_digest:bool)->Result<(),String>{
    if !matches!(stage.as_str(),"generate-click"|"translate-click"|"preflight"|"host-snapshot"|"invoke-start"|"start-returned"|"failed-preflight"|"failed-host-snapshot"|"failed-invoke-start"){return Err("Invalid start observation".into());}
    let base=std::env::current_exe().map_err(|e|e.to_string())?.parent().ok_or("Missing application directory")?.to_path_buf();
    let cfg:Value=serde_json::from_slice(&fs::read(base.join("validation-config.json")).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    let root=PathBuf::from(cfg.get("diagnosticsDirectory").and_then(Value::as_str).ok_or("Missing diagnostics directory")?);if !root.is_absolute(){return Err("Invalid diagnostics directory".into());}
    let folder=root.join("start-events");fs::create_dir_all(&folder).map_err(|e|e.to_string())?;
    let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();
    let record=json!({"schema":"OpenCC.StartObservation/1","stage":stage,"hasRandomUUID":has_random_uuid,"hasStructuredClone":has_structured_clone,"hasSubtleDigest":has_subtle_digest});
    let mut file=fs::OpenOptions::new().write(true).create_new(true).open(folder.join(format!("{}-{now}.json",std::process::id()))).map_err(|e|e.to_string())?;
    serde_json::to_writer(&mut file,&record).map_err(|e|e.to_string())?;file.flush().map_err(|e|e.to_string())
}
pub fn record_apply(request_id:String,operation_id:String,started_utc:String,finished_utc:String,elapsed_ms:f64,status:String,displayed:Option<bool>,persisted:Option<bool>,submitted_utc:Option<String>,submit_to_reply_ms:Option<f64>,host_error:Option<String>)->Result<(),String>{
    let base=std::env::current_exe().map_err(|e|e.to_string())?.parent().ok_or("Missing application directory")?.to_path_buf();
    let cfg:Value=serde_json::from_slice(&fs::read(base.join("validation-config.json")).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    let root=PathBuf::from(cfg.get("diagnosticsDirectory").and_then(Value::as_str).ok_or("Missing diagnostics directory")?);
    write_apply(&root,request_id,operation_id,started_utc,finished_utc,elapsed_ms,status,displayed,persisted,submitted_utc,submit_to_reply_ms,host_error)
}
pub fn record_cancel(request_id:String,phase:String,requested_utc:String,ack_received:bool,cancel_accepted:Option<bool>,terminal_status:Option<String>,worker_exited:Option<bool>,apply_attempted:bool)->Result<(),String>{
    let base=std::env::current_exe().map_err(|e|e.to_string())?.parent().ok_or("Missing application directory")?.to_path_buf();
    let cfg:Value=serde_json::from_slice(&fs::read(base.join("validation-config.json")).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    let root=PathBuf::from(cfg.get("diagnosticsDirectory").and_then(Value::as_str).ok_or("Missing diagnostics directory")?);
    write_cancel(&root,request_id,phase,requested_utc,ack_received,cancel_accepted,terminal_status,worker_exited,apply_attempted)
}
pub fn record_state_probe(request_id:String,state_probe:Option<Value>)->Result<(),String>{
    let base=std::env::current_exe().map_err(|e|e.to_string())?.parent().ok_or("Missing application directory")?.to_path_buf();
    let cfg:Value=serde_json::from_slice(&fs::read(base.join("validation-config.json")).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    let root=PathBuf::from(cfg.get("diagnosticsDirectory").and_then(Value::as_str).ok_or("Missing diagnostics directory")?);
    write_state_probe(&root,request_id,state_probe)
}
fn write_state_probe(root:&Path,request_id:String,state_probe:Option<Value>)->Result<(),String>{
    if !valid_id(&request_id){return Err("Invalid state probe identity".into());}
    if let Some(v)=state_probe.as_ref(){
        let object=v.as_object().ok_or("Invalid state probe")?;if object.len()!=2{return Err("Invalid state probe".into());}
        for key in ["before","after"]{let field=object.get(key).ok_or("Missing state probe field")?;if field.is_null(){continue;}
            let row=field.as_object().ok_or("Invalid state probe row")?;if row.len()!=2{return Err("Invalid state probe row".into());}
            let source=row.get("sourceName").ok_or("Missing source name")?;if !source.is_null()&&source.as_str().is_none_or(|s|s.len()>1024){return Err("Invalid source name".into());}
            if row.get("markIn").and_then(Value::as_f64).is_none_or(|n|!n.is_finite()){return Err("Invalid mark-in".into());}
        }
    }
    if !root.is_absolute(){return Err("Invalid diagnostics directory".into());}
    let folder=root.join(&request_id);fs::create_dir_all(&folder).map_err(|e|e.to_string())?;
    let record=json!({"schema":"OpenCC.AutoSubsStateProbe/1","requestId":request_id,"stateProbe":state_probe,"boundary":"sourceName and markIn read directly from host context before apply and after confirmed display; null means unavailable"});
    let mut file=fs::OpenOptions::new().write(true).create_new(true).open(folder.join("host-state-probe.json")).map_err(|e|e.to_string())?;serde_json::to_writer(&mut file,&record).map_err(|e|e.to_string())?;file.flush().map_err(|e|e.to_string())
}
fn write_cancel(root:&Path,request_id:String,phase:String,requested_utc:String,ack_received:bool,cancel_accepted:Option<bool>,terminal_status:Option<String>,worker_exited:Option<bool>,apply_attempted:bool)->Result<(),String>{
    if !valid_id(&request_id)||!matches!(phase.as_str(),"requested"|"outcome")||requested_utc.is_empty()||requested_utc.len()>40||(!ack_received&&cancel_accepted.is_some())||terminal_status.as_deref().is_some_and(|s|!matches!(s,"succeeded"|"failed"|"cancelled"|"noSpeech"))||apply_attempted{return Err("Invalid cancel observation".into());}
    if !root.is_absolute(){return Err("Invalid diagnostics directory".into());}
    let folder=root.join(&request_id);fs::create_dir_all(&folder).map_err(|e|e.to_string())?;
    let record=json!({"schema":"OpenCC.CancelObservation/1","requestId":request_id,"phase":phase,"requestedUtc":requested_utc,"ackReceived":ack_received,"cancelAccepted":cancel_accepted,"terminalStatus":terminal_status,"workerExited":worker_exited,"applyAttempted":apply_attempted,"boundary":"workerExited true only after worker client reports an exit code; missing evidence stays null"});
    let mut file=fs::OpenOptions::new().write(true).create_new(true).open(folder.join(format!("cancel-{phase}.json"))).map_err(|e|e.to_string())?;
    serde_json::to_writer(&mut file,&record).map_err(|e|e.to_string())?;file.flush().map_err(|e|e.to_string())
}
fn write_apply(root:&Path,request_id:String,operation_id:String,started_utc:String,finished_utc:String,elapsed_ms:f64,status:String,displayed:Option<bool>,persisted:Option<bool>,submitted_utc:Option<String>,submit_to_reply_ms:Option<f64>,host_error:Option<String>)->Result<(),String>{
    if !valid_id(&request_id)||!valid_id(&operation_id)||!elapsed_ms.is_finite()||elapsed_ms<0.0||!matches!(status.as_str(),"ok"|"conflict"|"unknown")||started_utc.len()>40||finished_utc.len()>40{return Err("Invalid apply observation".into());}
    if host_error.as_ref().is_some_and(|value|value.len()>512){return Err("Invalid host reply reason".into());}
    if submitted_utc.as_ref().is_some_and(|s|s.len()>40)||submit_to_reply_ms.is_some_and(|v|!v.is_finite()||v<0.0)||submitted_utc.is_some()!=submit_to_reply_ms.is_some(){return Err("Invalid submission observation".into());}
    if !root.is_absolute(){return Err("Invalid diagnostics directory".into());}let folder=root.join(&request_id);fs::create_dir_all(&folder).map_err(|e|e.to_string())?;
    let record=json!({"schema":"OpenCC.AutoSubsApplyObservation/1","requestId":request_id,"operationId":operation_id,"startedUtc":started_utc,"finishedUtc":finished_utc,"elapsedMs":elapsed_ms,"submittedUtc":submitted_utc,"submitToReplyMs":submit_to_reply_ms,"status":status,"displayed":displayed,"persisted":persisted,"hostError":host_error,"boundary":"Submission button handler through apply reply; status is host response, displayed and persisted are separate evidence"});
    let mut file=fs::OpenOptions::new().write(true).create_new(true).open(folder.join("apply.json")).map_err(|e|e.to_string())?;
    serde_json::to_writer(&mut file,&record).map_err(|e|e.to_string())?;file.flush().map_err(|e|e.to_string())
}
#[cfg(test)]
mod observation_tests{
    use super::*;
    #[test]
    fn media_guard_allows_reads_and_blocks_write_or_replace_until_release(){
        let root=std::env::temp_dir().join(format!("opencc-media-guard-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&root).unwrap();let path=root.join("source.wav");let moved=root.join("moved.wav");fs::write(&path,b"source").unwrap();
        let held=read_guard(&path).unwrap();assert_eq!(fs::read(&path).unwrap(),b"source");
        assert!(fs::OpenOptions::new().write(true).open(&path).is_err());assert!(fs::rename(&path,&moved).is_err());
        let probe=||Command::new("powershell.exe").args(["-NoProfile","-NonInteractive","-Command","try { $f=[IO.File]::Open($env:OPENCC_GUARD_TEST_PATH,[IO.FileMode]::Open,[IO.FileAccess]::Write,[IO.FileShare]::ReadWrite); $f.Dispose(); exit 2 } catch { exit 0 }"]).env("OPENCC_GUARD_TEST_PATH",&path).creation_flags(0x08000000).status().unwrap();
        assert!(probe().success());drop(held);assert_eq!(probe().code(),Some(2));assert!(fs::OpenOptions::new().write(true).open(&path).is_ok());fs::rename(&path,&moved).unwrap();fs::remove_file(moved).unwrap();fs::remove_dir(root).unwrap();
    }
    #[test]
    fn captured_inspection_is_valid_utf8_json_without_losing_profiles(){
        let Some(path)=std::env::var_os("OPENCC_INSPECT_UTF8_FIXTURE") else{return};
        let result:Value=serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(result["kind"],"inspection");assert_eq!(result["status"]["configured"],true);
        assert_eq!(result["status"]["profiles"].as_array().unwrap().len(),49);
    }
    #[test]
    fn selection_uses_accepted_model_language_device_and_translation(){
        let catalog=json!({"profiles":[
            {"task":"asr","model_id":"a","backend":"cpu","device":0,"accepted":true,"delivery_ready":true,"sources":["zh"],"subtitle_sources":["zh"],"auto_language":true},
            {"task":"mt","model_id":"m","backend":"cpu","device":0,"accepted":true,"sources":["zh"],"targets":["en"]}]});
        let opts=json!({"modelId":"a","sourceLanguage":"zh","backend":"cpu","device":0,"enableDiarize":false});
        let translation=json!({"modelId":"m","targetLanguage":"en"});
        assert!(validate_selection(&catalog,&opts,&Value::Null).is_ok());
        assert!(validate_selection(&catalog,&opts,&translation).is_ok());
        for (key,value) in [("modelId",json!("other")),("sourceLanguage",json!("fr")),("device",json!(1)),("backend",json!("cuda"))]{let mut bad=opts.clone();bad[key]=value;assert!(validate_selection(&catalog,&bad,&translation).is_err());}
        let mut bad_diar=opts.clone();bad_diar["enableDiarize"]=json!(true);bad_diar["diarModel"]=json!("other");assert!(validate_selection(&catalog,&bad_diar,&translation).is_err());
        assert!(validate_selection(&catalog,&opts,&json!({"modelId":"m","targetLanguage":"de"})).is_err());
        let mut duplicate=catalog.clone();duplicate["profiles"].as_array_mut().unwrap().push(catalog["profiles"][0].clone());assert!(validate_selection(&duplicate,&opts,&translation).is_err());
    }
    #[test]
    fn apply_record_has_boundary_and_never_overwrites(){
        let root=std::env::temp_dir().join(format!("opencc-apply-fixture-{}-{:?}",std::process::id(),std::thread::current().id()).replace(['(',')'],""));
        let write=|status:&str|write_apply(&root,"req-1".into(),"op-1".into(),"2026-01-01T00:00:00Z".into(),"2026-01-01T00:00:01Z".into(),500.0,status.into(),Some(true),Some(false),Some("2026-01-01T00:00:00Z".into()),Some(1200.0),Some("saved document differs".into()));
        assert!(write("unknown").is_ok());assert!(write("ok").is_err());
        let record:Value=serde_json::from_slice(&fs::read(root.join("req-1").join("apply.json")).unwrap()).unwrap();
        assert_eq!(record["status"],"unknown");assert_eq!(record["displayed"],true);assert_eq!(record["persisted"],false);assert_eq!(record["elapsedMs"],500.0);assert_eq!(record["submitToReplyMs"],1200.0);
        assert!(write_apply(&root,"../bad".into(),"op".into(),"".into(),"".into(),1.0,"ok".into(),None,None,None,None,None).is_err());
        fs::remove_file(root.join("req-1").join("apply.json")).unwrap();fs::remove_dir(root.join("req-1")).unwrap();fs::remove_dir(root).unwrap();
    }
    #[test]
    fn cancel_evidence_keeps_unknowns_and_does_not_invent_exit(){
        let root=std::env::temp_dir().join(format!("opencc-cancel-fixture-{}-{:?}",std::process::id(),std::thread::current().id()).replace(['(',')'],""));
        assert!(write_cancel(&root,"req".into(),"outcome".into(),"2026-01-01T00:00:00Z".into(),false,None,None,None,false).is_ok());
        let v:Value=serde_json::from_slice(&fs::read(root.join("req/cancel-outcome.json")).unwrap()).unwrap();
        assert!(v["workerExited"].is_null());assert!(v["cancelAccepted"].is_null());assert_eq!(v["applyAttempted"],false);
        assert!(write_cancel(&root,"req2".into(),"outcome".into(),"x".into(),false,Some(true),None,None,false).is_err());
        fs::remove_file(root.join("req/cancel-outcome.json")).unwrap();fs::remove_dir(root.join("req")).unwrap();fs::remove_dir(root).unwrap();
    }
    #[test]
    fn host_probe_requires_measured_fields_and_preserves_unknowns(){
        let root=std::env::temp_dir().join(format!("opencc-state-fixture-{}-{:?}",std::process::id(),std::thread::current().id()).replace(['(',')'],""));
        let p=json!({"before":{"sourceName":null,"markIn":0},"after":null});assert!(write_state_probe(&root,"req".into(),Some(p)).is_ok());
        let v:Value=serde_json::from_slice(&fs::read(root.join("req/host-state-probe.json")).unwrap()).unwrap();assert_eq!(v["stateProbe"]["before"]["markIn"],0);assert!(v["stateProbe"]["after"].is_null());
        assert!(write_state_probe(&root,"req2".into(),Some(json!({"before":{"sourceName":null},"after":null}))).is_err());
        fs::remove_file(root.join("req/host-state-probe.json")).unwrap();fs::remove_dir(root.join("req")).unwrap();fs::remove_dir(root).unwrap();
    }
}
impl Drop for WorkerState{fn drop(&mut self){if let Ok(state)=self.inner.get_mut(){if let Some(mut process)=state.take(){let _=send(&mut process,json!({"kind":"shutdown"}));}}}}

// The same verified TaskHost runs an existing local forced aligner. No audio
// device, user transcript on argv, ASR pass, network access or model fallback.
pub(crate) fn align_recording(request: &Value) -> Result<Value, ()> {
    align_recording_for(request, None)
}

pub(crate) fn align_recording_for(request: &Value, owner: Option<&std::sync::Weak<()>>) -> Result<Value, ()> {
    let (runner,worker,resources,cache,diagnostics) = config_for(true).map_err(|_| ())?;
    run_scoped_task(&runner, &worker, &resources, &cache, &diagnostics, request, owner)
}

#[cfg(test)]
pub(crate) fn run_recording_task(
    runner: &Path, worker: &Path, resources: &Path, cache: &Path, diagnostics: &Path, request: &Value,
) -> Result<Value, ()> {
    run_scoped_task(runner, worker, resources, cache, diagnostics, request, None)
}

fn run_scoped_task(
    runner: &Path, worker: &Path, resources: &Path, cache: &Path, diagnostics: &Path, request: &Value,
    owner: Option<&std::sync::Weak<()>>,
) -> Result<Value, ()> {
    if !matches!(file_sha256(worker).map_err(|_| ())?.as_str(), LIVE_ALIGNMENT_WORKER_HASH | LIVE_PAUSE_WORKER_HASH | LIVE_PREPARE_WORKER_HASH | LIVE_FINAL_WORD_WORKER_HASH) { return Err(()); }
    let mut command = Command::new(runner);
    command.arg(worker).arg(diagnostics).arg("--live-align-recording")
        .arg(cache).arg(resources).current_dir(runner.parent().ok_or(())?)
        .creation_flags(0x08000000);
    crate::recording_subtitles::recording_timing::run_task(&mut command, request, owner)
}
