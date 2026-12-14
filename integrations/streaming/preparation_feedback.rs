// Forward the original resource activity, not file paths, asset IDs or errors.
// Byte counts describe this file. Summing earlier files would include cache
// hits as network traffic, and turn a per-file retry into false progress.
use serde_json::{json, Value};

pub(crate) fn activity(operation: &str, model: &str, stage: &str, a: &Value) -> Value {
    let transfer = &a["download"];
    json!({
        "operation": operation,
        "modelId": model,
        "stage": stage,
        "phase": a["phase"],
        "status": a["status"],
        "fileIndex": a["fileIndex"],
        "fileCount": a["fileCount"],
        "bytesDone": a["bytesDone"],
        "bytesTotal": a["bytesTotal"],
        "download": {
            "provider":transfer["provider"],
            "previousProvider":transfer["previousProvider"],
            "state":transfer["state"],
            "rateBytesPerSecond":transfer["rateBytesPerSecond"]
        }
    })
}
