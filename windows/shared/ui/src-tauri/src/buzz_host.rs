//! Parent-owned, authenticated local channel for the Buzz window.
use crate::bridge::HostBridge;
use serde_json::{json, Value};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpStream},
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

pub const MAX_FRAME: usize = 8 * 1024 * 1024;
const MAX_HELLO: usize = 32 * 1024;

fn lower_hex(value: &str, size: usize) -> bool {
    value.len() == size && value.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

pub fn read_launch() -> Option<Result<(Value, Arc<HostBridge>), String>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_none_or(|arg| arg != "--buzz-host") {
        return None;
    }
    let token = std::env::var("OPENCC_BUZZ_TOKEN").unwrap_or_default();
    // This is called before the asynchronous runtime or WebView starts.
    #[allow(unused_unsafe)]
    unsafe { std::env::remove_var("OPENCC_BUZZ_TOKEN"); }
    Some(connect(&args, &token))
}

fn connect(args: &[String], token: &str) -> Result<(Value, Arc<HostBridge>), String> {
    if args.len() != 4 || args[2] != "--buzz-session" || !lower_hex(&args[3], 32) || !lower_hex(token, 64) {
        return Err("Invalid Buzz launch parameters".into());
    }
    let port = args[1].parse::<u16>().ok().filter(|port| *port > 0).ok_or("Invalid Buzz port")?;
    let session = &args[3];
    let endpoint = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut stream = TcpStream::connect_timeout(&endpoint, Duration::from_secs(5))
        .map_err(|_| "Buzz did not accept the local connection")?;
    stream.set_read_timeout(Some(Duration::from_secs(10))).map_err(|e| e.to_string())?;
    stream.set_write_timeout(Some(Duration::from_secs(10))).map_err(|e| e.to_string())?;
    let greeting = json!({"protocolVersion":1,"kind":"buzz-connect","sessionId":session,"token":token});
    writeln!(stream, "{greeting}").map_err(|_| "Cannot send the Buzz handshake")?;
    let mut reader = BufReader::new(stream.try_clone().map_err(|e| e.to_string())?);
    let mut raw = Vec::new();
    (&mut reader).take((MAX_HELLO + 1) as u64).read_until(b'\n', &mut raw)
        .map_err(|_| "Cannot read the Buzz handshake")?;
    if raw.len() > MAX_HELLO || raw.last() != Some(&b'\n') {
        return Err("Invalid Buzz greeting size".into());
    }
    let hello: Value = serde_json::from_slice(&raw).map_err(|_| "Invalid Buzz greeting")?;
    let context = &hello["context"];
    if hello["protocolVersion"] != 1 || hello["kind"] != "hello" || hello["sessionId"] != *session
        || context["source"] != "Buzz" || context["sessionId"] != *session
    {
        return Err("Buzz session mismatch".into());
    }
    let media = &context["media"];
    if !media.is_null() {
        if media["mode"] != "file" { return Err("Invalid Buzz media mode".into()); }
        resolve_media(media["filePath"].as_str().unwrap_or_default())?;
    }
    let locale = context["locale"].as_str().filter(|value| value.len() <= 48).unwrap_or("en");
    let context = json!({"source":"Buzz","sessionId":session,"media":media,
        "presentation":{"resolution":"native-culture","source":"buzz","uiLocale":locale}});
    stream.set_read_timeout(None).map_err(|e| e.to_string())?;
    // The duplicated Winsock read handle retains its own handshake timeout.
    reader.get_ref().set_read_timeout(None).map_err(|e| e.to_string())?;
    let bridge = HostBridge::from_tcp_stream(stream, reader, session.clone());
    Ok((context, bridge))
}

pub fn resolve_media(path: &str) -> Result<PathBuf, String> {
    if path.len() > 32768 || path.contains('\0') { return Err("Invalid Buzz media path".into()); }
    let path = Path::new(path);
    if !path.is_absolute() || !path.is_file() { return Err("Buzz media is not an absolute local file".into()); }
    fs::canonicalize(path).map_err(|_| "Buzz media cannot be resolved".into())
}

pub fn validate_request(context: &Value, action: &str, payload: &Value, operation: Option<&str>) -> Result<(), String> {
    let valid_id = |id: &str| !id.is_empty() && id.len() <= 128
        && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    match action {
        "snapshot" => Ok(()),
        "query-apply" if payload["sourceSessionId"] == context["sessionId"]
            && payload["targetOperationId"].as_str().is_some_and(valid_id) => Ok(()),
        "select-buzz-media" if operation.is_some_and(valid_id) => {
            resolve_media(payload["path"].as_str().unwrap_or_default()).map(|_| ())
        }
        "apply" if operation.is_some_and(valid_id)
            && payload["target"] == "new-document"
            && payload.get("automatic").is_none()
            && payload["sourceMediaPath"] == context["media"]["filePath"]
            && payload["sourceMediaPath"].as_str().is_some()
            && payload["transcript"]["inputIdentity"]["sourceSessionId"] == context["sessionId"]
            && payload["transcript"]["segments"].as_array().is_some_and(|rows| !rows.is_empty())
            && payload["resultDigest"].as_str().is_some_and(|digest| lower_hex(digest, 64)) => Ok(()),
        _ => Err("Buzz only supports selecting media and explicitly saving a new history entry".into()),
    }
}

pub fn checked_snapshot(context: &Value, value: &Value, selected: Option<&str>) -> Result<Option<String>, String> {
    if value["sourceSessionId"] != context["sessionId"] || !value["documentId"].as_str().is_some_and(|v| !v.is_empty())
        || !value["documentRevision"].as_str().is_some_and(|v| !v.is_empty()) {
        return Err("Invalid Buzz snapshot identity".into());
    }
    let media = &value["visible"]["media"];
    let expected = selected.or_else(|| context["media"]["filePath"].as_str());
    if let Some(expected) = expected {
        let path = media["filePath"].as_str().filter(|_| media["mode"] == "file").ok_or("Buzz media reply is missing")?;
        if resolve_media(path)? != resolve_media(expected)? { return Err("Buzz media changed".into()); }
        Ok(Some(path.to_owned()))
    } else if media.is_null() {
        Ok(None)
    } else {
        Err("Buzz media has not been selected".into())
    }
}

pub fn manual_capabilities() -> Value {
    json!({"createNewDocument":true,"safeAutoApply":false,"safeAutoTranslate":false})
}
