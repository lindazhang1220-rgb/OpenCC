use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{collections::HashMap,fs,path::{Path,PathBuf},sync::Mutex};

#[derive(Clone)]
struct Intent { operation:String,host:String,session:String,document:String,revision:String,path:PathBuf,digest:Vec<u8> }
struct Data { source:Option<Value>,prepares:HashMap<String,Intent> }
pub struct SourceState(Mutex<Data>);

fn text<'a>(value:&'a Value,key:&str)->Result<&'a str,String>{
 value.get(key).and_then(Value::as_str).filter(|s|!s.is_empty()&&s.len()<=32768&&!s.contains('\0')).ok_or_else(||format!("Missing or invalid media {key}"))
}
fn operation(value:&str)->bool{
 (value.len()==32&&value.bytes().all(|c|c.is_ascii_hexdigit()))||
 (value.len()==36&&value.bytes().enumerate().all(|(i,c)|if [8,13,18,23].contains(&i){c==b'-'}else{c.is_ascii_hexdigit()}))
}
fn canonical(value:&str)->Result<PathBuf,String>{
 let p=Path::new(value);if !p.is_absolute()||!p.is_file(){return Err("Selected input media is unavailable".into());}
 fs::canonicalize(p).map_err(|_|"Selected input media cannot be resolved".into())
}
fn snapshot(value:&Value,intent:&Intent,document:&str,revision:&str,path:&Path)->Result<(),String>{
 if text(value,"sourceSessionId")?!=intent.session||text(value,"documentId")?!=document||text(value,"documentRevision")?!=revision{return Err("Source document or session changed during media preparation".into());}
 if value.pointer("/visible/media/mode").and_then(Value::as_str)!=Some("file")||canonical(value.pointer("/visible/media/filePath").and_then(Value::as_str).ok_or("Media snapshot is incomplete")?)?!=path{return Err("Source media changed during preparation".into());}
 Ok(())
}

impl SourceState {
 pub fn new(source:Option<Value>)->Self{Self(Mutex::new(Data{source,prepares:HashMap::new()}))}
 pub fn snapshot(&self)->Option<Value>{self.0.lock().ok().and_then(|s|s.source.clone())}

 pub fn desktop_context() -> Value {
  json!({"source":"Standalone", "sessionId":uuid::Uuid::new_v4().simple().to_string(), "media":null})
 }

 pub fn desktop_snapshot(&self) -> Option<Value> {
  let source = self.snapshot().filter(|source| source["source"] == "Standalone")?;
  Some(json!({"status":"ok", "payload":{
   "sourceSessionId":source["sessionId"], "documentId":source["sessionId"],
   "documentRevision":"standalone", "capabilities":{},
   "visible":{"media":source["media"],"subtitles":[]}
  }}))
 }

 pub fn bind_desktop_media(&self, path: &str) -> Result<(), String> {
  let mut data = self.0.lock().map_err(|_| "Source context is unavailable")?;
  if let Some(source) = data.source.as_mut().filter(|source| source["source"] == "Standalone") {
   canonical(path)?;
   source["media"] = json!({"mode":"file","filePath":path});
  }
  Ok(())
 }

 pub fn matches_desktop_media(&self, path: &str, session: Option<&str>) -> bool {
  self.snapshot().is_some_and(|source| {
   source.pointer("/media/filePath").and_then(Value::as_str) == Some(path)
    && session.is_none_or(|id| source["sessionId"] == id)
  })
 }

 pub fn verify_digest(&self,observed:&Value,key:&str)->Result<(),String>{
  let data=self.0.lock().map_err(|_|"Source context is unavailable")?;
  if let Some(source)=&data.source{if source["source"]=="Subtitle Edit"{if let Some(expected)=source.pointer("/media/sha256").and_then(Value::as_str){
   if observed.get(key).and_then(Value::as_str).is_none_or(|actual|!actual.eq_ignore_ascii_case(expected)){return Err("Prepared source media differs from the associated input".into());}
  }}}
  Ok(())
 }

