use serde::Deserialize;
use serde_json::Value;
use std::{fs, path::{Path, PathBuf}, process::Command, sync::{OnceLock, atomic::AtomicBool}};
use windows_sys::Win32::{
    Foundation::{FreeLibrary, HMODULE},
    System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32},
};

const COMPONENT: &str = "nvidia-cuda-12.8.1";
const ENGINE_COMPONENT: &str = "opencc-cuda-engine";

#[derive(Deserialize)]
struct EngineArchives {
    #[serde(rename = "captureWorkerSha256")]
    capture_worker: String,
    packages: Vec<EngineArchive>,
}

#[derive(Deserialize)]
struct EngineArchive {
    arch: String,
    bytes: u64,
    sha256: String,
    members: Vec<EngineMember>,
}

#[derive(Deserialize)]
struct EngineMember {
    path: String,
    bytes: u64,
    sha256: String,
}

// Check the installed archives without launching two managed processes on
// each Start. Preparation and repair still belong to TaskHost. Only a complete,
// exact pin set is reusable, never an unverified directory or library.
pub(crate) struct CachedRuntime {
    pub directory: PathBuf,
    pub dependencies: PathBuf,
    pub guards: Vec<fs::File>,
}

#[derive(Deserialize)]
struct RuntimePackages {
    schema: String,
    toolkit: String,
    packages: Vec<RuntimePackage>,
}
#[derive(Deserialize)]
struct RuntimePackage { members: Vec<RuntimeMember> }
#[derive(Deserialize)]
struct RuntimeMember {
    #[serde(rename="fileName")]
    name: String,
    bytes: u64,
    sha256: String,
}

fn regular_dir(p: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    p.symlink_metadata().is_ok_and(|m| m.is_dir() && m.file_attributes() & 0x400 == 0)
}

fn check_members(root: &Path, files: &[(PathBuf, u64, String)]) -> Option<()> {
    use std::collections::{BTreeMap, BTreeSet};
    let mut children = BTreeMap::<&Path,BTreeSet<&Path>>::new();
    for (file, bytes, _) in files {
        if file.strip_prefix(root).ok()?.components().any(|c| !matches!(c, std::path::Component::Normal(_))) {
            return None;
        }
        let meta=file.symlink_metadata().ok()?;
        if !meta.is_file() || meta.len()!=*bytes {return None}
        let mut child=file.as_path();
        while child != root {
            let parent=child.parent()?;
            children.entry(parent).or_default().insert(child);
            child=parent;
        }
    }
    if children.is_empty() {return None}
    for (parent,mut expected) in children {
        if !regular_dir(parent) { return None; }
        for item in fs::read_dir(parent).ok()? {
            if !expected.remove(item.ok()?.path().as_path()) {return None}
        }
        if !expected.is_empty(){return None}
    }
    Some(())
}

pub(crate) fn cached_runtime(root: &Path, family: &str, worker: &str, cancelled: &AtomicBool)
    -> Option<CachedRuntime> {
    let (archive, member_dir)=engine_archive(family,worker)?;
    let cache=crate::worker::live_resource_paths().ok()?.1;
    let hub=cache.join("streaming-runtime");
    let engine=engine_cache(&cache,archive);
    let installed=engine.join(capture_folder());
    let cuda=hub.join(COMPONENT);
    let dependencies=cuda.join("bin");
    if [&cache,&hub,&hub.join(ENGINE_COMPONENT),&engine,&installed,&cuda,&dependencies].iter().any(|d| !regular_dir(d)) {
        return None;
    }
    let pins:Value=serde_json::from_str(include_str!(
        "../../../../../integrations/streaming/windows-cuda-engine-archives.json")).ok()?;
    let capture=&pins["installedWorker"];
    let worker_bytes=capture["bytes"].as_u64()?;
    let worker_hash=capture["sha256"].as_str()?;
    let mut files=Vec::new();
    for member in &archive.members {
        let path=installed.join(&member.path);
        let (size,digest)=if path.file_name()? == worker {
            (worker_bytes,worker_hash.to_owned())
        }else{(member.bytes,member.sha256.clone())};
        files.push((path,size,digest));
    }
    check_members(&installed,&files)?;
    let boundary=files.len();
    let runtime:RuntimePackages=serde_json::from_str(include_str!(
        "../../../../../integrations/streaming/windows-cuda12-redist.json")).ok()?;
    if runtime.schema!="OpenCC.WindowsCuda12Redistributable/1" || runtime.toolkit!="12.8.1" {return None}
    for member in runtime.packages.into_iter().flat_map(|pkg|pkg.members) {
        files.push((dependencies.join(member.name),member.bytes,member.sha256));
    }
    check_members(&dependencies,&files[boundary..])?;
    files.push((root.join("cpu").join(worker),worker_bytes,worker_hash.to_owned()));
    let checks=files.into_iter().map(|(path,_,sha)|(path,sha)).collect::<Vec<_>>();
    let guards=crate::streaming_profile::pin_model_files(&checks,cancelled).ok()?;
    Some(CachedRuntime{directory:installed.join(member_dir),dependencies,guards})
}

