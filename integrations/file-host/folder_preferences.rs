use serde::{Deserialize, Serialize};
use std::{fs, io, path::{Path, PathBuf}, sync::OnceLock};

static ROOT: OnceLock<PathBuf> = OnceLock::new();
static DOCUMENTS: OnceLock<PathBuf> = OnceLock::new();
static DOWNLOADS: OnceLock<PathBuf> = OnceLock::new();
static ACTIVE_MODELS: OnceLock<Option<PathBuf>> = OnceLock::new();
static ACTIVE_LIVE_MODELS: OnceLock<Option<PathBuf>> = OnceLock::new();

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FolderKind {
    Models,
    // Only the invoking native window can select the Live namespace.
    #[serde(skip)]
    LiveModels,
    Recordings,
    Subtitles,
    Downloads,
}

impl FolderKind {
    pub fn in_workspace(self, live: bool) -> Result<Self, String> {
        match (live, self) {
            (true, Self::Models) => Ok(Self::LiveModels),
            (true, Self::Recordings) => Ok(Self::Recordings),
            (true, _) | (false, Self::LiveModels | Self::Recordings) => Err("此设置不适用于当前工作区".into()),
            (false, other) => Ok(other),
        }
    }

    fn filename(self) -> &'static str {
        match self {
            Self::Models => "models",
            Self::LiveModels => "live-models",
            Self::Recordings => "live-recordings",
            Self::Subtitles => "subtitles",
            Self::Downloads => "downloads",
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderPreferences {
    model_directory: Option<PathBuf>,
    subtitle_directory: Option<PathBuf>,
    download_directory: Option<PathBuf>,
    custom_download_directory: bool,
    custom_subtitle_directory: bool,
    custom_model_directory: bool,
    model_restart_required: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    recording: Option<RecordingFolder>,
}

#[derive(Serialize)]
struct RecordingFolder {
    directory: Option<PathBuf>,
    custom: bool,
    available: bool,
}

// A disconnected drive or unreadable override must never redirect private audio.
// Only the absence of a Live override permits inheritance of the subtitle folder.
fn recording_folder() -> RecordingFolder {
    let (directory, custom) = match ROOT.get() {
        None => (None, false),
        Some(root) => match fs::symlink_metadata(root.join(FolderKind::Recordings.filename())) {
            Err(err) if err.kind() == io::ErrorKind::NotFound => (subtitle_directory(), false),
            Ok(info) if info.is_file() => (read(FolderKind::Recordings), true),
            _ => (None, true),
        },
    };
    let available = directory.as_ref().is_some_and(|p| p.is_absolute() && p.is_dir());
    RecordingFolder { directory, custom, available }
}

// Only call after explicit Start. A settings read never creates a probe or folder.
#[cfg(any(windows, target_os="macos", test))]
pub fn verify_recording_directory(expected: &Path) -> Result<(), String> {
    let current = recording_folder();
    if !current.available || current.directory.as_deref() != Some(expected) {
        return Err("live_recording_folder_changed".into());
    }
    probe_writable(expected).map_err(|_| "live_recording_folder_unwritable".into())
}

pub fn initialize(app_data: PathBuf, documents: Option<PathBuf>, downloads: Option<PathBuf>) {
    if let Some(path) = documents { DOCUMENTS.get_or_init(|| path); }
    if let Some(path) = downloads { DOWNLOADS.get_or_init(|| path.join("OpenCC")); }
    ROOT.get_or_init(|| app_data.join("folder-preferences"));
    ACTIVE_MODELS.get_or_init(|| read(FolderKind::Models));
    ACTIVE_LIVE_MODELS.get_or_init(|| read(FolderKind::LiveModels));
}

fn read(kind: FolderKind) -> Option<PathBuf> {
    let value = fs::read_to_string(ROOT.get()?.join(kind.filename())).ok()?;
    if value.contains('\0') {
        return None;
    }
    let path = PathBuf::from(value);
    path.is_absolute().then_some(path)
}

pub fn active_model_directory() -> Option<PathBuf> {
    ACTIVE_MODELS.get().cloned().flatten()
}

// Reopen applies directory changes. Inherit the existing model cache until
// Live explicitly overrides it, never a custom subtitle or downloads path.
pub fn live_model_directory() -> Option<PathBuf> {
    ACTIVE_LIVE_MODELS.get().cloned().flatten().or_else(active_model_directory)
}

fn preferred_live_models() -> Option<PathBuf> {
    read(FolderKind::LiveModels).or_else(|| read(FolderKind::Models))
}

// --sources stores its validated preference below <root>/resource-sources.
// Override the metadata root only. Asset inspection and preparation always
// receive the original cache so content-addressed model files remain shared.
pub fn source_root(cache: &Path, live: bool, write: bool) -> Result<PathBuf, String> {
    if !live { return Ok(cache.to_owned()); }
    // The picker already shows the new directory, but downloads still use
    // the active cache until restart. Never store a choice in the old cache.
    if write && live_model_directory() != preferred_live_models() {
        return Err("LIVE_SOURCE_REOPEN_REQUIRED".into());
    }
    let root = cache.join("opencc-live");
    let state = root.join("resource-sources");
    let file = state.join("source-preferences.json");
    let invalid = |_| "无法访问 Live 下载来源设置。".to_string();
    for path in [&root, &state] {
        match fs::symlink_metadata(path) {
            Ok(metadata) => {
                if !metadata.is_dir() || fs::canonicalize(path).map_err(invalid)?
                    != fs::canonicalize(cache).map_err(invalid)?.join(path.strip_prefix(cache).unwrap()) {
                    return Err("Live 下载来源目录无效。".into());
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                if !write { return Ok(cache.to_owned()); }
                fs::create_dir(path).map_err(invalid)?;
            }
            Err(error) => return Err(invalid(error)),
        }
    }
    match fs::symlink_metadata(&file) {
        Ok(meta) if !meta.is_file() || meta.len() > 64 * 1024 => Err("Live 下载来源设置无效。".into()),
        Ok(_) => Ok(root),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            Ok(if write { root } else { cache.to_owned() })
        }
        Err(error) => Err(invalid(error)),
    }
}

pub fn subtitle_directory() -> Option<PathBuf> {
    read(FolderKind::Subtitles).or_else(|| DOCUMENTS.get().cloned())
}

pub fn download_directory() -> Option<PathBuf> {
    read(FolderKind::Downloads).or_else(|| DOWNLOADS.get().cloned())
}

pub fn ready_download_directory() -> Result<PathBuf, String> {
    let custom = read(FolderKind::Downloads);
    let path = match custom {
        Some(path) => path,
        None => {
            let path = DOWNLOADS.get().ok_or("下载文件夹不可用")?;
            fs::create_dir_all(path).map_err(|err| err.to_string())?;
            path.clone()
        }
    };
    if !path.is_dir() { return Err("所选文件夹不存在".into()); }
    Ok(path)
}

pub fn open(kind: FolderKind, default_models: Option<PathBuf>) -> Result<(), String> {
    let path = match kind {
        FolderKind::Models => read(kind).or(default_models),
        FolderKind::LiveModels => preferred_live_models().or(default_models),
        FolderKind::Recordings => recording_folder().directory,
        FolderKind::Subtitles => subtitle_directory(),
        FolderKind::Downloads => Some(ready_download_directory()?),
    }.ok_or("所选文件夹不存在")?;
    open_directory(&path)
}

pub(crate) fn open_directory(path: &Path) -> Result<(), String> {
    if !path.is_absolute() || !path.is_dir() { return Err("所选文件夹不存在".into()); }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        let verb: Vec<u16> = "open".encode_utf16().chain(Some(0)).collect();
        let result = unsafe { ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), wide.as_ptr(),
            std::ptr::null(), std::ptr::null(), 1) };
        if result as isize <= 32 { return Err("无法打开文件夹".into()); }
    }
    #[cfg(target_os = "macos")]
    if !std::process::Command::new("/usr/bin/open").arg(path).status()
        .map_err(|err| err.to_string())?.success() { return Err("无法打开文件夹".into()); }
    Ok(())
}

