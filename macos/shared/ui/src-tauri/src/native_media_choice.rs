use serde_json::{json,Value};
use std::{sync::Arc,thread,time::Duration};

fn text<'a>(value:&'a Value,key:&str)->Result<&'a str,String>{value.get(key).and_then(Value::as_str).filter(|v|!v.is_empty()).ok_or_else(||format!("Native media choice missing {key}"))}
pub fn choose(bridge:Arc<crate::bridge::HostBridge>,operation:String,title:String)->Result<Value,String>{
    if !(operation.len()==32&&operation.bytes().all(|c|c.is_ascii_hexdigit())||operation.len()==36&&operation.bytes().enumerate().all(|(i,c)|if matches!(i,8|13|18|23){c==b'-'}else{c.is_ascii_hexdigit()})){return Err("Invalid native media choice operation".into());}
    let initial=bridge.request("snapshot".into(),json!({}),None)?;
    if initial["status"]!="ok"{return Err("Native source snapshot is not ready".into());}
    let source=initial.get("payload").ok_or("Native source snapshot is missing")?;
    let document=text(source,"documentId")?.to_owned();let revision=text(source,"documentRevision")?.to_owned();let session=text(source,"sourceSessionId")?.to_owned();
    let mut reply=bridge.request("begin-native-media-choice".into(),json!({"title":title,"documentId":document,"documentRevision":revision}),Some(operation.clone()))?;
    loop{
        if reply["status"]!="ok"{return Err(reply.pointer("/payload/error").and_then(Value::as_str).unwrap_or("Native file choice failed").into());}
        let selected=reply.get("payload").ok_or("Native choice reply is missing")?;
        if selected["schema"]!="OpenCC.AutoSubs.NativeMediaChoice/1"||selected["operationId"]!=operation||selected["sourceSessionId"]!=session{return Err("Native choice identity differs".into());}
        match text(selected,"status")?{
            "selected"=>{
                let path=text(selected,"path")?;let file=std::path::Path::new(path);
                if selected["nativeDialogAuthorized"]!=true||path.contains('\0')||!file.is_absolute()||!file.is_file(){return Err("Original native dialog did not select an available file".into());}
                return Ok(json!({"status":"selected","path":path,"nativeChoiceOperationId":operation}));
            },
            "cancelled"=>return Ok(json!({"status":"cancelled"})),
            "pending"=>{},
            _=>return Err(selected.get("error").and_then(Value::as_str).unwrap_or("Native file choice was not completed").into())
        }
        // User time in the one original picker is outside processing time. Each
        // real authenticated message retains its original transport budget.
        thread::sleep(Duration::from_millis(150));
        reply=bridge.request("query-native-media-choice".into(),json!({"targetOperationId":operation,"sourceSessionId":session,"documentId":document,"documentRevision":revision}),Some(operation.clone()))?;
    }
}
