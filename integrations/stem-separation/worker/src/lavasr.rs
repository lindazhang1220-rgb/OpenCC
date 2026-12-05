use crate::{audio, bundle, JobResult};
use libloading::{Library, Symbol};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    ffi::{c_char, c_void, CStr},
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    ptr::NonNull,
};

const OUTPUT_RATE: u32 = 48_000;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Profile {
    pub bundle: PathBuf,
    pub bundle_sha256: String,
    pub runtime_files: Vec<RuntimeFile>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeFile {
    path: PathBuf,
    sha256: String,
}

#[derive(Deserialize)]
struct Bundle {
    schema_version: u32,
    library: RuntimeFile,
    model: RuntimeFile,
    device: String,
    precision: String,
    output_sample_rate: u32,
}

#[derive(Deserialize, Serialize)]
struct Job {
    data_root: PathBuf,
    profile: Profile,
    input: PathBuf,
    output: PathBuf,
    files: Vec<String>,
    input_frames: u64,
}

pub fn enhance(
    data_root: &Path,
    profile: Profile,
    input: &Path,
    output: &Path,
    files: &[&str],
    input_frames: u64,
    job_path: &Path,
) -> JobResult<u64> {
    let job = Job {
        data_root: data_root.to_owned(),
        profile,
        input: input.to_owned(),
        output: output.to_owned(),
        files: files.iter().map(|name| (*name).into()).collect(),
        input_frames,
    };
    fs::write(job_path, serde_json::to_vec(&job)?)?;
    let mut command = Command::new(std::env::current_exe()?);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    // LibTorch uses a different native runtime from the separator. Keep its DLLs
    // and thread pool in a child which the desktop app can cancel with the job.
    let status = command
        .arg("--lavasr")
        .arg(job_path)
        .stdin(Stdio::null())
        .status()?;
    if !status.success() {
        return Err("LavaSR could not finish every selected track".into());
    }
    let expected = output_frames(input_frames)?;
    for file in files {
        if audio::frames_at(&output.join(file), OUTPUT_RATE)? != expected {
            return Err("LavaSR output frames do not match the source duration".into());
        }
    }
    Ok(expected)
}

fn output_frames(input_frames: u64) -> JobResult<u64> {
    // Exact round-to-nearest of input_frames * 48000 / 44100.
    Ok(input_frames
        .checked_mul(160)
        .and_then(|v| v.checked_add(73))
        .ok_or("Audio duration is too long")?
        / 147)
}

#[cfg(windows)]
fn open_lavasr(path: &Path, runtime: &[PathBuf]) -> JobResult<Library> {
    use libloading::os::windows::{
        Library as WindowsLibrary, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32,
        LOAD_LIBRARY_SEARCH_USER_DIRS,
    };
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn AddDllDirectory(directory: *const u16) -> *mut c_void;
        fn RemoveDllDirectory(cookie: *mut c_void) -> i32;
    }
    struct SearchDirectory(NonNull<c_void>);
    impl Drop for SearchDirectory {
        fn drop(&mut self) {
            unsafe {
                RemoveDllDirectory(self.0.as_ptr());
            }
        }
    }
    let directory = runtime
        .first()
        .and_then(|file| file.parent())
        .ok_or("LavaSR CPU runtime is missing")?;
    if runtime.iter().any(|file| file.parent() != Some(directory)) {
        return Err("LavaSR CPU dependencies are not in the same folder".into());
    }
    let wide: Vec<_> = directory.as_os_str().encode_wide().chain(Some(0)).collect();
    let cookie = unsafe { AddDllDirectory(wide.as_ptr()) };
    let guard =
        SearchDirectory(NonNull::new(cookie).ok_or("Could not locate the LavaSR CPU runtime")?);
    let library = unsafe {
        WindowsLibrary::load_with_flags(
            path,
            LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR
                | LOAD_LIBRARY_SEARCH_SYSTEM32
                | LOAD_LIBRARY_SEARCH_USER_DIRS,
        )
    }?;
    drop(guard);
    Ok(library.into())
}

#[cfg(not(windows))]
fn open_lavasr(path: &Path, _runtime: &[PathBuf]) -> JobResult<Library> {
    bundle::open_library(path)
}

type Destroy = unsafe extern "C" fn(*mut c_void);
type ReadNativeText = unsafe extern "C" fn() -> *const c_char;

struct Context<'a> {
    handle: NonNull<c_void>,
    destroy: Symbol<'a, Destroy>,
}