pub fn snapshot(default_models: Option<PathBuf>) -> FolderPreferences {
    snapshot_for(default_models, false)
}

pub fn snapshot_for(default_models: Option<PathBuf>, live: bool) -> FolderPreferences {
    if live {
        let models = preferred_live_models();
        return FolderPreferences {
            custom_model_directory: read(FolderKind::LiveModels).is_some(),
            model_restart_required: live_model_directory() != models,
            model_directory: models.or(default_models),
            subtitle_directory: None,
            custom_subtitle_directory: false,
            download_directory: None,
            custom_download_directory: false,
            recording: Some(recording_folder()),
        };
    }
    let models = read(FolderKind::Models);
    FolderPreferences {
        custom_model_directory: models.is_some(),
        model_restart_required: active_model_directory() != models,
        model_directory: models.or(default_models),
        subtitle_directory: subtitle_directory(),
        custom_subtitle_directory: read(FolderKind::Subtitles).is_some(),
        download_directory: download_directory(),
        custom_download_directory: read(FolderKind::Downloads).is_some(),
        recording: None,
    }
}

pub fn validate_model_directory(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    if path.ancestors().any(|entry| {
        entry.extension().and_then(|part| part.to_str()).is_some_and(|ext| ext.eq_ignore_ascii_case("app"))
    }) {
        return Err("模型缓存必须位于应用包之外".into());
    }
    #[cfg(windows)]
    {
        let root = path.to_string_lossy().to_ascii_lowercase();
        if root.starts_with(r"c:\") || root.starts_with(r"\\?\c:\") {
            return Err("模型目录不能位于 C 盘".into());
        }
    }
    Ok(())
}

