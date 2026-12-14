use super::{process, Running, Unpublished};
use crate::audio::file_sha256;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::Ordering;

#[derive(Deserialize)]
struct Index {
    assets: BTreeMap<String, Asset>,
    routes: BTreeMap<String, Vec<String>>,
    enhancement: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Asset {
    sha256: String,
    bytes: u64,
    download: Option<Download>,
    zip_member: Option<String>,
    #[serde(default)]
    archive: bool,
    #[serde(default)]
    zstd_archive: bool,
    #[cfg(target_os = "macos")]
    archive_member: Option<String>,
}

#[derive(Deserialize)]
struct Download {
    sha256: String,
    bytes: u64,
    urls: BTreeMap<String, String>,
}

fn relative(name: &str) -> Result<&Path, String> {
    let path = Path::new(name);
    if name.is_empty() || name.contains('\\') || !path.components().all(|c| matches!(c, Component::Normal(_))) {
        return Err("Invalid resource path".into());
    }
    Ok(path)
}

fn valid(path: &Path, size: u64, digest: &str) -> bool {
    path.metadata().is_ok_and(|m| m.is_file() && m.len() == size)
        && file_sha256(path).is_ok_and(|got| got == digest)
}

fn tool(name: &str) -> PathBuf {
    #[cfg(windows)]
    { PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into())).join("System32").join(format!("{name}.exe")) }
    #[cfg(not(windows))]
    { Path::new("/usr/bin").join(name) }
}

fn io_error(error: std::io::Error) -> String { error.to_string() }

