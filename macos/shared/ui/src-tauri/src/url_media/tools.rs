//! Pinned tool closures inherited from the released AutoSubs Ultra catalog.
use super::{
    check_cancel, digest_file, ensure_directory, regular, ArchiveRequest, OwnedDirectory,
    ResolveArchive, Result, Source,
};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, Metadata, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pin {
    schema: String,
    tool_revision: String,
    archive: Archive,
    executables: Executables,
    member_count: usize,
    unpacked_bytes: u64,
    members: Vec<Member>,
}
#[derive(Deserialize)]
struct Archive {
    path: String,
    format: String,
    bytes: u64,
    sha256: String,
}
#[derive(Deserialize)]
struct Executables {
    downloader: String,
    deno: String,
    ffmpeg: String,
    ffprobe: String,
}
#[derive(Deserialize)]
struct Member {
    path: String,
    bytes: u64,
    sha256: String,
    mode: u32,
}

pub(super) struct Toolset {
    pub revision: String,
    pub downloader: PathBuf,
    pub deno: PathBuf,
    pub ffmpeg: PathBuf,
    pub ffprobe: PathBuf,
}

fn safe_relative(value: &str) -> bool {
    !value.is_empty()
        && !value.contains(['\\', ':', '\0'])
        && value
            .split('/')
            .all(|s| !s.is_empty() && s != "." && s != ".." && !s.chars().any(char::is_control))
}
fn hex(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}
fn load_pin() -> Result<Pin> {
    #[cfg(all(windows, target_arch = "x86_64"))]
    const PIN: (&[u8], &str) = (
        include_bytes!("pins/windows-x86_64.json"),
        "755fe5d9d359f338769cec6531015edcab753557d1e66a9ef031e67dc0dc0213",
    );
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    const PIN: (&[u8], &str) = (
        include_bytes!("pins/macos-arm64.json"),
        "6e809a57107fe0c9278e6f0499209c4c47119cc3a5a7f72911fb7a3b2f098531",
    );
    #[cfg(not(any(
        all(windows, target_arch = "x86_64"),
        all(target_os = "macos", target_arch = "aarch64")
    )))]
    const PIN: (&[u8], &str) = (&[], "");
    if PIN.0.is_empty() {
        return Err("url_tools_platform_unavailable");
    }
    if format!("{:x}", Sha256::digest(PIN.0)) != PIN.1 {
        return Err("url_tool_manifest_invalid");
    }
    let pin: Pin = serde_json::from_slice(PIN.0).map_err(|_| "url_tool_manifest_invalid")?;
    let unique: BTreeSet<_> = pin.members.iter().map(|m| m.path.as_str()).collect();
    if pin.schema != "OpenCC.PrivateTools.Target/1"
        || !super::valid_id(&pin.tool_revision)
        || !matches!(pin.archive.format.as_str(), "zip" | "tar.gz")
        || pin.archive.path
            != format!(
                "objects/{}/private-tools.{}",
                pin.archive.sha256, pin.archive.format
            )
        || pin.archive.bytes == 0
        || pin.archive.bytes > 512 * 1024 * 1024
        || !hex(&pin.archive.sha256)
        || pin.member_count != pin.members.len()
        || unique.len() != pin.members.len()
        || pin.unpacked_bytes != pin.members.iter().map(|member| member.bytes).sum::<u64>()
        || pin.members.iter().any(|member| {
            !safe_relative(&member.path)
                || !hex(&member.sha256)
                || !matches!(member.mode, 0o644 | 0o755)
        })
        || [
            &pin.executables.downloader,
            &pin.executables.deno,
            &pin.executables.ffmpeg,
            &pin.executables.ffprobe,
        ]
        .into_iter()
        .any(|entry| !unique.contains(entry.as_str()))
    {
        return Err("url_tool_manifest_invalid");
    }
    Ok(pin)
}

