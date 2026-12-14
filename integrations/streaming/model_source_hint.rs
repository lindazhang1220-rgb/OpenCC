//! Settings guidance only. The pinned Worker decides readiness, verifies files
//! and prepares the model. A hint must never enable download or change policy.
use serde_json::Value;
use std::{fs, path::Path};

pub(super) fn annotate(receipt: &mut Value, resources: &Path, request: &str) {
    if receipt["kind"] != "liveModelResources" || receipt["sourceScope"] != "workspace-v1" {
        return;
    }
    let other = match receipt["mode"].as_str() {
        Some("modelscope") => "huggingface",
        Some("huggingface") => "modelscope",
        _ => return,
    };
    let Some(rows) = receipt.get_mut("models").and_then(Value::as_array_mut) else {
        return;
    };
    if !rows.iter().any(|r| r["downloadable"] == false) {
        return;
    }

    // Only the package's inline, pinned Live objects. Never follow a manifest
    // path, probe the network or read a second cache to find alternatives.
    let file = resources.join("distribution-sources.json");
    if !fs::symlink_metadata(&file).is_ok_and(|m| m.is_file() && m.len() <= 2 * 1024 * 1024) {
        return;
    }
    let Some(manifest) = fs::read(file)
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
    else {
        return;
    };
    if manifest["schema"] != "OpenCC.distribution.sources/2" {
        return;
    }
    let Some(objects) = manifest["objects"].as_array() else {
        return;
    };
    let Ok(pins) = serde_json::from_str::<Vec<Value>>(request) else {
        return;
    };
    for row in rows.iter_mut().filter(|r| r["downloadable"] == false) {
        let Some(pin) = pins.iter().find(|p| p["modelId"] == row["modelId"]) else {
            continue;
        };
        if complete_on(pin, objects, other) {
            row["alternativeProvider"] = Value::from(other);
        }
    }
}

fn complete_on(pin: &Value, objects: &[Value], provider: &str) -> bool {
    let sidecars: &[Value] = match pin.get("sidecars") {
        Some(Value::Array(items)) => items,
        None => &[],
        _ => return false,
    };
    std::iter::once(pin).chain(sidecars).all(|asset| {
        let Some(sha) = asset["sha256"].as_str() else {
            return false;
        };
        if sha.len() != 64 || asset["bytes"].as_u64().unwrap_or(0) == 0 {
            return false;
        }
        let path = format!("objects/{sha}/payload");
        let mut matches = objects
            .iter()
            .filter(|obj| obj["source_id"] == "release" && obj["path"] == path);
        let Some(obj) = matches.next() else {
            return false;
        };
        matches.next().is_none()
            && obj["sha256"] == sha
            && obj["bytes"] == asset["bytes"]
            && obj["origins"].as_array().is_some_and(|origins| {
                origins.iter().any(|o| {
                    let (Some(rev), Some(url)) = (o["revision"].as_str(), o["url"].as_str()) else {
                        return false;
                    };
                    o["provider"] == provider
                        && rev.len() == 40
                        && rev.bytes().all(|b| b.is_ascii_hexdigit())
                        && match provider {
                            "huggingface" => {
                                url.starts_with("https://huggingface.co/")
                                    && url.contains(&format!("/resolve/{rev}/"))
                            }
                            "modelscope" => {
                                url.starts_with("https://modelscope.cn/api/v1/models/")
                                    && url.contains(&format!("?Revision={rev}&FilePath="))
                            }
                            _ => false,
                        }
                })
            })
    })
}

#[cfg(test)]
#[test]
fn provider_requires_all_pinned_objects() {
    use serde_json::json;
    let model = "nemotron-3.5-asr-streaming-0.6b";
    let published: Value = serde_json::from_str(include_str!("nemotron_resources.json")).unwrap();
    let mut pin = published["weights"].clone();
    pin["modelId"] = json!(model);
    pin["sidecars"] = published["sidecars"].clone();
    let request = json!([pin]).to_string();
    let mut rows: Vec<Value> = std::iter::once(&pin).chain(pin["sidecars"].as_array().unwrap())
        .map(|a| json!({"source_id":"release","path":format!("objects/{}/payload",a["sha256"].as_str().unwrap()),
            "bytes":a["bytes"],"sha256":a["sha256"],"origins":[{
                "provider":"huggingface","revision":published["revision"],
                "url":format!("https://huggingface.co/{}/resolve/{}/{}",published["repository"].as_str().unwrap(),
                    published["revision"].as_str().unwrap(),a["fileName"].as_str().unwrap())}]})).collect();
    let root = std::env::temp_dir().join(format!("live-coverage-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&root).unwrap();
    let manifest = root.join("distribution-sources.json");
    let check = |objects: &[Value], mode: &str, ready: bool| {
        fs::write(
            &manifest,
            json!({"schema":"OpenCC.distribution.sources/2","objects":objects}).to_string(),
        )
        .unwrap();
        let mut result = json!({"mode":mode,"sourceScope":"workspace-v1","kind":"liveModelResources",
            "models":[{"modelId":model,"downloadable":ready}]});
        annotate(&mut result, &root, &request);
        assert_eq!(result["models"][0]["downloadable"], ready);
        assert_eq!(result["mode"], mode);
        result["models"][0]["alternativeProvider"].clone()
    };
    assert_eq!(check(&rows, "modelscope", false), "huggingface");
    assert!(check(&rows, "auto", false).is_null());
    assert!(check(&rows, "modelscope", true).is_null());
    assert!(check(&rows[..3], "modelscope", false).is_null());
    rows[1]["bytes"] = json!(1);
    assert!(check(&rows, "modelscope", false).is_null());
    fs::remove_file(manifest).unwrap();
    fs::remove_dir(root).unwrap();
}