fn probe_writable(path: &Path) -> Result<(), String> {
    let probe = path.join(format!(".opencc-write-{}", uuid::Uuid::new_v4()));
    drop(fs::OpenOptions::new().write(true).create_new(true).open(&probe)
        .map_err(|_| "无法写入所选文件夹")?);
    fs::remove_file(probe).map_err(|_| "无法写入所选文件夹".into())
}

pub fn save(kind: FolderKind, path: &Path) -> Result<(), String> {
    let value = path.to_str().filter(|value| !value.contains('\0')).ok_or("文件夹路径无效")?;
    if !path.is_absolute() || !path.is_dir() {
        return Err("所选文件夹不存在".into());
    }
    let physical = fs::canonicalize(path).map_err(|err| err.to_string())?;
    if matches!(kind, FolderKind::Models | FolderKind::LiveModels) {
        validate_model_directory(path)?;
        validate_model_directory(&physical)?;
    }

    probe_writable(path)?;

    let root = ROOT.get().ok_or("用户设置目录未初始化")?;
    fs::create_dir_all(root).map_err(|err| err.to_string())?;
    let temporary = root.join(format!(".{}", uuid::Uuid::new_v4()));
    let result = fs::write(&temporary, value)
        .and_then(|_| fs::rename(&temporary, root.join(kind.filename())));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result.map_err(|err| err.to_string())
}

