use crate::JobResult;
use libloading::{Library, Symbol};
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    ffi::{c_char, c_void, CString},
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    slice,
};

#[derive(Deserialize)]
struct Asset {
    path: PathBuf,
    sha256: String,
}

#[derive(Deserialize)]
struct Engine {
    #[serde(flatten)]
    file: Asset,
    backend: String,
    abi_version: u32,
}

#[derive(Deserialize)]
struct Model {
    version: String,
    config: Asset,
    weights: Asset,
    constants: Option<Asset>,
}

#[derive(Deserialize)]
struct Manifest {
    schema_version: u32,
    platform: String,
    engine: Engine,
    runtime: Vec<Asset>,
    models: HashMap<String, Model>,
    #[serde(default)]
    model_engines: HashMap<String, Engine>,
}

pub struct Resolved {
    library: PathBuf,
    config: Value,
    pub model_version: String,
    pub backend: String,
}

pub(crate) fn verify_hash(path: &Path, expected: &str) -> JobResult<()> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    io::copy(&mut file, &mut hasher)?;
    if format!("{:x}", hasher.finalize()) != expected {
        return Err("Separation resource checksum mismatch".into());
    }
    Ok(())
}

pub(crate) fn verified_path(root: &Path, relative: &Path, digest: &str) -> JobResult<PathBuf> {
    if relative
        .components()
        .any(|part| !matches!(part, std::path::Component::Normal(_)))
    {
        return Err("Invalid separation resource path".into());
    }
    let path = root.join(relative).canonicalize()?;
    if !path.starts_with(root) || !path.is_file() {
        return Err("Separation resource is outside its installed bundle".into());
    }
    verify_hash(&path, digest)?;
    Ok(path)
}

pub fn verify(root: &Path, name: &str, digest: &str, models: &[&str]) -> JobResult<Vec<Resolved>> {
    let root = root.canonicalize()?;
    let manifest_path = verified_path(&root, Path::new(name), digest)?;
    let manifest: Manifest = serde_json::from_slice(&fs::read(manifest_path)?)?;
    let host_matches = match manifest.platform.as_str() {
        "windows-x64" => cfg!(all(windows, target_arch = "x86_64")),
        "macos-aarch64" => cfg!(all(target_os = "macos", target_arch = "aarch64")),
        _ => false,
    };
    if manifest.schema_version != 2 || !host_matches {
        return Err("Separation bundle is incompatible with this platform".into());
    }
    for asset in &manifest.runtime {
        verified_path(&root, &asset.path, &asset.sha256)?;
    }
    models.iter().map(|model| resolve(&root, &manifest, model)).collect()
}

fn resolve(root: &Path, manifest: &Manifest, model: &str) -> JobResult<Resolved> {
    let recipe = manifest
        .models
        .get(model)
        .ok_or("Separation model is unavailable")?;
    let engine = manifest
        .model_engines
        .get(model)
        .unwrap_or(&manifest.engine);
    if engine.abi_version != 1 {
        return Err("Separation engine ABI is incompatible".into());
    }
    let mut config: Value = serde_json::from_slice(&fs::read(verified_path(
        &root,
        &recipe.config.path,
        &recipe.config.sha256,
    )?)?)?;
    if !config["model"].as_str().is_some_and(|id| id.eq_ignore_ascii_case(model))
        || config
            .get("backend")
            .is_some_and(|value| value != &engine.backend)
        || config.get("backend").is_none() && engine.backend != "metal"
    {
        return Err("Separation recipe identity mismatch".into());
    }
    config["weights"] = json_path(&verified_path(
        &root,
        &recipe.weights.path,
        &recipe.weights.sha256,
    )?)?;
    if let Some(asset) = &recipe.constants {
        config["constants"] = json_path(&verified_path(&root, &asset.path, &asset.sha256)?)?;
    }
    Ok(Resolved {
        library: verified_path(&root, &engine.file.path, &engine.file.sha256)?,
        config,
        model_version: recipe.version.clone(),
        backend: engine.backend.clone(),
    })
}

