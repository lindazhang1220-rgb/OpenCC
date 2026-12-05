use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const HOSTS: [&str; 2] = ["StemDeck", "Audacity"];
const LIVE_FOR: Duration = Duration::from_secs(8);
const WAIT_FOR: Duration = Duration::from_secs(15);

#[derive(Clone, Deserialize, Serialize)]
pub struct Target {
    host: String,
    id: String,
    session: String,
    revision: String,
    title: String,
}

fn delivery_root() -> Option<PathBuf> {
    let base = if cfg!(windows) {
        PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
    } else {
        PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support")
    };
    Some(base.join("OpenCC/StemDelivery"))
}

fn valid_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn read_small(path: &Path) -> Option<Value> {
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(16385)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() > 16384 {
        return None;
    }
    serde_json::from_slice(&bytes).ok()
}

fn receiver(root: &Path, host: &str, id: &str) -> Option<Target> {
    if !HOSTS.contains(&host) || !valid_id(id) {
        return None;
    }
    let marker = root.join(host).join("receivers").join(format!("{id}.json"));
    let age = fs::metadata(&marker)
        .ok()?
        .modified()
        .ok()?
        .elapsed()
        .ok()?;
    if age > LIVE_FOR {
        return None;
    }
    let record = read_small(&marker)?;
    if record["schema"] != "opencc.stems.receiver.v1" {
        return None;
    }
    let target: Target = serde_json::from_value(record).ok()?;
    if target.host != host
        || target.id != id
        || !valid_id(&target.session)
        || target.title.trim().is_empty()
        || target.title.len() > 1024
        || target.revision.is_empty()
        || target.revision.len() > 128
    {
        return None;
    }
    Some(target)
}

#[tauri::command]
pub fn list_stem_targets() -> Vec<Target> {
    let Some(root) = delivery_root() else {
        return Vec::new();
    };
    let mut targets = Vec::new();
    for host in HOSTS {
        let Ok(entries) = fs::read_dir(root.join(host).join("receivers")) else {
            continue;
        };
        for entry in entries.flatten() {
            let file = entry.file_name();
            let Some(id) = file.to_str().and_then(|name| name.strip_suffix(".json")) else {
                continue;
            };
            targets.extend(receiver(&root, host, id));
        }
    }
    targets.sort_by(|a, b| (&a.host, &a.title, &a.id).cmp(&(&b.host, &b.title, &b.id)));
    targets
}

fn operation(target: &Target, result_id: &str) -> String {
    let key = json!([
        target.host,
        target.id,
        target.session,
        target.revision,
        result_id
    ]);
    format!("{:x}", Sha256::digest(key.to_string().as_bytes()))
}

fn now_ms() -> Option<u64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_millis()
        .try_into()
        .ok()
}

fn request_receipt(folder: &Path, target: &Target, id: &str) -> Option<&'static str> {
    let receipt = read_small(&folder.join("receipt.json"))?;
    if receipt["schema"] != "opencc.stems.receipt.v1"
        || receipt["operation"] != id
        || receipt["host"] != target.host
        || receipt["id"] != target.id
        || receipt["session"] != target.session
        || receipt["revision"] != target.revision
    {
        return None;
    }
    match receipt["status"].as_str()? {
        "applied" => Some("applied"),
        "targetChanged" => Some("targetChanged"),
        "rejected" => Some("rejected"),
        _ => None,
    }
}

pub fn send(
    result_id: &str,
    name: &str,
    result_root: &Path,
    files: &[(String, String)],
    target: &Target,
) -> Result<&'static str, &'static str> {
    let root = delivery_root().ok_or("unavailable")?;
    send_at(&root, result_id, name, result_root, files, target)
}