impl Drop for Context<'_> {
    fn drop(&mut self) {
        unsafe {
            (self.destroy)(self.handle.as_ptr());
        }
    }
}

fn native_text(read: &Symbol<'_, ReadNativeText>) -> Option<String> {
    let value = unsafe { read() };
    (!value.is_null()).then(|| {
        unsafe { CStr::from_ptr(value) }
            .to_string_lossy()
            .into_owned()
    })
}

pub fn child(job_path: &Path) -> JobResult<()> {
    let job: Job = serde_json::from_slice(&fs::read(job_path)?)?;
    let root = job.data_root.canonicalize()?;
    let manifest = bundle::verified_path(&root, &job.profile.bundle, &job.profile.bundle_sha256)?;
    let manifest: Bundle = serde_json::from_slice(&fs::read(manifest)?)?;
    if manifest.schema_version != 1
        || manifest.device != "cpu"
        || manifest.precision != "float32"
        || manifest.output_sample_rate != OUTPUT_RATE
    {
        return Err("The installed LavaSR profile is incompatible".into());
    }
    let library = bundle::verified_path(&root, &manifest.library.path, &manifest.library.sha256)?;
    let model = bundle::verified_path(&root, &manifest.model.path, &manifest.model.sha256)?;
    let runtime: Vec<PathBuf> = job
        .profile
        .runtime_files
        .iter()
        .map(|file| {
            let path = if file.path.is_absolute() {
                file.path.clone()
            } else {
                root.join(&file.path)
            };
            let canonical = path.canonicalize()?;
            bundle::verify_hash(&canonical, &file.sha256)?;
            Ok(canonical)
        })
        .collect::<JobResult<_>>()?;
    if runtime.is_empty() {
        return Err("The LavaSR runtime inventory is empty".into());
    }
    // Keep LibTorch resident until this isolated process exits.
    let library = std::mem::ManuallyDrop::new(open_lavasr(&library, &runtime)?);
    let model = bundle::c_path(&model)?;
    let abi: Symbol<unsafe extern "C" fn() -> i32> = unsafe { library.get(b"lavasr_abi_version")? };
    if unsafe { abi() } != 1 {
        return Err("LavaSR ABI version does not match".into());
    }
    let defaults: Symbol<unsafe extern "C" fn() -> i32> =
        unsafe { library.get(b"lavasr_default_threads")? };
    let create: Symbol<unsafe extern "C" fn(*const c_char, i32) -> *mut c_void> =
        unsafe { library.get(b"lavasr_create")? };
    let process: Symbol<unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char) -> i32> =
        unsafe { library.get(b"lavasr_process_wav")? };
    let destroy: Symbol<Destroy> = unsafe { library.get(b"lavasr_destroy")? };
    let error: Symbol<ReadNativeText> = unsafe { library.get(b"lavasr_error")? };
    let receipt: Symbol<ReadNativeText> = unsafe { library.get(b"lavasr_receipt")? };
    let handle = NonNull::new(unsafe { create(model.as_ptr(), defaults()) })
        .ok_or_else(|| native_text(&error).unwrap_or("LavaSR could not load".into()))?;
    let context = Context { handle, destroy };
    fs::create_dir(&job.output)?;
    let frames = output_frames(job.input_frames)?;
    let total = job.files.len();
    for (index, file) in job.files.iter().enumerate() {
        let name = Path::new(file);
        if name.file_name().and_then(|v| v.to_str()) != Some(file.as_str()) {
            return Err("Invalid stem file name".into());
        }
        let source = job.input.join(name);
        let output = job.output.join(name);
        let input_c = bundle::c_path(&source)?;
        let output_c = bundle::c_path(&output)?;
        if unsafe { process(context.handle.as_ptr(), input_c.as_ptr(), output_c.as_ptr()) } != 0 {
            return Err(native_text(&error)
                .unwrap_or("LavaSR could not process the track".into())
                .into());
        }
        if audio::frames_at(&output, OUTPUT_RATE)? != frames {
            return Err("LavaSR output frames do not match the source duration".into());
        }
        let stats =
            native_text(&receipt).and_then(|text| serde_json::from_str::<Value>(&text).ok());
        println!(
            "{}",
            json!({"phase":"enhance","activity":{"index":index + 1,"total":total,"file":file,"native":stats}})
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_keeps_the_nearest_48k_sample() {
        assert_eq!(output_frames(88_200).unwrap(), 96_000);
        assert_eq!(output_frames(88_156).unwrap(), 95_952);
        assert_eq!(output_frames(10).unwrap(), 11);
    }
}
