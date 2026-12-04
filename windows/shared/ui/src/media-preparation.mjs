const idValid=value=>typeof value==='string'&&/^(?:[a-f0-9]{32}|[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12})$/i.test(value);
const text=value=>typeof value==='string'&&value.length>0&&!value.includes('\0');
const absolute=value=>text(value)&&(/^[a-z]:[\\/]/i.test(value)||value.startsWith('/')||value.startsWith('\\\\'));
const normalized=(path,windows)=>windows?path.replaceAll('\\','/').replace(/^\/\/\?\//,'').toLowerCase():path;
const samePath=(a,b,windows)=>text(a)&&text(b)&&normalized(a,windows)===normalized(b,windows);
export const createMediaPreparation=()=>({selectedPath:null,pending:null});

export function displayMediaPath(path) {
 if(/^\\\\\?\\UNC\\/i.test(path)) return '\\\\'+path.slice(8);
 return path.replace(/^\\\\\?\\(?=[a-z]:\\)/i,'');
}

export async function chooseInputMedia(invoke,state,title,operationId){
 if(state.pending)throw Error('媒体关联状态尚未确认，输入和结果仍保留。');
 const reply=await invoke('choose_input_media',{title,...(operationId?{operationId}:{})});
 if(reply?.status==='cancelled')return {status:'cancelled',path:state.selectedPath};
 if(reply?.status!=='selected'||!absolute(reply.path))throw Error('请选择可用的媒体文件');
 if(reply.nativeChoiceOperationId&&!idValid(reply.nativeChoiceOperationId))throw Error('媒体工具交接身份不匹配');
 state.selectedPath=reply.path;
 if(reply.nativeChoiceOperationId)state.nativeChoiceOperationId=reply.nativeChoiceOperationId;else delete state.nativeChoiceOperationId;
 return reply;
}

export async function chooseAndPrepareInputMedia({invoke,state,context,title,makeId,windows=false}){
 const chosen=await chooseInputMedia(invoke,state,title,makeId());
 if(chosen.status!=='selected'||context?.source!=='AutoSubs')return chosen;
 const current=await invoke('host_request',{action:'snapshot',payload:{}});
 if(current?.status!=='ok'||!current.payload)throw Error('无法读取当前来源');
 const preparation=await prepareSelectedMedia({invoke,state,context,source:current.payload,makeId,windows});
 return {...chosen,preparation};
}

function sourceIdentity(snapshot,session){
 if(!snapshot||snapshot.sourceSessionId!==session||!text(snapshot.documentId)||!text(snapshot.documentRevision))throw Error('来源文档或会话已变化，结果仍保留');
}
async function release(invoke,record){
 if(!record.leaseId)return false;
 try{await invoke('release_media_tool',{leaseId:record.leaseId});record.leaseId=null;return false;}catch{return true;}
}
async function accept(invoke,state,reply,query){
 const record=state.pending;if(!record)throw Error('媒体工具交接身份不匹配');
 const payload=reply?.payload,receipt=query?payload?.receipt:payload;
 const status=reply?.status==='ok'?payload?.status:reply?.status;
 if(status==='ready'){
  if(query&&payload?.found!==true)throw Error('媒体工具交接身份不匹配');
  const se=record.host==='Subtitle Edit',schema=se?'OpenCC.SE.CurrentMediaReady/1':'OpenCC.AutoSubs.InputMediaReady/1';
  if(receipt?.schema!==schema||receipt.status!=='ready'||receipt.ready!==true||receipt.operationId!==record.operationId||receipt.sourceSessionId!==record.session||typeof receipt.reusedCurrentMedia!=='boolean'||!text(receipt.afterDocumentId)||!text(receipt.afterRevision)||!absolute(receipt.inputMedia?.filePath)||(se&&!/^[a-f0-9]{64}$/i.test(receipt.inputMedia?.sha256??''))||(!se&&receipt.nativeProjectCommitted!==true))throw Error('媒体工具交接身份不匹配');
  const source=receipt.snapshot;sourceIdentity(source,record.session);
  if(source.documentId!==receipt.afterDocumentId||source.documentRevision!==receipt.afterRevision||source.visible?.media?.mode!=='file'||!samePath(source.visible.media.filePath,receipt.inputMedia.filePath,record.windows)||!samePath(receipt.inputMedia.filePath,record.path,record.windows))throw Error('准备期间来源已变化');
  // Rust alone synchronizes the launch binding after the authenticated receipt
  // and its second same-channel snapshot. A JS selection never changes it.
  const context=await invoke('get_source_context');
  if(context?.source!==record.host||context.sessionId!==record.session||context.media?.mode!=='file'||context.media.filePath!==source.visible.media.filePath||(se&&context.media.sha256?.toLowerCase()!==receipt.inputMedia.sha256.toLowerCase()))throw Error('媒体工具交接身份不匹配');
  const leaseReleaseFailed=await release(invoke,record);state.pending=null;delete state.nativeChoiceOperationId;return {status:'ready',source,context,receipt,leaseReleaseFailed};
 }
 if((['failed','conflict'].includes(status)&&receipt?.operationId===record.operationId&&receipt.sourceSessionId===record.session)||['unsupported','invalid'].includes(reply?.status)){
  const leaseReleaseFailed=await release(invoke,record);state.pending=null;return {status:'failed',leaseReleaseFailed};
 }
 return {status:status==='pending'?'pending':'unknown',operationId:record.operationId};
}

export async function queryMediaPreparation({invoke,state,makeId}){
 const record=state.pending;if(!record)throw Error('无法确认媒体工具状态');
 const queryId=makeId();if(!idValid(queryId))throw Error('安全随机源不可用');
 try{
  const reply=await invoke('host_request',{action:record.host==='AutoSubs'?'query-input-media':'query-current-media',operationId:queryId,payload:{targetOperationId:record.operationId,sourceSessionId:record.session,documentId:record.documentId,documentRevision:record.documentRevision}});
  return await accept(invoke,state,reply,true);
 }catch(error){return {status:'unknown',operationId:record.operationId,error};}
}

export async function prepareSelectedMedia({invoke,state,context,source,makeId,generationRequestId,windows=false,cancelled=()=>false,onTool=()=>{}}){
 if(!['Subtitle Edit','AutoSubs'].includes(context?.source))throw Error('当前宿主没有声明此安全目标');
 sourceIdentity(source,context.sessionId);
 const path=state.selectedPath??source.visible?.media?.filePath;
 if(!absolute(path))throw Error('请先选择媒体文件');
 if(state.pending){
  if(!samePath(path,state.pending.path,windows))throw Error('媒体关联状态尚未确认，输入和结果仍保留。');
  return queryMediaPreparation({invoke,state,makeId});
 }
 const operationId=makeId();if(!idValid(operationId))throw Error('安全随机源不可用');
 const record={operationId,host:context.source,session:context.sessionId,documentId:source.documentId,documentRevision:source.documentRevision,path,windows,leaseId:null};
 const payload={path,documentId:source.documentId,documentRevision:source.documentRevision,...(state.nativeChoiceOperationId?{nativeChoiceOperationId:state.nativeChoiceOperationId}:{})};let attempted=false;
 if(context.source==='Subtitle Edit'&&idValid(generationRequestId))payload.generationRequestId=generationRequestId;
 try{
  // Native prepare is authoritative about IsVideoLoaded. For the same current
  // path it reuses the player and needs no dependency probe or tool lease.
  if(context.source==='Subtitle Edit'&&!samePath(path,source.visible?.media?.filePath,windows)){
   const probe=await invoke('host_request',{action:'media-tool-probe',operationId,payload:{documentId:source.documentId,documentRevision:source.documentRevision,availabilityOnly:true}});
   if(probe?.status!=='ok'||typeof probe.payload?.usable!=='boolean')throw Error('无法确认媒体工具状态');
   if(!probe.payload.usable){
    let lease;const preparation={operationId,cancelled:false};onTool(preparation);
    try{lease=await invoke('ensure_media_tool',{operationId});}finally{onTool(null);}
    record.leaseId=lease?.leaseId??null;
    if(preparation.cancelled)throw Error('已取消媒体准备');
    if(lease?.schema!=='OpenCC.MediaToolLease/1'||lease.sourceSessionId!==context.sessionId||lease.operationId!==operationId||!record.leaseId)throw Error('媒体工具交接身份不匹配');
    payload.mediaTool=lease;
   }
   const fresh=await invoke('host_request',{action:'snapshot',payload:{}});sourceIdentity(fresh?.status==='ok'?fresh.payload:null,context.sessionId);
   if(fresh.payload.documentId!==source.documentId||fresh.payload.documentRevision!==source.documentRevision||fresh.payload.visible?.media?.mode!==source.visible?.media?.mode||fresh.payload.visible?.media?.filePath!==source.visible?.media?.filePath)throw Error('准备期间来源已变化');
  }
  if(cancelled())throw Error('已取消媒体准备');
  state.pending=record;attempted=true;
  const reply=await invoke('host_request',{action:context.source==='AutoSubs'?'select-input-media':'prepare-current-media',operationId,payload});
  return await accept(invoke,state,reply,false);
 }catch(error){
  if(attempted)return {status:'unknown',operationId,error};
  await release(invoke,record);throw error;
 }
}