pub(super) fn prepare(
    source: &Path, digest: &str, cache: &Path, work: &Path, model: &str, enhance: bool,
    token: &Running, mirror: &str, progress: impl Fn(Value),
) -> Result<PathBuf, String> {
    progress(json!({"phase":"verifying"}));
    let index_path = source.with_file_name("downloads.json");
    if file_sha256(&index_path)? != digest {
        return Err("Stem download catalog failed verification.".into());
    }
    let index: Index = serde_json::from_slice(&fs::read(&index_path).map_err(io_error)?)
        .map_err(|_| "Invalid stem download catalog")?;
    let mut names: BTreeSet<_> = index.routes.get(model).ok_or("Missing stem model")?.iter().collect();
    if enhance { names.extend(index.enhancement.iter()); }
    let root = cache.join("stems").join(digest);
    fs::create_dir_all(&root).map_err(io_error)?;
    let mut pending = BTreeMap::<String, Vec<(&String, &Asset)>>::new();
    for name in names {
        let asset = index.assets.get(name).ok_or("Missing stem resource")?;
        let rel = relative(name)?;
        let target = root.join(rel);
        if valid(&target, asset.bytes, &asset.sha256) { continue; }
        fs::create_dir_all(target.parent().ok_or("Invalid resource path")?).map_err(io_error)?;
        if let Some(download) = &asset.download {
            pending.entry(download.sha256.clone()).or_default().push((name, asset));
        } else {
            let file = source.join(rel);
            if !valid(&file, asset.bytes, &asset.sha256) { return Err("Local stem resource failed verification.".into()); }
            install(&file, &target, asset)?;
        }
    }
    let scratch = work.join(format!("resource-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&scratch).map_err(io_error)?;
    let _cleanup = Unpublished(Some(scratch.clone()));
    let work = scratch.as_path();
    // Count unique network objects, not the files extracted from each archive.
    let file_count = pending.len();
    for (index, (id, members)) in pending.into_iter().enumerate() {
        if token.1.load(Ordering::Acquire) { return Err("Separation cancelled.".into()); }
        let stage = |phase: &str| progress(json!({
            "phase":phase, "fileIndex":index + 1, "fileCount":file_count
        }));
        let (label, first) = members[0];
        let download = first.download.as_ref().ok_or("Missing download")?;
        let payload = work.join("resource.download");
        let sources: &[&str] = match mirror {"modelscope" => &["modelscope"], "huggingface" => &["huggingface"], _ => &["huggingface", "modelscope"]};
        let mut fetched = false;
        for key in sources {
            let url = download.urls.get(*key).ok_or("Missing download source")?;
            let args = ["--disable", "--fail", "--location", "--silent", "--show-error", "--proto", "=https",
                "--proto-redir", "=https", "--connect-timeout", "20", "--max-filesize", &download.bytes.to_string(),
                "--output", payload.to_str().ok_or("Invalid cache folder")?, url].map(str::to_owned);
            // A failed mirror can leave partial bytes. Never credit those bytes
            // to the next provider or show them as completed on a retry.
            if payload.exists() { fs::remove_file(&payload).map_err(io_error)?; }
            let transfer = |received| progress(json!({
                "phase":"download", "fileIndex":index + 1, "fileCount":file_count,
                "bytesDone":received, "bytesTotal":download.bytes, "download":{"provider":key}
            }));
            transfer(0u64);
            let mut percent = 0;
            let result = process::run(&tool("curl"), &args, work, &token.1, process::Options::separation(), |_| {
                let received = payload.metadata().map(|v|v.len()).unwrap_or(0);
                let current = received.saturating_mul(100) / download.bytes.max(1);
                if percent != current { transfer(received); percent = current; }
                Ok(())
            });
            if result.is_ok() {
                stage("verifying");
                if valid(&payload, download.bytes, &id) { fetched = true; break; }
            }
            if token.1.load(Ordering::Acquire) { return Err("Separation cancelled.".into()); }
        }
        if !fetched { return Err(format!("Could not download or verify {label}.")); }
        stage(if first.archive || first.zstd_archive || first.zip_member.is_some() {
            "extracting"
        } else {
            "copying"
        });
        if first.archive || first.zstd_archive {
            #[cfg(target_os = "macos")]
            {
            let file = fs::File::open(&payload).map_err(io_error)?;
            let reader: Box<dyn std::io::Read> = if first.zstd_archive {
                Box::new(zstd::stream::read::Decoder::new(file).map_err(io_error)?)
            } else {
                Box::new(flate2::read::GzDecoder::new(file))
            };
            let mut tar = tar::Archive::new(reader);
            let mut wanted = BTreeMap::<&str, Vec<_>>::new();
            for (name, asset) in members {
                wanted.entry(asset.archive_member.as_deref().unwrap_or(name)).or_default().push((name, asset));
            }
            for item in tar.entries().map_err(io_error)? {
                if token.1.load(Ordering::Acquire) { return Err("Separation cancelled.".into()); }
                let mut item = item.map_err(io_error)?;
                let name = item.path().map_err(io_error)?.to_string_lossy().into_owned();
                let name = name.trim_start_matches("./").trim_start_matches("runtime/portable/");
                if let Some(targets) = wanted.remove(name) {
                    if !item.header().entry_type().is_file() || targets.iter().any(|(_, a)| a.bytes != item.size()) { return Err(format!("Invalid archive member: {name}")); }
                    let file = work.join("resource.member");
                    std::io::copy(&mut item, &mut fs::File::create(&file).map_err(io_error)?).map_err(io_error)?;
                    for (target, asset) in targets {
                        install(&file, &root.join(relative(target)?), asset)?;
                    }
                }
            }
            if !wanted.is_empty() { return Err("Incomplete model archive".into()); }
            }
            #[cfg(not(target_os = "macos"))]
            return Err("Unexpected archive format for this platform".into());
        } else if first.zip_member.is_some() {
            let extracted = work.join("archive");
            fs::create_dir_all(&extracted).map_err(io_error)?;
            let mut args = vec!["-xf".into(), payload.to_string_lossy().into_owned(), "-C".into(), extracted.to_string_lossy().into_owned()];
            let mut paths = BTreeSet::new();
            for (_,asset) in &members { paths.insert(relative(asset.zip_member.as_deref().ok_or("Missing archive member")?)?); }
            args.extend(paths.iter().map(|p|p.to_string_lossy().into_owned()));
            process::run(&tool("tar"), &args, work, &token.1, process::Options::separation(), |_| Ok(()))
                .map_err(|_| "Could not extract the runtime archive")?;
            for (name,asset) in members {
                let file = extracted.join(relative(asset.zip_member.as_deref().ok_or("Missing archive member")?)?);
                install(&file,&root.join(relative(name)?),asset)?;
            }
        } else {
            for (name,asset) in members { install(&payload, &root.join(relative(name)?), asset)?; }
        }
        fs::remove_file(&payload).map_err(io_error)?;
    }
    Ok(root)
}

fn install(source: &Path, target: &Path, asset: &Asset) -> Result<(), String> {
    if !valid(source, asset.bytes, &asset.sha256) { return Err("Stem resource checksum mismatch".into()); }
    let temp = target.with_extension(uuid::Uuid::new_v4().to_string());
    fs::copy(source, &temp).map_err(io_error)?;
    if let Err(error) = fs::rename(&temp, target) {
        let _ = fs::remove_file(temp);
        if !valid(target, asset.bytes, &asset.sha256) { return Err(error.to_string()); }
    }
    Ok(())
}