pub(super) fn prepare(
    owned_cache: &Path,
    root: &Path,
    source: Source,
    resolver: &ResolveArchive<'_>,
    flag: &AtomicBool,
    notify: &impl Fn(&str, Value),
) -> Result<Toolset> {
    let pin = load_pin()?;
    let cache = ensure_directory(root, "tools")?;
    let installed = cache.join(&pin.tool_revision);
    match fs::symlink_metadata(&installed) {
        Ok(_) => {
            notify("verifying-tools", json!({}));
            return verify(&installed, &pin, flag);
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return Err("url_tool_cache_invalid"),
    }
    let stage = OwnedDirectory::create(&cache, "tools")?;
    let outcome = (|| {
        let request = ArchiveRequest {
            cache_directory: owned_cache,
            object_path: &pin.archive.path,
            sha256: &pin.archive.sha256,
            bytes: pin.archive.bytes,
            source,
        };
        let result = resolver(&request, flag, &|mut event| {
            event["assetId"] = json!(pin.archive.path);
            notify("downloading-tools", event);
        });
        check_cancel(flag)?;
        let path = result.map_err(|_| "url_tool_download_failed")?;
        let archive = verified_archive(owned_cache, &path, &pin.archive, flag)?;
        notify("extracting-tools", json!({}));
        let payload = ensure_directory(&stage.path, "payload")?;
        extract(archive, &payload, &pin, flag)?;
        check_cancel(flag)?;
        // Another plugin window may have just published the same revision.
        // Only an exact verified closure can win or be reused.
        if fs::rename(&payload, &installed).is_err() && !installed.is_dir() {
            return Err("url_tool_publish_failed");
        }
        verify(&installed, &pin, flag)
    })();
    stage.remove().map_err(|_| "url_tool_cleanup_pending")?;
    outcome
}

fn same_identity(left: &Metadata, right: &Metadata) -> bool {
    left.dev() == right.dev() && left.ino() == right.ino()
}

fn verified_archive(
    owned_cache: &Path,
    path: &Path,
    pin: &Archive,
    flag: &AtomicBool,
) -> Result<File> {
    let meta = fs::symlink_metadata(path).map_err(|_| "url_tool_archive_unavailable")?;
    if !path.is_absolute() || !meta.is_file() || !regular(&meta) || meta.len() != pin.bytes {
        return Err("url_tool_archive_identity_invalid");
    }
    let path = fs::canonicalize(path).map_err(|_| "url_tool_archive_unavailable")?;
    let archive_name = Path::new(&pin.path)
        .file_name()
        .ok_or("url_tool_archive_path_invalid")?;
    let managed = owned_cache.join("url-tool-archives");
    let object = managed.join(&pin.sha256);
    for directory in [&managed, &object] {
        let metadata = fs::symlink_metadata(directory).map_err(|_| "url_tool_archive_path_invalid")?;
        if !metadata.is_dir() || !regular(&metadata) {
            return Err("url_tool_archive_path_invalid");
        }
    }
    let cache_identity = fs::metadata(owned_cache).map_err(|_| "url_tool_archive_path_invalid")?;
    let containing_cache = path.ancestors().nth(3).ok_or("url_tool_archive_path_invalid")?;
    let containing_identity = fs::metadata(containing_cache).map_err(|_| "url_tool_archive_path_invalid")?;
    let expected = fs::symlink_metadata(object.join(archive_name)).map_err(|_| "url_tool_archive_path_invalid")?;
    if !same_identity(&containing_identity, &cache_identity)
        || !expected.is_file() || !regular(&expected) || !same_identity(&meta, &expected)
    {
        return Err("url_tool_archive_path_invalid");
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(1);
    }
    let mut file = options
        .open(&path)
        .map_err(|_| "url_tool_archive_unavailable")?;
    let opened = file.metadata().map_err(|_| "url_tool_archive_unavailable")?;
    if !same_identity(&expected, &opened) || opened.len() != pin.bytes {
        return Err("url_tool_archive_identity_invalid");
    }
    let mut buffer = vec![0; 1024 * 1024];
    let mut bytes = 0;
    let mut hash = Sha256::new();
    loop {
        check_cancel(flag)?;
        let n = file
            .read(&mut buffer)
            .map_err(|_| "url_tool_archive_unavailable")?;
        if n == 0 {
            break;
        }
        bytes += n as u64;
        if bytes > pin.bytes {
            return Err("url_tool_archive_identity_invalid");
        }
        hash.update(&buffer[..n]);
    }
    if bytes != pin.bytes || format!("{:x}", hash.finalize()) != pin.sha256 {
        return Err("url_tool_archive_identity_invalid");
    }
    file.seek(SeekFrom::Start(0))
        .map_err(|_| "url_tool_archive_unavailable")?;
    Ok(file)
}

fn extract(raw: File, root: &Path, pin: &Pin, flag: &AtomicBool) -> Result<()> {
    let members: BTreeMap<_, _> = pin.members.iter().map(|m| (m.path.as_str(), m)).collect();
    let mut seen = BTreeSet::new();
    let mut install = |name: &str, reader: &mut dyn Read| -> Result<()> {
        let member = members.get(name).ok_or("url_tool_member_unexpected")?;
        if !seen.insert(member.path.as_str()) {
            return Err("url_tool_member_unexpected");
        }
        let components: Vec<_> = name.split('/').collect();
        let (leaf, parents) = components.split_last().ok_or("url_tool_member_invalid")?;
        let mut directory = root.to_path_buf();
        for parent in parents {
            directory = ensure_directory(&directory, parent)?;
        }
        let path = directory.join(leaf);
        let mut file = File::create_new(&path).map_err(|_| "url_tool_storage_failed")?;
        let mut buffer = [0; 64 * 1024];
        let mut bytes = 0;
        let mut hash = Sha256::new();
        loop {
            check_cancel(flag)?;
            let n = reader
                .read(&mut buffer)
                .map_err(|_| "url_tool_member_invalid")?;
            if n == 0 {
                break;
            }
            bytes += n as u64;
            if bytes > member.bytes {
                return Err("url_tool_member_invalid");
            }
            file.write_all(&buffer[..n])
                .map_err(|_| "url_tool_storage_failed")?;
            hash.update(&buffer[..n]);
        }
        if bytes != member.bytes || format!("{:x}", hash.finalize()) != member.sha256 {
            return Err("url_tool_member_invalid");
        }
        file.sync_all().map_err(|_| "url_tool_storage_failed")?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(member.mode))
                .map_err(|_| "url_tool_storage_failed")?;
        }
        Ok(())
    };
    #[cfg(windows)]
    {
        if pin.archive.format != "zip" {
            return Err("url_tool_archive_invalid");
        }
        let mut reader = zip::ZipArchive::new(raw).map_err(|_| "url_tool_archive_invalid")?;
        for index in 0..reader.len() {
            check_cancel(flag)?;
            let mut entry = reader
                .by_index(index)
                .map_err(|_| "url_tool_archive_invalid")?;
            if entry.is_dir() {
                continue;
            }
            if !entry.is_file() || entry.enclosed_name().is_none() {
                return Err("url_tool_member_invalid");
            }
            let name = entry.name().to_owned();
            install(&name, &mut entry)?;
        }
    }
    #[cfg(target_os = "macos")]
    {
        if pin.archive.format != "tar.gz" {
            return Err("url_tool_archive_invalid");
        }
        let mut reader = tar::Archive::new(flate2::read::GzDecoder::new(raw));
        for entry in reader.entries().map_err(|_| "url_tool_archive_invalid")? {
            check_cancel(flag)?;
            let mut entry = entry.map_err(|_| "url_tool_archive_invalid")?;
            if entry.header().entry_type().is_dir() {
                continue;
            }
            if !entry.header().entry_type().is_file() {
                return Err("url_tool_member_invalid");
            }
            let name = entry
                .path()
                .map_err(|_| "url_tool_member_invalid")?
                .to_str()
                .ok_or("url_tool_member_invalid")?
                .to_owned();
            install(&name, &mut entry)?;
        }
    }
    if seen.len() != members.len() {
        return Err("url_tool_member_missing");
    }
    Ok(())
}