fn send_at(
    root: &Path,
    result_id: &str,
    name: &str,
    result_root: &Path,
    files: &[(String, String)],
    target: &Target,
) -> Result<&'static str, &'static str> {
    if !HOSTS.contains(&target.host.as_str()) || !valid_id(&target.id) {
        return Ok("targetChanged");
    }
    let id = operation(target, result_id);
    let requests = root.join(&target.host).join("requests");
    let published = requests.join(&id);
    // Rechecking an in-flight request uses the original receipt even after a successful
    // import changes the receiving project's revision.
    if !published.exists() {
        let Some(current) = receiver(root, &target.host, &target.id) else {
            return Ok("targetChanged");
        };
        if current.session != target.session || current.revision != target.revision {
            return Ok("targetChanged");
        }
        let manifest = read_small(&result_root.join("tracks/stems.json")).ok_or("unavailable")?;
        manifest["source"]["startMs"].as_u64().ok_or("unavailable")?;
        fs::create_dir_all(&requests).map_err(|_| "unavailable")?;
        let temporary = requests.join(format!(".{}", uuid::Uuid::new_v4()));
        fs::create_dir(&temporary).map_err(|_| "unavailable")?;
        let staged = (|| {
            let mut tracks = Vec::new();
            for (stem, filename) in files {
                let file = format!("{stem}.wav");
                let original = result_root.join("tracks").join(filename);
                let destination = temporary.join(&file);
                if fs::hard_link(&original, &destination).is_err() {
                    fs::copy(original, destination).map_err(|_| "unavailable")?;
                }
                tracks.push(json!({"id": stem, "file": file}));
            }
            let expires = now_ms().ok_or("unavailable")? + 60_000;
            let request = json!({
                "schema": "opencc.stems.request.v1", "operation": id, "target": current,
                "expiresAtMs": expires, "name": name, "source": manifest["source"],
                "audio": manifest["audio"], "tracks": tracks,
            });
            fs::write(temporary.join("request.json"), request.to_string())
                .map_err(|_| "unavailable")?;
            match fs::rename(&temporary, &published) {
                Ok(()) => Ok(()),
                Err(_) if published.is_dir() => Ok(()),
                Err(_) => Err("unavailable"),
            }
        })();
        if temporary.exists() {
            let _ = fs::remove_dir_all(temporary);
        }
        staged?;
    }

    let started = Instant::now();
    loop {
        if let Some(status) = request_receipt(&published, target, &id) {
            return Ok(status);
        }
        if published.join("expired.json").is_file() {
            return Ok("expired");
        }
        let queued = published.join("request.json");
        if read_small(&queued)
            .and_then(|request| request["expiresAtMs"].as_u64())
            .zip(now_ms())
            .is_some_and(|(expires, now)| expires <= now)
            && fs::rename(queued, published.join("expired.json")).is_ok()
        {
            for (stem, _) in files {
                let _ = fs::remove_file(published.join(format!("{stem}.wav")));
            }
            return Ok("expired");
        }
        if started.elapsed() >= WAIT_FOR {
            return Ok("pending");
        }
        thread::sleep(Duration::from_millis(150));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sends_stems_only_to_the_selected_project() {
        let scratch =
            std::env::temp_dir().join(format!("opencc-stem-test-{}", uuid::Uuid::new_v4()));
        let _cleanup = Cleanup(&scratch);
        let target = Target {
            host: "Audacity".into(),
            id: "a".repeat(32),
            session: "b".repeat(32),
            revision: "4".into(),
            title: "Selected project".into(),
        };
        let host = scratch.join(&target.host);
        let receivers = host.join("receivers");
        fs::create_dir_all(&receivers).unwrap();
        fs::write(
            receivers.join(format!("{}.json", target.id)),
            json!({"schema":"opencc.stems.receiver.v1", "host":target.host, "id":target.id,
                "session":target.session, "title":target.title, "revision":target.revision})
            .to_string(),
        )
        .unwrap();
        let result = scratch.join("result");
        let tracks = result.join("tracks");
        fs::create_dir_all(&tracks).unwrap();
        fs::write(tracks.join("07_other.wav"), b"stem fixture").unwrap();
        fs::write(
            tracks.join("stems.json"),
            json!({"source":{"startMs":1250}, "audio":{"sampleRate":48000}}).to_string(),
        )
        .unwrap();
        let files = vec![("other".into(), "07_other.wav".into())];
        let other = Target {
            id: "c".repeat(32),
            ..target.clone()
        };
        assert_eq!(
            send_at(&scratch, "result1", "Song", &result, &files, &other),
            Ok("targetChanged")
        );
        let changed = Target {
            revision: "3".into(),
            ..target.clone()
        };
        assert_eq!(
            send_at(&scratch, "result1", "Song", &result, &files, &changed),
            Ok("targetChanged")
        );
        let id = operation(&target, "result1");
        let request = host.join("requests").join(&id);

        let receiver = thread::spawn({
            let target = target.clone();
            let request = request.clone();
            let id = id.clone();
            move || {
                let launched = Instant::now();
                while !request.join("request.json").is_file() {
                    assert!(launched.elapsed() < Duration::from_secs(3));
                    thread::sleep(Duration::from_millis(10));
                }
                fs::rename(request.join("request.json"), request.join("applying.json")).unwrap();
                let data = read_small(&request.join("applying.json")).unwrap();
                assert_eq!(data["target"]["id"], target.id);
                assert_eq!(data["target"]["session"], target.session);
                assert_eq!(data["target"]["revision"], target.revision);
                assert_eq!(data["audio"]["sampleRate"], 48000);
                assert_eq!(data["tracks"], json!([{"id":"other","file":"other.wav"}]));
                assert_eq!(
                    fs::read(request.join("other.wav")).unwrap(),
                    b"stem fixture"
                );
                assert_eq!(data["source"]["startMs"], 1250);
                let mut receipt = json!({"schema":"opencc.stems.receipt.v1", "host":target.host,
                    "id":"c".repeat(32), "session":target.session, "revision":target.revision,
                    "status":"applied", "operation":id});
                fs::write(request.join("receipt.json"), receipt.to_string()).unwrap();
                assert_eq!(request_receipt(&request, &target, &id), None);
                receipt["id"] = json!(target.id);
                fs::write(request.join("receipt.tmp"), receipt.to_string()).unwrap();
                #[cfg(windows)]
                fs::remove_file(request.join("receipt.json")).unwrap();
                fs::rename(request.join("receipt.tmp"), request.join("receipt.json")).unwrap();
            }
        });
        assert_eq!(
            send_at(&scratch, "result1", "Song", &result, &files, &target),
            Ok("applied")
        );
        receiver.join().unwrap();
        assert_eq!(
            send_at(&scratch, "result1", "Song", &result, &files, &target),
            Ok("applied")
        );

        let expired = host.join("requests").join(operation(&target, "result2"));
        fs::create_dir(&expired).unwrap();
        fs::write(expired.join("request.json"), r#"{"expiresAtMs":1}"#).unwrap();
        fs::write(expired.join("other.wav"), b"expired fixture").unwrap();
        assert_eq!(
            send_at(&scratch, "result2", "Song", &result, &files, &target),
            Ok("expired")
        );
        assert!(!expired.join("other.wav").exists());
    }

    struct Cleanup<'a>(&'a Path);
    impl Drop for Cleanup<'_> {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(self.0);
        }
    }
}
