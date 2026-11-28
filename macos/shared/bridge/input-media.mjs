// AutoSubs alone owns these callbacks and the resulting native project. The
// shared file dialog selects a path; this route never fabricates a document.
const validId=value=>typeof value==='string'&&/^[a-f0-9]{32}(?:$)|^[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}$/i.test(value);
const absolute=value=>typeof value==='string'&&!value.includes('\0')&&(/^[a-z]:[\\/]/i.test(value)||value.startsWith('/')||value.startsWith('\\\\'));
const samePath=(a,b)=>typeof a==='string'&&typeof b==='string'&&(/^[a-z]:[\\/]/i.test(a)&&/^[a-z]:[\\/]/i.test(b)?a.replaceAll('\\','/').toLowerCase()===b.replaceAll('\\','/').toLowerCase():a===b);
const sleep=ms=>new Promise(resolve=>setTimeout(resolve,ms));
export function createInputMediaRuntime({sessionId,snapshot,getContext,getMedia,getSourceOwner,getMediaControl,getSourceReady,documentDigest,readJson,nativeChoiceMatches=()=>false}){
 const records=new Map();
 const fail=(operation,status,error)=>({schema:'OpenCC.AutoSubs.InputMediaReady/1',operationId:operation,sourceSessionId:sessionId,status,ready:false,error});
 async function currentReady(record){
  const context=getContext(),media=getMedia(),control=getMediaControl(context);
  if(getSourceOwner(context)!==record.owner)return fail(record.operation,'conflict','Native source owner changed');
  if(!control||media?.mode!=='file'||!samePath(media.filePath,record.path)||!getSourceReady(context,true))return null;
  // A path state update is not a project load. The observer requires a real
  // native subtitle-provider state commit after that media commit.
  if(!record.reused&&!control.projectCommitted)return null;
  const empty=context.currentSubtitleDocumentFilename===null&&context.subtitles.length===0&&context.speakers.length===0;
  const saved=typeof context.currentSubtitleDocumentFilename==='string'&&context.currentSubtitleDocumentFilename.length>0;
  if(!empty&&!saved)return null;
  if(saved){
   const filename=context.currentSubtitleDocumentFilename;if(!/^[^\\/:]+\.json$/.test(filename))return null;
   const document=await readJson('Transcripts/'+filename),recorded=document.metadata?.sourceFilePath??document.sourceFilePath;
   if(typeof recorded==='string'){if(!samePath(recorded,record.path))return null;}
   else if(filename!==record.path.split(/[\\/]/).pop().replace(/\.[^/.]+$/,'')+'.json')return null;
   if(await documentDigest(document.segments??[])!==await documentDigest(context.subtitles)||await documentDigest(document.speakers??[])!==await documentDigest(context.speakers))return null;
  }
  const first=await snapshot(),fresh=await snapshot();
  if(first.documentId!==fresh.documentId||first.documentRevision!==fresh.documentRevision||getSourceOwner(getContext())!==record.owner||fresh.visible?.media?.mode!=='file'||!samePath(fresh.visible.media.filePath,record.path))return null;
  return {schema:'OpenCC.AutoSubs.InputMediaReady/1',operationId:record.operation,status:'ready',ready:true,reusedCurrentMedia:record.reused,sourceSessionId:sessionId,afterDocumentId:fresh.documentId,afterRevision:fresh.documentRevision,inputMedia:{filePath:fresh.visible.media.filePath},nativeProjectCommitted:true,projectKind:empty?'empty':'saved',snapshot:fresh};
 }
 async function select(request){
  const p=request.payload??{},operation=request.operationId;
  if(!validId(operation)||!absolute(p.path)||typeof p.documentId!=='string'||typeof p.documentRevision!=='string')return {status:'failed',payload:fail(operation,'failed','Invalid native input identity')};
  const fingerprint=await documentDigest(p),prior=records.get(operation);
  if(prior)return prior.fingerprint===fingerprint?{status:'ok',payload:prior.receipt??fail(operation,'pending','Native media association pending')}:{status:'conflict',payload:fail(operation,'conflict','Operation cannot change its original input')};
  if(records.size>=128)return {status:'failed',payload:fail(operation,'failed','Too many native input operations')};
  const context=getContext(),owner=getSourceOwner(context),control=getMediaControl(context),before=await snapshot();
  if(!owner||!control||before.documentId!==p.documentId||before.documentRevision!==p.documentRevision)return {status:'conflict',payload:fail(operation,'conflict','Native source changed before selection')};
  if(p.nativeChoiceOperationId!==undefined&&!nativeChoiceMatches(p.nativeChoiceOperationId,p.path,p.documentId,p.documentRevision,owner))return {status:'conflict',payload:fail(operation,'conflict','Native file choice does not match this source and path')};
  await context.flushPendingSubtitleSave();
  const latest=await snapshot();if(latest.documentId!==before.documentId||latest.documentRevision!==before.documentRevision||getSourceOwner(getContext())!==owner||!getSourceReady(getContext(),true))return {status:'conflict',payload:fail(operation,'conflict','Native source changed while saving')};
  const record={operation,fingerprint,owner,path:p.path,documentId:p.documentId,documentRevision:p.documentRevision,reused:before.visible?.media?.mode==='file'&&samePath(before.visible.media.filePath,p.path),receipt:null};records.set(operation,record);
  try{
   if(!record.reused){
    let native=getMediaControl(getContext());if(!native)throw Error('Native media control unavailable');
    if(getMedia()?.mode!=='file'){
     if(typeof native.selectMode!=='function')throw Error('Native file mode control unavailable');await native.selectMode('file');
     for(let i=0;i<60&&getMedia()?.mode!=='file';i++)await sleep(50);
     if(getMedia()?.mode!=='file'||getSourceOwner(getContext())!==owner)throw Error('Native file mode did not commit');
     native=getMediaControl(getContext());if(!native)throw Error('Native media control unavailable');
     // File mode may retain its old file draft. Clearing it through the same
     // native callback forces the original project-load effect on reselect.
     if(samePath(getMedia()?.filePath,p.path)){
      await native.selectFile(null);for(let i=0;i<60&&getMedia()?.filePath!==null;i++)await sleep(50);
      if(getMedia()?.filePath!==null)throw Error('Native cached file selection did not clear');
      native=getMediaControl(getContext());if(!native)throw Error('Native media control unavailable');
     }
    }
    await native.selectFile(p.path);
   }
   for(let i=0;i<60;i++){const ready=await currentReady(record);if(ready){record.receipt=ready;return {status:'ok',payload:ready};}await sleep(50);}
  }catch(error){return {status:'unknown',payload:fail(operation,'unknown',String(error?.message??error))};}
  return {status:'ok',payload:fail(operation,'pending','Native media/project association requires verification')};
 }
 async function query(request){
  const p=request.payload??{},record=records.get(p.targetOperationId);
  if(!validId(request.operationId)||!record||p.sourceSessionId!==sessionId||p.documentId!==record.documentId||p.documentRevision!==record.documentRevision)return {status:'unknown',payload:{found:false,status:'unknown',receipt:null}};
  if(!record.receipt){const ready=await currentReady(record);if(ready)record.receipt=ready;}
  return {status:'ok',payload:{found:true,status:record.receipt?.status??'pending',receipt:record.receipt??fail(record.operation,'pending','Native media association pending')}};
 }
 return {select,query};
}