pub fn reset(kind: FolderKind) -> Result<(), String> {
    let root = ROOT.get().ok_or("用户设置目录未初始化")?;
    match fs::remove_file(root.join(kind.filename())) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_persist_independently_and_model_changes_wait_for_reopen() {
        let root = std::env::temp_dir().join(format!("opencc-folders-{}", uuid::Uuid::new_v4()));
        let preferences = root.join("folder-preferences");
        let original_models = root.join("Models");
        let captions = root.join("字幕");
        let next_captions = root.join("Next Captions");
        for path in [&preferences, &original_models, &captions, &next_captions] {
            fs::create_dir_all(path).unwrap();
        }
        fs::write(preferences.join("models"), original_models.to_str().unwrap()).unwrap();
        initialize(root.clone(), Some(root.clone()), Some(root.clone()));
        // Reading before an override inherits the exact original preference
        // without creating a second cache or changing the offline file.
        let state = original_models.join("resource-sources");
        fs::create_dir(&state).unwrap();
        let offline = state.join("source-preferences.json");
        fs::write(&offline, br#"{"mode":"modelscope"}"#).unwrap();
        assert_eq!(source_root(&original_models, true, false).unwrap(), original_models);
        assert!(!original_models.join("opencc-live").exists());
        let own = source_root(&original_models, true, true).unwrap();
        assert_eq!(own, original_models.join("opencc-live"));
        fs::write(own.join("resource-sources/source-preferences.json"), br#"{"mode":"auto"}"#).unwrap();
        assert_eq!(source_root(&original_models, true, false).unwrap(), own);
        assert_eq!(source_root(&original_models, false, true).unwrap(), original_models);
        assert_eq!(fs::read(offline).unwrap(), br#"{"mode":"modelscope"}"#);
        assert!(!own.join("models").exists());

        let live = FolderKind::Models.in_workspace(true).unwrap();
        assert!(FolderKind::Downloads.in_workspace(true).is_err());
        assert!(FolderKind::Subtitles.in_workspace(true).is_err());
        assert!(serde_json::from_str::<FolderKind>("\"livemodels\"").is_err());
        let inherited = snapshot_for(None, true);
        assert_eq!(inherited.model_directory.as_ref(), Some(&original_models));
        assert!(!inherited.custom_model_directory && !inherited.model_restart_required);
        assert!(inherited.subtitle_directory.is_none() && inherited.download_directory.is_none());
        let live_path = root.join("Live");
        fs::create_dir(&live_path).unwrap();
        save(live, &live_path).unwrap();
        let changed = snapshot_for(None, true);
        assert!(changed.custom_model_directory && changed.model_restart_required);
        assert_eq!(source_root(&original_models, true, true).unwrap_err(), "LIVE_SOURCE_REOPEN_REQUIRED");
        assert_eq!(source_root(&original_models, true, false).unwrap(), own);
        assert_eq!(source_root(&original_models, false, true).unwrap(), original_models);
        assert!(!live_path.join("opencc-live").exists());
        assert_eq!(changed.model_directory.as_ref(), Some(&live_path));
        assert_eq!(live_model_directory().as_ref(), Some(&original_models));
        assert_eq!(snapshot(None).model_directory.as_ref(), Some(&original_models));
        assert!(!snapshot(None).model_restart_required);
        save(FolderKind::Models, &captions).unwrap();
        assert_eq!(preferred_live_models().as_ref(), Some(&live_path));
        reset(live).unwrap();
        assert_eq!(preferred_live_models().as_ref(), Some(&captions));
        assert_eq!(snapshot(None).model_directory.as_ref(), Some(&captions));
        save(FolderKind::Models, &original_models).unwrap();
        assert!(!snapshot_for(None, true).model_restart_required);
        assert_eq!(source_root(&original_models, true, true).unwrap(), own);
        let default = ready_download_directory().unwrap();
        save(FolderKind::Downloads, &captions).unwrap();
        assert_eq!(ready_download_directory().unwrap(), captions);
        reset(FolderKind::Downloads).unwrap();
        assert_eq!(ready_download_directory().unwrap(), default);

        assert_eq!(active_model_directory(), Some(original_models.clone()));
        assert!(!snapshot(None).model_restart_required);
        save(FolderKind::Subtitles, &captions).unwrap();
        assert_eq!(subtitle_directory(), Some(captions.clone()));
        let recording = serde_json::from_str::<FolderKind>("\"recordings\"").unwrap();
        assert!(recording.in_workspace(false).is_err());
        let recording = recording.in_workspace(true).unwrap();
        assert!(serde_json::to_value(snapshot(None)).unwrap().get("recording").is_none());
        let initial = snapshot_for(None, true).recording.unwrap();
        assert!(!initial.custom && initial.available);
        assert_eq!(initial.directory.as_ref(), Some(&captions));
        let recording_file = preferences.join("live-recordings");
        assert!(!recording_file.exists());
        let target = root.join("Live 录音");
        fs::create_dir(&target).unwrap();
        save(recording, &target).unwrap();
        assert_eq!(subtitle_directory(), Some(captions.clone()));
        assert!(verify_recording_directory(&captions).is_err());
        verify_recording_directory(&target).unwrap();
        assert_eq!(fs::read_dir(&target).unwrap().count(), 0);
        let next = snapshot_for(None, true).recording.unwrap();
        assert!(next.custom && next.available);
        assert_eq!(next.directory.as_ref(), Some(&target));
        fs::remove_dir(&target).unwrap();
        assert!(verify_recording_directory(&target).is_err());
        assert!(save(recording, &target).is_err());
        let missing = snapshot_for(None, true).recording.unwrap();
        assert!(missing.custom && !missing.available);
        assert_eq!(missing.directory.as_ref(), Some(&target));
        fs::write(&recording_file, b"relative").unwrap();
        assert!(recording_folder().directory.is_none());
        assert!(verify_recording_directory(&captions).is_err());
        reset(recording).unwrap();
        assert_eq!(recording_folder().directory.as_ref(), Some(&captions));
        save(FolderKind::Subtitles, &next_captions).unwrap();
        assert_eq!(subtitle_directory(), Some(next_captions));
        assert_eq!(active_model_directory(), Some(original_models.clone()));

        reset(FolderKind::Models).unwrap();
        assert!(snapshot(None).model_restart_required);
        assert_eq!(active_model_directory(), Some(original_models));
        assert!(subtitle_directory().is_some());
        reset(FolderKind::Subtitles).unwrap();
        assert_eq!(subtitle_directory(), Some(root.clone()));
        assert!(save(FolderKind::Subtitles, Path::new("relative")).is_err());

        fs::remove_dir_all(root).unwrap();
    }
}