 fn authorize(&self,action:&str,payload:&Value,op:Option<&str>)->Result<Option<(Intent,bool)>,String>{
  let host=match action{"prepare-current-media"|"query-current-media"=>"Subtitle Edit","select-input-media"|"query-input-media"=>"AutoSubs",_=>return Ok(None)};
  let op=op.filter(|s|operation(s)).ok_or("Media operation identity is missing")?;
  let mut data=self.0.lock().map_err(|_|"Source context is unavailable")?;
  let source=data.source.as_ref().ok_or("Source context is unavailable")?;
  if source["source"]!=host{return Err("Input media action does not belong to this source host".into());}
  let session=text(source,"sessionId")?.to_owned();
  if matches!(action,"query-current-media"|"query-input-media"){
   let target=text(payload,"targetOperationId")?;
   let intent=data.prepares.get(target).ok_or("Media preparation is not known to this source session")?;
   if intent.host!=host||text(payload,"sourceSessionId")?!=session||intent.session!=session||text(payload,"documentId")?!=intent.document||text(payload,"documentRevision")?!=intent.revision{return Err("Media query source identity differs".into());}
   return Ok(Some((intent.clone(),true)));
  }
  let path=canonical(text(payload,"path")?)?;
  let document=text(payload,"documentId")?.to_owned();let revision=text(payload,"documentRevision")?.to_owned();
  if let Some(tool)=payload.get("mediaTool"){
   if tool["schema"]!="OpenCC.MediaToolLease/1"||text(tool,"sourceSessionId")?!=session||text(tool,"operationId")?!=op||text(tool,"leaseId")?.is_empty(){return Err("Media tool lease is not bound to this preparation".into());}
  }
  let digest=Sha256::digest(serde_json::to_vec(payload).map_err(|_|"Invalid media preparation request")?).to_vec();
  if let Some(prior)=data.prepares.get(op){
   if prior.session!=session||prior.document!=document||prior.revision!=revision||prior.path!=path||prior.digest!=digest{return Err("A media operation cannot change its original request".into());}
   return Ok(Some((prior.clone(),false)));
  }
  let intent=Intent{operation:op.into(),host:host.into(),session,document,revision,path,digest};data.prepares.insert(op.into(),intent.clone());Ok(Some((intent,false)))
 }

 fn ready(reply:&Value,query:bool)->Result<Option<Value>,String>{
  if reply["status"]!="ok"{return Ok(None);}
  let payload=reply.get("payload").ok_or("Media reply has no payload")?;
  if query{
   if payload["status"]!="ready"{return Ok(None);}
   if payload["found"]!=true{return Err("Media query cannot establish the original operation".into());}
   return payload.get("receipt").filter(|v|v.is_object()).cloned().map(Some).ok_or("Media query has no ready receipt".into());
  }
  if payload["status"]!="ready"{return Ok(None);}
  Ok(Some(payload.clone()))
 }

