use std::{fs::File, io::{BufRead,BufReader,Read,Write}, os::windows::io::FromRawHandle,
    sync::{Arc,Mutex,mpsc}, sync::atomic::{AtomicU64,Ordering}, thread, time::Duration};
use serde_json::{json,Value};
const MAX_FRAME:usize=16*1024*1024;

pub struct HostBridge {
    session:String,
    writer:Mutex<Box<dyn Write + Send>>,
    is_buzz:bool,
    requests:Mutex<()>,
    pending:Mutex<Option<(String,mpsc::SyncSender<Result<Value,String>>)>>,
    sequence:AtomicU64,
    closed:Mutex<bool>,
    on_close:Mutex<Option<Box<dyn Fn()+Send+Sync>>>,
}

impl HostBridge {
    /// Owns handles inherited only by this child. Caller validates they are pipes.
    pub unsafe fn from_handles(read:usize,write:usize,session:String)->Arc<Self>{
        let reader=unsafe{File::from_raw_handle(read as _)};
        let writer=unsafe{File::from_raw_handle(write as _)};
        let bridge=Arc::new(Self{session,writer:Mutex::new(Box::new(writer)),is_buzz:false,requests:Mutex::new(()),pending:Mutex::new(None),sequence:AtomicU64::new(1),closed:Mutex::new(false),on_close:Mutex::new(None)});
        let receiver=Arc::clone(&bridge);thread::spawn(move||receiver.read_loop(BufReader::new(reader)));bridge
    }
    pub fn on_close(&self,callback:Box<dyn Fn()+Send+Sync>){
        let closed=self.closed.lock().map(|v|*v).unwrap_or(true);
        if closed{callback();return;}
        if let Ok(mut slot)=self.on_close.lock(){*slot=Some(callback);}
        if self.closed.lock().map(|v|*v).unwrap_or(true){if let Ok(mut slot)=self.on_close.lock(){if let Some(cb)=slot.take(){cb();}}}
    }
    fn fail(&self,message:&str){
        if self.is_buzz { eprintln!("OpenCC Buzz channel closed: {message}"); }
        if let Ok(mut closed)=self.closed.lock(){*closed=true;}
        if let Ok(mut slot)=self.pending.lock(){if let Some((_,sender))=slot.take(){let _=sender.send(Err(message.into()));}}
        if let Ok(mut slot)=self.on_close.lock(){if let Some(cb)=slot.take(){cb();}}
    }
    pub fn from_tcp_stream(stream:std::net::TcpStream,reader:BufReader<std::net::TcpStream>,session:String)->Arc<Self>{
        let bridge=Arc::new(Self{session,writer:Mutex::new(Box::new(stream)),is_buzz:true,requests:Mutex::new(()),pending:Mutex::new(None),
            sequence:AtomicU64::new(1),closed:Mutex::new(false),on_close:Mutex::new(None)});
        let receiver=Arc::clone(&bridge);
        thread::spawn(move||receiver.read_loop(reader));
        bridge
    }
    fn frame_limit(&self)->usize {
        if self.is_buzz {crate::buzz_host::MAX_FRAME} else {MAX_FRAME}
    }
    fn read_loop(&self,mut reader:impl BufRead){
        let max_frame=self.frame_limit();
        loop {
            let mut frame=Vec::new();
            match (&mut reader).take((max_frame+1) as u64).read_until(b'\n',&mut frame){
                Ok(0)=>{self.fail("host disconnected");return;},
                Ok(_)=>{},Err(error)=>{
                    if self.is_buzz {
                        eprintln!("OpenCC Buzz read error: {:?}, OS code {:?}",error.kind(),error.raw_os_error());
                    }
                    self.fail("host channel read failed");return;
                }
            }
            if frame.len()>max_frame||frame.last()!=Some(&b'\n'){self.fail("invalid host frame length");return;}
            let value:Value=match serde_json::from_slice(&frame){Ok(v)=>v,Err(_)=>{self.fail("invalid host JSON");return;}};
            if value.get("protocolVersion").and_then(Value::as_u64)!=Some(1)||value.get("kind").and_then(Value::as_str)!=Some("response")||
               value.get("sessionId").and_then(Value::as_str)!=Some(self.session.as_str()){
                self.fail("host response identity mismatch");return;
            }
            let id=match value.get("messageId").and_then(Value::as_str){Some(v)=>v,None=>{self.fail("host response lacks identity");return;}};
            let pending=match self.pending.lock(){Ok(mut slot)=>{
                if slot.as_ref().is_none_or(|(expected,_)|expected!=id){None}else{slot.take()}
            },Err(_)=>None};
            match pending {Some((_,sender))=>{let _=sender.send(Ok(value));},None=>{self.fail("unexpected host response");return;}}
        }
    }
    pub fn request(&self,action:String,payload:Value,operation:Option<String>)->Result<Value,String>{
        if !self.is_buzz && action=="select-buzz-media"{return Err("Unsupported host action".into());}
        if self.is_buzz && !matches!(action.as_str(),"snapshot"|"apply"|"query-apply"|"select-buzz-media"){
            return Err("Unsupported Buzz host action".into());
        }
        if !matches!(action.as_str(),"select-buzz-media"|"snapshot"|"apply"|"undo"|"query-apply"|"media-tool-probe"|"prepare-current-media"|"query-current-media"|"select-input-media"|"query-input-media"|"begin-native-media-choice"|"query-native-media-choice"){return Err("unsupported host action".into());}
        if matches!(action.as_str(),"select-buzz-media"|"apply"|"undo"|"prepare-current-media"|"query-current-media"|"select-input-media"|"query-input-media"|"begin-native-media-choice"|"query-native-media-choice")&&operation.as_ref().is_none_or(String::is_empty){return Err("missing operation identity".into());}
        // A focus-triggered snapshot and a user action can arrive together.
        // Keep the existing single request on the wire without rejecting the action.
        let _request=self.requests.lock().map_err(|_|"host channel request lock failed")?;
        if *self.closed.lock().map_err(|_|"host channel state failed")?{return Err("host disconnected".into());}
        let id=format!("m{}",self.sequence.fetch_add(1,Ordering::Relaxed));
        let mut frame=json!({"protocolVersion":1,"kind":"request","sessionId":self.session,"messageId":id,"action":action,"payload":payload});
        if let Some(op)=operation{frame["operationId"]=Value::String(op);}
        let mut encoded=serde_json::to_vec(&frame).map_err(|_|"invalid host request")?;encoded.push(b'\n');
        if encoded.len()>self.frame_limit(){return Err("host request too large".into());}
        let (sender,receiver)=mpsc::sync_channel(1);
        {
            let mut slot=self.pending.lock().map_err(|_|"host channel state failed")?;
            if slot.is_some(){return Err("another host request is active".into());}
            *slot=Some((id.clone(),sender));
        }
        let written=self.writer.lock().map_err(|_|"host channel write lock failed")?.write_all(&encoded);
        if written.is_err(){self.fail("host channel write failed");return Err("host channel write failed".into());}
        match receiver.recv_timeout(Duration::from_secs(30)){
            Ok(result)=>result,
            Err(_)=>{if let Ok(mut slot)=self.pending.lock(){slot.take();}Err("host response timeout; application status unknown".into())}
        }
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use std::ffi::c_void;
    #[link(name="kernel32")]
    unsafe extern "system" {fn CreatePipe(read:*mut *mut c_void,write:*mut *mut c_void,attributes:*mut c_void,size:u32)->i32;}
    #[test]fn private_pipe_round_trip_and_identity(){
        let(mut host_read,mut child_write,mut child_read,mut host_write)=(std::ptr::null_mut(),std::ptr::null_mut(),std::ptr::null_mut(),std::ptr::null_mut());
        unsafe{assert_ne!(CreatePipe(&mut host_read,&mut child_write,std::ptr::null_mut(),0),0);assert_ne!(CreatePipe(&mut child_read,&mut host_write,std::ptr::null_mut(),0),0);}
        let bridge=unsafe{HostBridge::from_handles(child_read as usize,child_write as usize,"session".into())};
        let (host_read,host_write)=(host_read as usize,host_write as usize);
        let (snapshot_received,wait_for_snapshot)=mpsc::channel();
        let (allow_snapshot,wait_for_action)=mpsc::channel();
        let server=thread::spawn(move||{
            let mut input=BufReader::new(unsafe{File::from_raw_handle(host_read as _)});let mut output=unsafe{File::from_raw_handle(host_write as _)};
            for action in ["snapshot","apply"] {
                let mut line=String::new();input.read_line(&mut line).unwrap();let request:Value=serde_json::from_str(&line).unwrap();
                assert_eq!(request["sessionId"],"session");assert_eq!(request["action"],action);
                if action=="snapshot"{snapshot_received.send(()).unwrap();wait_for_action.recv().unwrap();}
                let response=json!({"protocolVersion":1,"kind":"response","sessionId":"session","messageId":request["messageId"],"status":"ok","payload":{"fixture":action}});
                writeln!(output,"{response}").unwrap();
            }
        });
        let snapshot_bridge=Arc::clone(&bridge);
        let snapshot=thread::spawn(move||snapshot_bridge.request("snapshot".into(),json!({}),None));
        wait_for_snapshot.recv_timeout(Duration::from_secs(2)).unwrap();
        let (finished,wait_for_reply)=mpsc::channel();
        let apply=thread::spawn(move||finished.send(bridge.request("apply".into(),json!({}),Some("op".into()))).unwrap());
        let early=wait_for_reply.recv_timeout(Duration::from_millis(100));
        allow_snapshot.send(()).unwrap();
        assert!(matches!(early,Err(mpsc::RecvTimeoutError::Timeout)));
        assert_eq!(snapshot.join().unwrap().unwrap()["payload"]["fixture"],"snapshot");
        assert_eq!(wait_for_reply.recv_timeout(Duration::from_secs(2)).unwrap().unwrap()["payload"]["fixture"],"apply");
        apply.join().unwrap();
        server.join().unwrap();
    }
}
