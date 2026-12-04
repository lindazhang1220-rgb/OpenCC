import test from 'node:test';import assert from 'node:assert/strict';
import{createMediaPreparation,chooseInputMedia,displayMediaPath,prepareSelectedMedia,queryMediaPreparation}from'./media-preparation.mjs';

test('downloaded media paths can be pasted into Windows file dialogs',()=>{
 assert.equal(displayMediaPath('\\\\?\\D:\\OpenCC\\sample.mp4'),'D:\\OpenCC\\sample.mp4');
 assert.equal(displayMediaPath('\\\\?\\UNC\\server\\share\\sample.mp4'),'\\\\server\\share\\sample.mp4');
 assert.equal(displayMediaPath('D:\\OpenCC\\sample.mp4'),'D:\\OpenCC\\sample.mp4');
});
function fixture({path='/old.wav',chosen=null,usable=true,first='ready'}={}){
 const state=createMediaPreparation();state.selectedPath=chosen;
 const context={source:'Subtitle Edit',sessionId:'session',media:path?{mode:'file',filePath:path}:null};
 const source={sourceSessionId:'session',documentId:'doc',documentRevision:'r0',visible:{media:path?{mode:'file',filePath:path}:null}};
 let n=0,current=structuredClone(context),mode=first;const calls=[];
 const makeId=()=>String(++n).padStart(32,'0');
 const receipt=(op,selected)=>({schema:'OpenCC.SE.CurrentMediaReady/1',operationId:op,status:'ready',ready:true,reusedCurrentMedia:selected===path,sourceSessionId:'session',afterDocumentId:'doc',afterRevision:'r1',inputMedia:{filePath:selected,sha256:'a'.repeat(64)},snapshot:{sourceSessionId:'session',documentId:'doc',documentRevision:'r1',visible:{media:{mode:'file',filePath:selected}}}});
 const invoke=async(command,args={})=>{
  calls.push({command,args:structuredClone(args)});
  if(command==='choose_input_media')return {status:'selected',path:'/picked.wav'};
  if(command==='get_source_context')return structuredClone(current);
  if(command==='ensure_media_tool')return {schema:'OpenCC.MediaToolLease/1',leaseId:'own-lease',sourceSessionId:'session',operationId:args.operationId,path:'/ffmpeg',sha256:'b'.repeat(64),origin:'managed'};
  if(command==='release_media_tool')return;
  if(command!=='host_request')throw Error('Unexpected command '+command);
  if(args.action==='media-tool-probe')return {status:'ok',payload:{usable}};
  if(args.action==='snapshot')return {status:'ok',payload:structuredClone(source)};
  const record=state.pending;if(!record)throw Error('Fixture missing original prepare intent');
  if(mode==='throw')throw Error('host timeout; status unknown');
  if(mode!=='ready')return {status:mode==='unknown'?'unknown':'ok',payload:args.action==='query-current-media'?{found:true,status:mode,receipt:null}:{status:mode,ready:false}};
  const ready=receipt(record.operationId,record.path);current={...current,media:{...ready.inputMedia,mode:'file'}};
  return {status:'ok',payload:args.action==='query-current-media'?{found:true,status:'ready',receipt:ready}:ready};
 };
 return {state,context,source,calls,makeId,invoke,mode:value=>mode=value,current:value=>current=value,run:options=>prepareSelectedMedia({invoke,state,context,source,makeId,...options})};
}
test('picker cancellation preserves the exact previous selection and starts nothing',async()=>{
 const f=fixture({chosen:'/prior.wav'});const result=await chooseInputMedia(async()=>({status:'cancelled'}),f.state,'Choose media');
 assert.equal(result.path,'/prior.wav');assert.equal(f.state.selectedPath,'/prior.wav');assert.equal(f.state.pending,null);assert.equal(f.calls.length,0);
});
test('picker only selects an input and never changes the trusted context',async()=>{
 const f=fixture({path:null});const before=structuredClone(f.context);await chooseInputMedia(f.invoke,f.state,'Choose media');assert.deepEqual(f.context,before);assert.equal(f.state.selectedPath,'/picked.wav');assert.equal(f.calls.length,1);assert.equal(f.calls[0].command,'choose_input_media');
});
test('invalid picker result is rejected without replacing the input',async()=>{
 const f=fixture({chosen:'/prior.wav'});await assert.rejects(chooseInputMedia(async()=>({status:'selected',path:'relative.wav'}),f.state,'Choose media'));assert.equal(f.state.selectedPath,'/prior.wav');
});
test('same current media goes straight to authenticated reuse, without tool probing',async()=>{
 const f=fixture();const result=await f.run();assert.equal(result.status,'ready');assert.equal(result.receipt.reusedCurrentMedia,true);assert.equal(f.state.pending,null);assert.deepEqual(f.calls.map(c=>c.command==='host_request'?c.args.action:c.command),['prepare-current-media','get_source_context']);
});
test('missing media can be picked, associated and synchronized before generation',async()=>{
 const f=fixture({path:null,chosen:'/next.wav'}),generationRequestId='f'.repeat(32);const result=await f.run({generationRequestId});assert.equal(result.status,'ready');assert.equal(result.context.media.filePath,'/next.wav');assert.equal(result.context.media.sha256,'a'.repeat(64));assert.equal(f.source.visible.media,null);assert.equal(f.context.media,null);assert.equal(f.calls.find(c=>c.args.action==='prepare-current-media').args.payload.generationRequestId,generationRequestId);
});
test('managed tool lease is bound to the original preparation and released only after ready',async()=>{
 const f=fixture({chosen:'/next.wav',usable:false});const result=await f.run();assert.equal(result.status,'ready');
 const prepared=f.calls.find(c=>c.args.action==='prepare-current-media');assert.equal(prepared.args.payload.mediaTool.operationId,prepared.args.operationId);assert.equal(prepared.args.payload.mediaTool.sourceSessionId,'session');assert.equal(f.calls.filter(c=>c.command==='release_media_tool').length,1);
});
test('configured host tool needs no managed lease',async()=>{
 const f=fixture({chosen:'/next.wav',usable:true});assert.equal((await f.run()).status,'ready');assert(!f.calls.some(c=>c.command==='ensure_media_tool'));assert.equal(f.calls.find(c=>c.args.action==='media-tool-probe').args.payload.availabilityOnly,true);assert(!Object.hasOwn(f.calls.find(c=>c.args.action==='prepare-current-media').args.payload,'mediaTool'));
});
test('cancelled tool preparation releases its owned lease before any native prepare',async()=>{
 const f=fixture({chosen:'/next.wav',usable:false});await assert.rejects(f.run({onTool:value=>{if(value)value.cancelled=true;}}));assert(!f.calls.some(c=>c.args.action==='prepare-current-media'));assert.equal(f.calls.filter(c=>c.command==='release_media_tool').length,1);assert.equal(f.state.pending,null);
});
test('source change during tool preparation refuses association',async()=>{
 const f=fixture({chosen:'/next.wav'});const invoke=async(command,args)=>command==='host_request'&&args.action==='snapshot'?{status:'ok',payload:{...f.source,documentRevision:'edited'}}:f.invoke(command,args);
 await assert.rejects(f.run({invoke}));assert(!f.calls.some(c=>c.args.action==='prepare-current-media'));
});
test('unknown result keeps the lease and only queries the same original operation',async()=>{
 const f=fixture({chosen:'/next.wav',usable:false,first:'throw'});const first=await f.run();assert.equal(first.status,'unknown');const op=f.state.pending.operationId;assert(!f.calls.some(c=>c.command==='release_media_tool'));
 f.mode('unknown');assert.equal((await f.run()).status,'unknown');assert.equal(f.calls.filter(c=>c.args.action==='prepare-current-media').length,1);
 f.mode('ready');const final=await queryMediaPreparation(f);assert.equal(final.status,'ready');const queries=f.calls.filter(c=>c.args.action==='query-current-media');assert.equal(queries.length,2);for(const q of queries){assert.equal(q.args.payload.targetOperationId,op);assert.notEqual(q.args.operationId,op);assert.equal(q.args.payload.documentId,'doc');assert.equal(q.args.payload.documentRevision,'r0');}
 assert.equal(f.calls.filter(c=>c.command==='release_media_tool').length,1);
});
test('a still-pending native preparation cannot open a new picker',async()=>{
 const f=fixture({first:'pending'});assert.equal((await f.run()).status,'pending');const count=f.calls.length;await assert.rejects(chooseInputMedia(f.invoke,f.state,'Choose media'));assert.equal(f.calls.length,count);
});
test('query ready rejected by Rust/fresh-snapshot guard never becomes a JS source binding',async()=>{
 const f=fixture({first:'unknown'});await f.run();const before=structuredClone(f.context);const result=await queryMediaPreparation({...f,invoke:async()=>{throw Error('source changed during fresh snapshot');}});assert.equal(result.status,'unknown');assert.deepEqual(f.context,before);assert(f.state.pending);
});
test('JS cannot substitute a context refresh for the authenticated Rust binding',async()=>{
 const f=fixture();const invoke=async(command,args)=>command==='get_source_context'?structuredClone(f.context):f.invoke(command,args);const result=await f.run({invoke});assert.equal(result.status,'unknown');assert(f.state.pending);
});
test('changed ready receipt identity remains unresolved and never releases a live lease',async()=>{
 for(const field of ['operationId','sourceSessionId','afterDocumentId','afterRevision']){
  const f=fixture();const invoke=async(command,args)=>{const reply=await f.invoke(command,args);if(args?.action==='prepare-current-media')reply.payload[field]='other';return reply;};assert.equal((await f.run({invoke})).status,'unknown',field);assert(f.state.pending,field);
 }
});
test('Windows equivalent path case does not cause a tool probe',async()=>{
 const f=fixture({path:'C:\\Media\\source.wav',chosen:'c:/media/source.wav'});assert.equal((await f.run({windows:true})).status,'ready');assert(!f.calls.some(c=>c.args.action==='media-tool-probe'));
});
test('unknown source hosts receive no media action',async()=>{
 const f=fixture();await assert.rejects(f.run({context:{...f.context,source:'unknown'}}));assert.equal(f.calls.length,0);
});
test('AutoSubs uses its native route and the same ready UI without SE tools',async()=>{
 const f=fixture({chosen:'/next.wav'}),context={...f.context,source:'AutoSubs'};let nativeContext=context;
 const invoke=async(command,args)=>{
  if(command==='get_source_context')return nativeContext;
  const reply=await f.invoke(command,args);
  if(command==='host_request'&&args.action==='select-input-media'){
   reply.payload.schema='OpenCC.AutoSubs.InputMediaReady/1';reply.payload.nativeProjectCommitted=true;reply.payload.projectKind='empty';delete reply.payload.inputMedia.sha256;
   nativeContext={...context,media:{mode:'file',filePath:reply.payload.snapshot.visible.media.filePath}};
  }
  return reply;
 };
 assert.equal((await f.run({context,invoke})).status,'ready');assert(f.calls.some(c=>c.args.action==='select-input-media'));assert(!f.calls.some(c=>['prepare-current-media','media-tool-probe'].includes(c.args.action)||c.command==='ensure_media_tool'));
});