 fn commit(&self,intent:&Intent,receipt:&Value,fresh:&Value)->Result<(),String>{
  let expected_schema=if intent.host=="Subtitle Edit"{"OpenCC.SE.CurrentMediaReady/1"}else{"OpenCC.AutoSubs.InputMediaReady/1"};
  if receipt["schema"]!=expected_schema||receipt["status"]!="ready"||receipt["ready"]!=true||receipt["reusedCurrentMedia"].as_bool().is_none()||text(receipt,"operationId")?!=intent.operation||text(receipt,"sourceSessionId")?!=intent.session{return Err("Media ready receipt is not bound to the requested operation".into());}
  let doc=text(receipt,"afterDocumentId")?;let revision=text(receipt,"afterRevision")?;
  let input=receipt.get("inputMedia").ok_or("Media ready identity is missing")?;
  let hash=if intent.host=="Subtitle Edit"{let value=text(input,"sha256")?;if value.len()!=64||!value.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Media ready digest is invalid".into());}Some(value.to_ascii_lowercase())}else{None};
  let path=canonical(text(input,"filePath")?)?;if path!=intent.path{return Err("Host associated different input media".into());}
  let ready=receipt.get("snapshot").ok_or("Media ready snapshot is missing")?;snapshot(ready,intent,doc,revision,&path)?;
  if intent.host=="AutoSubs"{
   if receipt["nativeProjectCommitted"]!=true{return Err("Native media project was not confirmed".into());}
   match receipt["projectKind"].as_str(){
    Some("empty")=>if ready.pointer("/visible/filename").is_none_or(|v|!v.is_null())||ready.pointer("/visible/subtitles").and_then(Value::as_array).is_none_or(|v|!v.is_empty()){return Err("Native empty project differs".into());},
    Some("saved")=>if ready.pointer("/visible/filename").and_then(Value::as_str)!=Some(doc){return Err("Native saved project differs".into());},
    _=>return Err("Native media project kind is unavailable".into())
   }
  }
  if fresh["status"]!="ok"{return Err("Cannot confirm source after media preparation".into());}
  snapshot(fresh.get("payload").ok_or("Fresh media snapshot is missing")?,intent,doc,revision,&path)?;
  let ready_path=ready.pointer("/visible/media/filePath").and_then(Value::as_str).ok_or("Media ready path is missing")?;
  let mut data=self.0.lock().map_err(|_|"Source context is unavailable")?;
  let source=data.source.as_mut().ok_or("Source context is unavailable")?;
  if source["source"]!=intent.host||text(source,"sessionId")?!=intent.session{return Err("Source session changed before media synchronization".into());}
  if source.get("media").is_none_or(Value::is_null){source["media"]=json!({});}
  if !source["media"].is_object(){return Err("Source media context is invalid".into());}
  // Only this authenticated and twice-verified branch changes the SE binding.
  source["media"]["mode"]=json!("file");source["media"]["filePath"]=json!(ready_path);
  if let Some(hash)=hash{source["media"]["sha256"]=json!(hash);}else{source["media"].as_object_mut().unwrap().remove("sha256");}
  Ok(())
 }

 pub fn request(&self,action:String,payload:Value,op:Option<String>,mut send:impl FnMut(String,Value,Option<String>)->Result<Value,String>)->Result<Value,String>{
  if let Some(context)=self.snapshot().filter(|value|value["source"]=="Buzz"){
   crate::buzz_host::validate_request(&context,&action,&payload,op.as_deref())?;
   let selected=if action=="select-buzz-media"{payload["path"].as_str().map(str::to_owned)}else{None};
   let mut reply=send(action.clone(),payload,op)?;
   if reply["status"]=="ok"&&matches!(action.as_str(),"snapshot"|"select-buzz-media"){
    let path=crate::buzz_host::checked_snapshot(&context,&reply["payload"],selected.as_deref())?;
    reply["payload"]["capabilities"]=crate::buzz_host::manual_capabilities();
    if selected.is_some(){
     let mut data=self.0.lock().map_err(|_|"Buzz source context is unavailable")?;
     let source=data.source.as_mut().ok_or("Buzz source context is unavailable")?;
     source["media"]=json!({"mode":"file","filePath":path});
    }
   }
   return Ok(reply);
  }
  let intent=self.authorize(&action,&payload,op.as_deref())?;
  let reply=send(action,payload,op)?;
  if let Some((intent,query))=intent{if let Some(receipt)=Self::ready(&reply,query)?{
   // Never trust an historical ready receipt as a current snapshot.
   let fresh=send("snapshot".into(),json!({}),None)?;self.commit(&intent,&receipt,&fresh)?;
  }}
  Ok(reply)
 }
}

#[cfg(test)]
mod tests {
 use super::*;
 use std::sync::atomic::{AtomicU64,Ordering};
 static NEXT:AtomicU64=AtomicU64::new(1);
 const OP:&str="11111111111111111111111111111111";const QUERY:&str="22222222222222222222222222222222";
 fn fixture()->(SourceState,PathBuf,Value,Value,Value){
  let path=std::env::temp_dir().join(format!("opencc-current-media-{}-{}.wav",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));fs::write(&path,b"source-only fixture").unwrap();
  let state=SourceState::new(Some(json!({"source":"Subtitle Edit","sessionId":"session","sourceName":"kept","media":{"mode":"file","filePath":"original"}})));
  let request=json!({"path":path,"documentId":"before","documentRevision":"r0"});
  let snap=json!({"sourceSessionId":"session","documentId":"after","documentRevision":"r1","visible":{"media":{"mode":"file","filePath":path}}});
  let ready=json!({"status":"ok","payload":{"schema":"OpenCC.SE.CurrentMediaReady/1","operationId":OP,"status":"ready","ready":true,"reusedCurrentMedia":false,"sourceSessionId":"session","afterDocumentId":"after","afterRevision":"r1","inputMedia":{"filePath":path,"sha256":"a".repeat(64)},"snapshot":snap}});
  (state,path,request,ready,json!({"status":"ok","payload":snap}))
 }
 #[test] fn authenticated_ready_and_fresh_snapshot_are_both_required(){
  let (state,path,request,ready,fresh)=fixture();let mut calls=0;
  state.request("prepare-current-media".into(),request,Some(OP.into()),|action,_,_|{calls+=1;Ok(if action=="snapshot"{fresh.clone()}else{ready.clone()})}).unwrap();
  let source=state.snapshot().unwrap();assert_eq!(source["media"]["filePath"],json!(path));assert_eq!(source["sourceName"],"kept");assert_eq!(source["sessionId"],"session");assert_eq!(calls,2);fs::remove_file(path).unwrap();
 }
 #[test] fn malformed_or_changed_ready_never_updates_context(){
  for field in ["schema","operationId","sourceSessionId","afterDocumentId","afterRevision","sha256","fresh-revision","fresh-session"]{
   let (state,path,request,mut ready,mut fresh)=fixture();match field{
    "sha256"=>ready["payload"]["inputMedia"]["sha256"]=json!("bad"),
    "fresh-revision"=>fresh["payload"]["documentRevision"]=json!("changed"),
    "fresh-session"=>fresh["payload"]["sourceSessionId"]=json!("other"),
    key=>ready["payload"][key]=json!("other")
   }
   assert!(state.request("prepare-current-media".into(),request,Some(OP.into()),|action,_,_|Ok(if action=="snapshot"{fresh.clone()}else{ready.clone()})).is_err(),"{field}");
   assert_eq!(state.snapshot().unwrap()["media"]["filePath"],"original");fs::remove_file(path).unwrap();
  }
 }
 #[test] fn initially_missing_media_can_only_be_bound_after_ready(){
  let (state,path,request,ready,fresh)=fixture();state.0.lock().unwrap().source.as_mut().unwrap()["media"]=Value::Null;
  state.request("prepare-current-media".into(),request,Some(OP.into()),|action,_,_|Ok(if action=="snapshot"{fresh.clone()}else{ready.clone()})).unwrap();
  assert_eq!(state.snapshot().unwrap()["media"]["mode"],"file");fs::remove_file(path).unwrap();
 }
 #[test] fn historical_query_ready_requires_fresh_revalidation(){
  let (state,path,request,ready,mut fresh)=fixture();
  state.request("prepare-current-media".into(),request,Some(OP.into()),|_,_,_|Ok(json!({"status":"unknown","payload":{"ready":false}}))).unwrap();
  let query=json!({"targetOperationId":OP,"sourceSessionId":"session","documentId":"before","documentRevision":"r0"});
  fresh["payload"]["documentRevision"]=json!("user-edited");
  assert!(state.request("query-current-media".into(),query,Some(QUERY.into()),|action,_,_|Ok(if action=="snapshot"{fresh.clone()}else{json!({"status":"ok","payload":{"found":true,"status":"ready","receipt":ready["payload"]}})})).is_err());
  assert_eq!(state.snapshot().unwrap()["media"]["filePath"],"original");fs::remove_file(path).unwrap();
 }
 #[test] fn autosubs_and_reused_operation_are_not_opened(){
  let (state,path,request,_,_)=fixture();state.request("prepare-current-media".into(),request.clone(),Some(OP.into()),|_,_,_|Ok(json!({"status":"unknown"}))).unwrap();
  let mut other=request;other["documentRevision"]=json!("other");assert!(state.request("prepare-current-media".into(),other,Some(OP.into()),|_,_,_|panic!("must reject before host")).is_err());
  let auto=SourceState::new(Some(json!({"source":"AutoSubs","sessionId":"session"})));assert!(auto.request("prepare-current-media".into(),json!({}),Some(OP.into()),|_,_,_|panic!("must not open AutoSubs")).is_err());
  assert_eq!(auto.request("snapshot".into(),json!({}),None,|_,_,_|Ok(json!({"status":"ok"}))).unwrap()["status"],"ok");fs::remove_file(path).unwrap();
 }
 #[test] fn retained_association_hash_is_checked_without_new_body_reads(){
  let state=SourceState::new(Some(json!({"source":"Subtitle Edit","media":{"sha256":"a".repeat(64)}})));
  assert!(state.verify_digest(&json!({"sourceSha256":"A".repeat(64)}),"sourceSha256").is_ok());
  assert!(state.verify_digest(&json!({"sourceSha256":"b".repeat(64)}),"sourceSha256").is_err());
  assert!(state.verify_digest(&json!({}),"normalizedSha256").is_err());
  let legacy=SourceState::new(Some(json!({"source":"Subtitle Edit","media":{"filePath":"original"}})));assert!(legacy.verify_digest(&json!({}),"sourceSha256").is_ok());
  let auto=SourceState::new(Some(json!({"source":"AutoSubs","media":{"sha256":"a".repeat(64)}})));assert!(auto.verify_digest(&json!({}),"sourceSha256").is_ok());
 }
 #[test] fn autosubs_requires_its_own_native_project_ready_and_fresh_snapshot(){
  let (state,path,request,mut ready,mut fresh)=fixture();state.0.lock().unwrap().source.as_mut().unwrap()["source"]=json!("AutoSubs");
  ready["payload"]["schema"]=json!("OpenCC.AutoSubs.InputMediaReady/1");ready["payload"]["nativeProjectCommitted"]=json!(true);ready["payload"]["projectKind"]=json!("empty");ready["payload"]["snapshot"]["visible"]["filename"]=Value::Null;ready["payload"]["snapshot"]["visible"]["subtitles"]=json!([]);fresh["payload"]=ready["payload"]["snapshot"].clone();
  assert!(state.request("prepare-current-media".into(),request.clone(),Some(OP.into()),|_,_,_|panic!("SE action cannot reach AutoSubs")).is_err());
  state.request("select-input-media".into(),request,Some(OP.into()),|action,_,_|Ok(if action=="snapshot"{fresh.clone()}else{ready.clone()})).unwrap();
  let source=state.snapshot().unwrap();assert_eq!(source["source"],"AutoSubs");assert_eq!(source["media"]["filePath"],json!(path));assert!(source["media"].get("sha256").is_none());fs::remove_file(path).unwrap();
 }
}
