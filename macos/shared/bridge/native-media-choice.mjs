const validId=value=>typeof value==='string'&&/^(?:[a-f0-9]{32}|[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12})$/i.test(value);
const absolute=value=>typeof value==='string'&&!value.includes('\0')&&(value.startsWith('/')||/^[a-z]:[\\/]/i.test(value)||value.startsWith('\\\\'));
export function createNativeMediaChoices({sessionId,snapshot,getContext,getSourceOwner,invoke}){
 const records=new Map();let active=null;
 const result=record=>({schema:'OpenCC.AutoSubs.NativeMediaChoice/1',operationId:record.operation,sourceSessionId:sessionId,status:record.status,...(record.status==='selected'?{path:record.path,nativeDialogAuthorized:true}:{}),...(record.error?{error:record.error}:{})});
 async function begin(request){
  const p=request.payload??{},operation=request.operationId;
  if(!validId(operation)||Object.keys(p).some(k=>!['documentId','documentRevision','title'].includes(k))||typeof p.title!=='string'||p.title.length>200)return {status:'failed',payload:{error:'Invalid native media choice'}};
  const existing=records.get(operation);if(existing){if(existing.documentId!==p.documentId||existing.documentRevision!==p.documentRevision||existing.title!==p.title)return {status:'conflict',payload:{error:'Native choice operation changed'}};return {status:'ok',payload:result(existing)};}
  if(active)return {status:'conflict',payload:{error:'An original native file dialog is already active'}};
  if(records.size>=128)return {status:'failed',payload:{error:'Too many native media choices in this session'}};
  const before=await snapshot(),owner=getSourceOwner(getContext());
  if(!owner||before.documentId!==p.documentId||before.documentRevision!==p.documentRevision)return {status:'conflict',payload:{error:'Native source changed before file choice'}};
  const record={operation,title:p.title,documentId:p.documentId,documentRevision:p.documentRevision,owner,status:'pending',path:null};records.set(operation,record);active=record;
  // Do not await the user's dialog in a host RPC. Original message budgets stay
  // unchanged; the same authenticated UI polls this one real operation.
  void Promise.resolve().then(()=>invoke('plugin:dialog|open',{options:{title:p.title,multiple:false,directory:false,filters:[{name:'Media',extensions:['wav','mp3','mp4','mov','mkv','webm','m4a','flac','ogg','aac','opus','aiff','avi','wma','m4v']}]}})).then(async path=>{
   const after=await snapshot();
   if(after.documentId!==record.documentId||after.documentRevision!==record.documentRevision||getSourceOwner(getContext())!==record.owner){record.status='conflict';record.error='Native source changed while file dialog was open';return;}
   if(path===null){record.status='cancelled';return;}
   if(!absolute(path)){record.status='failed';record.error='Original native dialog did not return one absolute file';return;}
   record.path=path;record.status='selected';
  }).catch(error=>{record.status='failed';record.error=String(error?.message??error).slice(0,512);}).finally(()=>{if(active===record)active=null;});
  return {status:'ok',payload:result(record)};
 }
 async function query(request){
  const p=request.payload??{},record=records.get(p.targetOperationId);
  if(Object.keys(p).some(k=>!['targetOperationId','sourceSessionId','documentId','documentRevision'].includes(k))||!record||p.sourceSessionId!==sessionId||p.documentId!==record.documentId||p.documentRevision!==record.documentRevision)return {status:'conflict',payload:{error:'Native choice source identity differs'}};
  if(record.status==='pending')return {status:'ok',payload:result(record)};
  const current=await snapshot();
  if(current.documentId!==record.documentId||current.documentRevision!==record.documentRevision||getSourceOwner(getContext())!==record.owner)return {status:'conflict',payload:{error:'Native source changed after file choice'}};
  return {status:'ok',payload:result(record)};
 }
 function matches(operation,path,documentId,documentRevision,owner){const record=records.get(operation);return !!record&&record.status==='selected'&&record.path===path&&record.documentId===documentId&&record.documentRevision===documentRevision&&record.owner===owner;}
 return {begin,query,matches};
}