#[cfg(test)]
#[test]
fn runtime_inventory_requires_exact_file_set(){
    let root=std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    let sub=root.join("cuda").join("test");
    fs::create_dir_all(&sub).unwrap();
    let path=sub.join("test.dll");
    let pins=vec![(path.clone(),4,String::new())];
    assert!(check_members(&root,&pins).is_none());
    fs::write(&path,b"data").unwrap();
    assert!(check_members(&root,&pins).is_some());
    fs::write(sub.join("extra.dll"),b"extra").unwrap();
    assert!(check_members(&root,&pins).is_none());
    fs::remove_file(sub.join("extra.dll")).unwrap();
    fs::write(&path,b"changed").unwrap();
    assert!(check_members(&root,&pins).is_none());
    fs::remove_dir_all(root).unwrap();
}

struct Driver(HMODULE);

impl Drop for Driver {
    fn drop(&mut self) {
        unsafe { FreeLibrary(self.0) };
    }
}

fn capability_folder() -> Option<&'static str> {
    // Address CUDA device 0, the same device selected inside the frozen Worker.
    // Use the system driver and do not load any optional toolkit libraries here.
    let dll = windows_sys::w!("nvcuda.dll");
    let library = unsafe { LoadLibraryExW(dll, std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
    if library.is_null() {
        return None;
    }
    let driver = Driver(library);
    unsafe {
        type Init = unsafe extern "system" fn(u32) -> i32;
        type GetDevice = unsafe extern "system" fn(*mut i32, i32) -> i32;
        type GetAttribute = unsafe extern "system" fn(*mut i32, i32, i32) -> i32;
        let init: Init = std::mem::transmute(GetProcAddress(driver.0, c"cuInit".as_ptr().cast())?);
        let device_get: GetDevice = std::mem::transmute(GetProcAddress(driver.0, c"cuDeviceGet".as_ptr().cast())?);
        let attribute: GetAttribute = std::mem::transmute(GetProcAddress(driver.0, c"cuDeviceGetAttribute".as_ptr().cast())?);
        let (mut device, mut major, mut minor) = (0, 0, 0);
        // CU_DEVICE_ATTRIBUTE_COMPUTE_CAPABILITY_MAJOR / MINOR.
        if init(0) != 0 || device_get(&mut device, 0) != 0 ||
            attribute(&mut major, 75, device) != 0 || attribute(&mut minor, 76, device) != 0 {
            return None;
        }
        match (major, minor) {
            (8, 9) => Some("sm89"),
            (12, 0) => Some("sm120"),
            _ => None,
        }
    }
}

fn device_folder() -> Option<&'static str> {
    static DEVICE: OnceLock<Option<&'static str>> = OnceLock::new();
    *DEVICE.get_or_init(capability_folder)
}

pub(crate) fn resolve_directory(cuda: PathBuf, worker: &str) -> Option<PathBuf> {
    if cuda.join(worker).is_file() {
        // Previously staged candidates carry their original co-located runtime.
        return Some(cuda);
    }
    if !(cuda.join("sm89").is_dir() || cuda.join("sm120").is_dir()) {
        return None;
    }
    let directory = cuda.join(device_folder()?);
    directory.join(worker).is_file().then_some(directory)
}

fn engine_archive(family: &str, worker: &str) -> Option<(&'static EngineArchive, PathBuf)> {
    static ARCHIVES: OnceLock<EngineArchives> = OnceLock::new();
    let archives = ARCHIVES.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../../integrations/streaming/windows-cuda-engine-archives.json"
        )).expect("invalid built-in CUDA engine archive inventory")
    });
    archive_for(archives, device_folder()?, family, worker)
}

