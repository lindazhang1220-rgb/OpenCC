use serde_json::Value;
use std::{fs, io::Write, path::Path, sync::atomic::{AtomicUsize, Ordering}};

static WRITTEN: AtomicUsize = AtomicUsize::new(0);
const KEYS: &[&str] = &["schema","phase","origin","capturedUtc","requestId","operationId","expectedSourceSession","source","documentId","documentRevision","sourceSessionId","revisionDiagnostics","snapshotId","documentGeneration","metadataRevision","mediaPath","fields","detailsTruncated","name","kind","sha256","count","textLength","present","type","value","redacted","length","latest","status","statusType","checks","snapshotStatusOk","documentIdEqual","documentRevisionEqual","nonNullSessionEqual","reason"];

fn safe_value(value:&Value,key:&str,depth:usize)->bool {
    if depth>12 {return false;}
    match value {
        Value::Null|Value::Bool(_)|Value::Number(_)=>true,
        Value::Array(items)=>items.len()<=256&&items.iter().all(|v|safe_value(v,key,depth+1)),
        Value::Object(items)=>items.len()<=40&&items.iter().all(|(k,v)|KEYS.contains(&k.as_str())&&safe_value(v,k,depth+1)),
        Value::String(text)=>match key {
            "schema"=>matches!(text.as_str(),"OpenCC.SE.SourceGuardObservation/1"|"OpenCC.SE.RevisionDiagnostics/1"),
            "phase"=>matches!(text.as_str(),"snapshot"|"generated-source"|"first-fill"),
            "origin"=>matches!(text.as_str(),"initial"|"focus"),
            "reason"=>matches!(text.as_str(),"matched"|"snapshot-status-not-ok"|"document-id-differs"|"document-revision-differs"|"non-null-session-differs"),
            "type"|"kind"|"statusType"=>matches!(text.as_str(),"null"|"undefined"|"string"|"number"|"boolean"|"object"|"array"|"true"|"false"),
            "sha256"=>text.len()==64&&text.bytes().all(|c|c.is_ascii_hexdigit()),
            "capturedUtc"=>text.len()<=32&&text.bytes().all(|c|c.is_ascii_digit()||b"-:.TZ".contains(&c)),
            "name"=>text.len()<=160&&text.bytes().all(|c|c.is_ascii_alphanumeric()||b"_.[]".contains(&c)),
            "status"=>text.len()<=40&&text.bytes().all(|c|c.is_ascii_lowercase()||c.is_ascii_digit()||b"_-".contains(&c)),
            "value"|"requestId"|"operationId"|"snapshotId"|"sourceSessionId"|"documentId"|"documentRevision"|"metadataRevision"=>!text.is_empty()&&text.len()<=256&&text.bytes().all(|c|c.is_ascii_alphanumeric()||b":._-".contains(&c)),
            _=>false,
        },
    }
}

pub fn write(root:&Path,stage:&str,record:Value)->Result<(),String>{
    if !root.is_absolute()||stage!="source-guard"||record["schema"]!="OpenCC.SE.SourceGuardObservation/1"||!matches!(record["phase"].as_str(),Some("snapshot"|"generated-source"|"first-fill"))||!safe_value(&record,"",0){return Err("Invalid source guard observation".into());}
    let bytes=serde_json::to_vec(&record).map_err(|e|e.to_string())?;
    if bytes.len()>262144{return Err("Source guard observation too large".into());}
    if WRITTEN.fetch_update(Ordering::Relaxed,Ordering::Relaxed,|n|if n<128{Some(n+1)}else{None}).is_err(){return Ok(());}
    let folder=root.join("source-guards");fs::create_dir_all(&folder).map_err(|e|e.to_string())?;
    let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();
    let mut file=fs::OpenOptions::new().write(true).create_new(true).open(folder.join(format!("{}-{now}.json",std::process::id()))).map_err(|e|e.to_string())?;
    file.write_all(&bytes).map_err(|e|e.to_string())?;file.flush().map_err(|e|e.to_string())
}