fn native_path(path: &Path) -> JobResult<String> {
    let path = path.to_str().ok_or("Separation needs UTF-8 file paths")?;
    #[cfg(windows)]
    {
        // The engine consumes regular Win32 paths, including those from canonicalize().
        if let Some(unc) = path.strip_prefix(r"\\?\UNC\") {
            return Ok(format!(r"\\{unc}"));
        }
        if let Some(drive_path) = path.strip_prefix(r"\\?\") {
            return Ok(drive_path.to_owned());
        }
    }
    Ok(path.to_owned())
}

fn json_path(path: &Path) -> JobResult<Value> {
    Ok(Value::from(native_path(path)?))
}

pub(crate) fn c_path(path: &Path) -> JobResult<CString> {
    Ok(CString::new(native_path(path)?)?)
}

#[cfg(windows)]
pub(crate) struct SearchDirectory(std::ptr::NonNull<c_void>);

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn AddDllDirectory(directory: *const u16) -> *mut c_void;
    fn RemoveDllDirectory(cookie: *mut c_void) -> i32;
    fn SetDefaultDllDirectories(flags: u32) -> i32;
}

#[cfg(windows)]
impl SearchDirectory {
    pub(crate) fn add(directory: &Path) -> JobResult<Self> {
        use std::os::windows::ffi::OsStrExt;
        let wide: Vec<_> = directory.as_os_str().encode_wide().chain(Some(0)).collect();
        if unsafe { SetDefaultDllDirectories(0x1000) } == 0 {
            return Err(io::Error::last_os_error().into());
        }
        let cookie = unsafe { AddDllDirectory(wide.as_ptr()) };
        Ok(Self(std::ptr::NonNull::new(cookie).ok_or_else(io::Error::last_os_error)?))
    }
}

#[cfg(windows)]
impl Drop for SearchDirectory {
    fn drop(&mut self) {
        unsafe { RemoveDllDirectory(self.0.as_ptr()); }
    }
}

pub(crate) fn open_library(path: &Path) -> JobResult<Library> {
    #[cfg(windows)]
    {
        use libloading::os::windows::{
            Library as WindowsLibrary, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR,
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        };
        Ok(unsafe {
            WindowsLibrary::load_with_flags(
                path,
                LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
            )?
        }
        .into())
    }
    #[cfg(not(windows))]
    Ok(unsafe { Library::new(path)? })
}

extern "C" fn event(line: *const c_char, len: usize, _context: *mut c_void) {
    if line.is_null() || len == 0 || len > 65536 {
        return;
    }
    let bytes = unsafe { slice::from_raw_parts(line.cast::<u8>(), len) };
    if let Ok(value) = serde_json::from_slice::<Value>(bytes) {
        let mut stdout = io::stdout().lock();
        let _ = writeln!(
            stdout,
            "{}",
            serde_json::json!({"phase":"separate","activity":value})
        );
    }
}

type NativeCallback = extern "C" fn(*const c_char, usize, *mut c_void);
type RunV1 = unsafe extern "C" fn(
    *const c_char,
    *const c_char,
    *const c_char,
    NativeCallback,
    *mut c_void,
    *mut c_char,
    usize,
) -> i32;

impl Resolved {
    pub fn run(&self, input: &Path, output: &Path, config_file: &Path) -> JobResult<()> {
        fs::write(config_file, serde_json::to_vec(&self.config)?)?;
        // The BS CUDA engine loads its second DLL and cuBLAS during inference.
        #[cfg(windows)]
        let _runtime = SearchDirectory::add(self.library.parent().ok_or("Missing engine directory")?)?;
        let library = open_library(&self.library)?;
        let config = c_path(config_file)?;
        let input = c_path(input)?;
        let output = c_path(output)?;
        let mut error = [0u8; 4096];
        let status = unsafe {
            let abi: Symbol<unsafe extern "C" fn() -> u32> =
                library.get(b"openstems_engine_abi_version")?;
            if abi() != 1 {
                return Err("Separation engine identity mismatch".into());
            }
            let run: Symbol<RunV1> = library.get(b"openstems_engine_run_v1")?;
            run(
                config.as_ptr(),
                input.as_ptr(),
                output.as_ptr(),
                event,
                std::ptr::null_mut(),
                error.as_mut_ptr().cast(),
                error.len(),
            )
        };
        if status != 0 {
            let message = error.split(|byte| *byte == 0).next().unwrap_or_default();
            return Err(format!(
                "Separation failed ({status}): {}",
                String::from_utf8_lossy(message)
            )
            .into());
        }
        Ok(())
    }
}
