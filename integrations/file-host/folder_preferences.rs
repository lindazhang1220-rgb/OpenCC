use serde::{Deserialize, Serialize};
use std::{fs, io, path::{Path, PathBuf}, sync::OnceLock};

static ROOT: OnceLock<PathBuf> = OnceLock::new();
static DOCUMENTS: OnceLock<PathBuf> = OnceLock::new();
static DOWNLOADS: OnceLock<PathBuf> = OnceLock::new();
static ACTIVE_MODELS: OnceLock<Option<PathBuf>> = OnceLock::new();

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FolderKind {
    Models,
    Subtitles,
    Downloads,
}

impl FolderKind {
    fn filename(self) -> &'static str {
        match self {
            Self::Models => "models",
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
}

pub fn initialize(app_data: PathBuf, documents: Option<PathBuf>, downloads: Option<PathBuf>) {
    if let Some(path) = documents { DOCUMENTS.get_or_init(|| path); }
    if let Some(path) = downloads { DOWNLOADS.get_or_init(|| path.join("OpenCC")); }
    ROOT.get_or_init(|| app_data.join("folder-preferences"));
    ACTIVE_MODELS.get_or_init(|| read(FolderKind::Models));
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
        FolderKind::Subtitles => subtitle_directory(),
        FolderKind::Downloads => Some(ready_download_directory()?),
    }.filter(|path| path.is_absolute() && path.is_dir()).ok_or("所选文件夹不存在")?;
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
    let models = read(FolderKind::Models);
    FolderPreferences {
        custom_model_directory: models.is_some(),
        model_restart_required: active_model_directory() != models,
        model_directory: models.or(default_models),
        subtitle_directory: subtitle_directory(),
        custom_subtitle_directory: read(FolderKind::Subtitles).is_some(),
        download_directory: download_directory(),
        custom_download_directory: read(FolderKind::Downloads).is_some(),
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

pub fn save(kind: FolderKind, path: &Path) -> Result<(), String> {
    let value = path.to_str().filter(|value| !value.contains('\0')).ok_or("文件夹路径无效")?;
    if !path.is_absolute() || !path.is_dir() {
        return Err("所选文件夹不存在".into());
    }
    let physical = fs::canonicalize(path).map_err(|err| err.to_string())?;
    if matches!(kind, FolderKind::Models) {
        validate_model_directory(path)?;
        validate_model_directory(&physical)?;
    }

    let probe = path.join(format!(".opencc-write-{}", uuid::Uuid::new_v4()));
    drop(fs::OpenOptions::new().write(true).create_new(true).open(&probe)
        .map_err(|_| "无法写入所选文件夹")?);
    fs::remove_file(probe).map_err(|_| "无法写入所选文件夹")?;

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
        let default = ready_download_directory().unwrap();
        save(FolderKind::Downloads, &captions).unwrap();
        assert_eq!(ready_download_directory().unwrap(), captions);
        reset(FolderKind::Downloads).unwrap();
        assert_eq!(ready_download_directory().unwrap(), default);

        assert_eq!(active_model_directory(), Some(original_models.clone()));
        assert!(!snapshot(None).model_restart_required);
        save(FolderKind::Subtitles, &captions).unwrap();
        assert_eq!(subtitle_directory(), Some(captions));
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