fn archive_for<'a>(archives: &'a EngineArchives, arch: &str, family: &str, worker: &str)
    -> Option<(&'a EngineArchive, PathBuf)>
{
    // Both INT8 sizes and Rumble use the same pinned SDK and per-card
    // decoder. Only the code directory is shared, never the session or weights.
    let (folder, session) = match family {
        "qwen3-asr-0.6b" | "qwen3-asr-1.7b" => ("qwen-rumble", Some("opencc_frozen_qwen_session.dll")),
        "rumble-2-flash" => ("qwen-rumble", Some("opencc_rumble_session.dll")),
        "" | "orukeet" => (family, None),
        _ => return None,
    };
    let directory = Path::new(folder).join("cuda").join(arch);
    let package = archives.packages.iter().find(|pkg| pkg.arch == arch)?;
    let member = |name: &str| {
        let path = directory.join(name).to_str()?.replace('\\', "/");
        package.members.iter().find(|entry| entry.path == path)
    };
    if member(worker)?.sha256 != archives.capture_worker { return None; }
    member("libopencc_engine.dll")?;
    if let Some(name) = session {
        member("opencc_quickasr_decoder.dll")?;
        member(name)?;
    }
    Some((package, directory))
}

fn capture_folder() -> String {
    static FOLDER: OnceLock<String> = OnceLock::new();
    FOLDER.get_or_init(|| {
        let manifest: Value = serde_json::from_str(include_str!(
            "../../../../../integrations/streaming/windows-cuda-engine-archives.json"
        )).expect("invalid CUDA package inventory");
        let digest = manifest["installedWorker"]["sha256"].as_str().expect("missing capture Worker pin");
        format!("e-{}", &digest[..16])
    }).clone()
}

fn engine_cache(cache: &Path, archive: &EngineArchive) -> PathBuf {
    cache.join("streaming-runtime").join(ENGINE_COMPONENT).join(&archive.sha256)
}

pub(crate) fn deferred_available(family: &str, worker: &str) -> bool {
    let Some((archive, member_dir)) = engine_archive(family, worker) else { return false; };
    let Ok((resources, cache)) = crate::worker::live_resource_paths() else { return false; };
    let owned = engine_cache(&cache, archive);
    if owned.join(capture_folder()).join(member_dir).join(worker).is_file()
        || fs::metadata(owned.join("archive.zip")).is_ok_and(|file| file.is_file() && file.len() == archive.bytes)
    {
        return true;
    }
    let manifest = resources.join("distribution-sources.json");
    if !fs::metadata(&manifest).is_ok_and(|file| file.len() <= 2 * 1024 * 1024) {
        return false;
    }
    let path = format!("objects/{}/payload", archive.sha256);
    fs::read(manifest).ok().and_then(|raw| serde_json::from_slice::<Value>(&raw).ok()).is_some_and(|sources| {
        sources["schema"] == "OpenCC.distribution.sources/2"
            && sources["objects"].as_array().is_some_and(|objects| objects.iter().any(|row| {
                row["source_id"] == "release" && row["path"] == path && row["sha256"] == archive.sha256
                    && row["bytes"].as_u64() == Some(archive.bytes)
                    && row["origins"].as_array().is_some_and(|origins| !origins.is_empty())
            }))
    })
}

pub(crate) fn prepare_engine(root: &Path, family: &str, worker: &str, cancelled: &AtomicBool, notify: &dyn Fn(&Value)) -> Result<PathBuf, String> {
    let (archive, member_dir) = engine_archive(family, worker).ok_or("The Live CUDA engine is unavailable")?;
    let installed = root.join("cpu").join(worker);
    let installed = installed.to_str().ok_or("Invalid capture Worker location")?;
    let (reply, cache) = crate::worker::run_resource_task(
        "--live-cuda-engine", None, &[&archive.arch, installed], cancelled, notify,
    )?;
    if reply["kind"] != "liveCudaEngine" || reply["arch"] != archive.arch || reply["sha256"] != archive.sha256 {
        return Err("CUDA engine preparation returned an unexpected identity".into());
    }
    let owned = engine_cache(&cache, archive).join(capture_folder());
    let reported = reply["directory"].as_str().ok_or("CUDA engine preparation returned no path")?;
    if owned.canonicalize().map_err(|error| error.to_string())?
        != fs::canonicalize(reported).map_err(|error| error.to_string())?
    {
        return Err("CUDA engine is outside the managed cache".into());
    }
    let directory = owned.join(member_dir);
    if !directory.join(worker).is_file() {
        return Err("The prepared CUDA engine is incomplete".into());
    }
    Ok(directory)
}

pub(crate) fn is_split(runtime: &Path) -> bool {
    runtime.parent().and_then(Path::file_name).is_some_and(|name| name == "cuda")
        && runtime.file_name().is_some_and(|name| name == "sm89" || name == "sm120")
}

pub(crate) fn prepare_orukeet(engine: &Path, cancelled: &AtomicBool, notify: &dyn Fn(&Value)) -> Result<PathBuf, String> {
    let arch = device_folder().ok_or("No Orukeet SDK for this CUDA device")?;
    if !is_split(engine) || engine.file_name() != Some(std::ffi::OsStr::new(arch)) {
        return Err("Orukeet CUDA device mismatch".into());
    }
    let directory = engine.to_str().ok_or("Invalid Orukeet runtime location")?;
    prepare_component(&format!("orukeet-cuda13-{arch}"), &[arch, directory], cancelled, notify)
}

pub(crate) fn prepare(cancelled: &AtomicBool, notify: &dyn Fn(&Value)) -> Result<PathBuf, String> {
    prepare_component(COMPONENT, &[], cancelled, notify)
}

fn prepare_component(component: &str, args: &[&str], cancelled: &AtomicBool, notify: &dyn Fn(&Value)) -> Result<PathBuf, String> {
    let (reply, cache) = crate::worker::run_resource_task("--live-cuda-runtime", None, args, cancelled, notify)?;
    if reply["kind"] != "liveCudaRuntime" || reply["component"] != component {
        return Err("CUDA runtime preparation returned an unexpected identity".into());
    }
    let owned = cache.join("streaming-runtime").join(component).join("bin");
    let reported = reply["directory"].as_str().ok_or("CUDA runtime preparation returned no path")?;
    let expected = fs::canonicalize(&owned).map_err(|error| error.to_string())?;
    if expected != fs::canonicalize(reported).map_err(|error| error.to_string())? {
        return Err("CUDA runtime is outside the managed cache".into());
    }
    Ok(owned)
}

pub(crate) fn set_search_path(command: &mut Command, dependencies: &Path) -> Result<(), String> {
    let system = std::env::var_os("SystemRoot").map(PathBuf::from).ok_or("Windows system directory is unavailable")?;
    let path = std::env::join_paths([dependencies.to_path_buf(), system.join("System32"), system])
        .map_err(|error| error.to_string())?;
    command.env("PATH", path);
    Ok(())
}

#[test]
fn capture_packages_use_current_worker() {
    let mut inventory: EngineArchives = serde_json::from_str(include_str!(
        "../../../../../integrations/streaming/windows-cuda-engine-archives.json"
    )).unwrap();
    assert_eq!(inventory.capture_worker.len(), 64);
    let worker = "OpenCC.Streaming.Worker.exe";
    for arch in ["sm89", "sm120"] {
        let native = archive_for(&inventory, arch, "", worker).unwrap().1;
        assert_eq!(native, Path::new("cuda").join(arch));
        let shared = Path::new("qwen-rumble/cuda").join(arch);
        for family in ["qwen3-asr-0.6b", "qwen3-asr-1.7b", "rumble-2-flash"] {
            assert_eq!(archive_for(&inventory, arch, family, worker).unwrap().1, shared);
        }
        assert!(archive_for(&inventory, arch, "qwen-rumble", worker).is_none());
        let package = inventory.packages.iter_mut().find(|pkg| pkg.arch == arch).unwrap();
        package.members.retain(|m| !m.path.ends_with("/opencc_frozen_qwen_session.dll"));
        for family in ["qwen3-asr-0.6b", "qwen3-asr-1.7b"] {
            assert!(archive_for(&inventory, arch, family, worker).is_none());
        }
        assert!(archive_for(&inventory, arch, "rumble-2-flash", worker).is_some());
    }
}