fn verify(root: &Path, pin: &Pin, flag: &AtomicBool) -> Result<Toolset> {
    let expected: BTreeMap<_, _> = pin
        .members
        .iter()
        .map(|member| (root.join(&member.path), member))
        .collect();
    let mut directories = BTreeSet::from([root.to_path_buf()]);
    for path in expected.keys() {
        for parent in path.ancestors().skip(1).take_while(|p| p.starts_with(root)) {
            directories.insert(parent.to_path_buf());
        }
    }
    let mut seen = 0;
    for directory in &directories {
        check_cancel(flag)?;
        let meta = fs::symlink_metadata(directory).map_err(|_| "url_tool_cache_invalid")?;
        if !meta.is_dir() || !regular(&meta) {
            return Err("url_tool_cache_invalid");
        }
        for entry in fs::read_dir(directory).map_err(|_| "url_tool_cache_invalid")? {
            let entry = entry.map_err(|_| "url_tool_cache_invalid")?;
            let path = entry.path();
            if directories.contains(&path) {
                continue;
            }
            let member = expected.get(&path).ok_or("url_tool_cache_invalid")?;
            let actual = digest_file(&path, member.bytes, flag)?;
            if actual != (member.bytes, member.sha256.clone()) {
                return Err("url_tool_cache_invalid");
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if fs::metadata(&path)
                    .map_err(|_| "url_tool_cache_invalid")?
                    .permissions()
                    .mode()
                    & 0o777
                    != member.mode
                {
                    return Err("url_tool_cache_invalid");
                }
            }
            seen += 1;
        }
    }
    if seen != expected.len() {
        return Err("url_tool_member_missing");
    }
    Ok(Toolset {
        revision: pin.tool_revision.clone(),
        downloader: root.join(&pin.executables.downloader),
        deno: root.join(&pin.executables.deno),
        ffmpeg: root.join(&pin.executables.ffmpeg),
        ffprobe: root.join(&pin.executables.ffprobe),
    })
}
