const assert=require('node:assert/strict'),path=require('node:path'),Module=require('node:module'),esbuild=require('esbuild');
const React=require('react');const Renderer=require('../../vendor/react-test-renderer');const {act}=Renderer;
// Replace the Tauri event import with the same asynchronous callback contract.
const virtualPlugin={name:'fixture-event',setup(b){b.onResolve({filter:/^@tauri-apps\/api\/event$/},()=>({path:'event',namespace:'fixture'}));b.onLoad({filter:/.*/,namespace:'fixture'},()=>({contents:'export const listen=(name,cb)=>globalThis.__fixtureListen(name,cb);',loader:'js'}));}};
// buildSync does not support plugins, so compile asynchronously below.
async function main(){
  const result=await esbuild.build({entryPoints:[path.join(__dirname,'src/main.jsx')],bundle:true,platform:'node',format:'cjs',write:false,external:['react','react-dom/client'],loader:{'.css':'empty'},plugins:[virtualPlugin]});
  const mod=new Module(path.join(__dirname,'fixture-bundle.cjs'),module);mod.filename=path.join(__dirname,'fixture-bundle.cjs');mod.paths=Module._nodeModulePaths(__dirname);mod._compile(result.outputFiles[0].text,mod.filename);const {App}=mod.exports;
  global.crypto=require('node:crypto').webcrypto;let listener;global.__fixtureListen=async(_n,cb)=>{listener=cb;return()=>{}};
  const context={source:'Subtitle Edit',sessionId:'s',filename:null,subtitles:[],speakers:[],media:{mode:'file',filePath:'D:/fixture.wav'}};
  const before={documentId:'doc',documentRevision:'before',visible:{filename:null,subtitles:[],media:context.media},capabilities:{createNew:true}};
  const after={...before,documentRevision:'after'};let snap,begun,cancelled=0,applied=0,undone=0,mode='snapshot-delay',cancelRecords=[];
  const deferred=()=>{let resolve;let promise=new Promise(r=>resolve=r);return {promise,resolve}};let pendingSnapshot=deferred(),pendingStart=deferred();
  global.window={__TAURI_INTERNALS__:{invoke:async(cmd,args)=>{
    if(cmd==='get_source_context')return context;
    if(cmd==='host_request'&&args.action==='snapshot')return mode==='snapshot-delay'?pendingSnapshot.promise:{status:'ok',payload:mode==='undo'?(context.source==='AutoSubs'?{...after,documentId:'new.json'}:after):before};
    if(cmd==='start_generation'){begun=args.requestId;return mode==='start-delay'?pendingStart.promise:undefined;}
    if(cmd==='cancel_generation'){cancelled++;return;}
    if(cmd==='host_request'&&args.action==='apply'){applied++;mode='undo';return context.source==='AutoSubs'?{status:'ok',payload:{operationId:args.operationId,displayed:true,persisted:true,undoAvailable:true,afterRevision:'after',afterDocumentId:'new.json'}}:{status:'unknown',payload:{operationId:args.operationId,status:'applied',displayed:true,persisted:false,undoAvailable:true,afterRevision:'after'}};}
    if(cmd==='host_request'&&args.action==='undo'){undone++;assert.equal(args.payload.targetOperationId,snap);return {status:'unknown',payload:{operationId:args.operationId,status:'undone',displayed:true,persisted:false,historyRetained:context.source==='AutoSubs'}};}
    if(cmd==='record_cancel'){cancelRecords.push(args);return;}
    if(cmd==='record_apply'||cmd==='record_state_probe')return;throw Error('unexpected '+cmd);
  }}};
  let tree;await act(async()=>{tree=Renderer.create(React.createElement(App));await Promise.resolve()});
  const button=name=>tree.root.findAllByType('button').find(b=>b.children.join('')===name);
  await act(async()=>{button('开始识别并翻译').props.onClick();await Promise.resolve()});assert(button('取消'));
  await act(async()=>{button('取消').props.onClick();pendingSnapshot.resolve({status:'ok',payload:before});await Promise.resolve();await Promise.resolve()});assert.equal(begun,undefined);
  mode='start-delay';await act(async()=>{button('开始识别并翻译').props.onClick();await Promise.resolve();await Promise.resolve()});assert(begun);assert(button('取消'));
  await act(async()=>{button('取消').props.onClick();pendingStart.resolve();await Promise.resolve();await Promise.resolve()});assert.equal(cancelled,1);
  await act(async()=>{listener({payload:{kind:'cancel',requestId:begun,accepted:true}});listener({payload:{kind:'terminal',requestId:begun,result:{status:'succeeded',exitCode:0,transcript:{segments:[{start:0,end:1,text:'x'}]}}}});await Promise.resolve();await Promise.resolve()});assert.equal(applied,0);
  const recorded=cancelRecords.findLast(r=>r.phase==='outcome');assert.equal(recorded.ackReceived,true);assert.equal(recorded.cancelAccepted,true);assert.equal(recorded.terminalStatus,'succeeded');assert.equal(recorded.workerExited,true);assert.equal(recorded.applyAttempted,false);
  mode='normal';await act(async()=>{button('开始识别并翻译').props.onClick();await Promise.resolve();await Promise.resolve()});
  // The operation identity is captured from the outgoing apply request.
  const invoke=window.__TAURI_INTERNALS__.invoke;window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{if(cmd==='host_request'&&args.action==='apply')snap=args.operationId;return invoke(cmd,args)};
  await act(async()=>{listener({payload:{kind:'terminal',requestId:begun,result:{status:'succeeded',transcript:{segments:[{start:0,end:1,text:'x'}]}}}});await new Promise(r=>setTimeout(r,25))});
  assert.equal(applied,1);assert(button('撤销回填'));await act(async()=>{button('撤销回填').props.onClick();await new Promise(r=>setTimeout(r,10))});assert.equal(undone,1);
  context.source='AutoSubs';mode='normal';await act(async()=>{button('开始识别并翻译').props.onClick();await Promise.resolve();await Promise.resolve()});
  await act(async()=>{listener({payload:{kind:'terminal',requestId:begun,result:{status:'succeeded',transcript:{segments:[{start:0,end:1,text:'x'}]}}}});await new Promise(r=>setTimeout(r,25))});assert(button('撤销回填'));
  await act(async()=>{button('撤销回填').props.onClick();await new Promise(r=>setTimeout(r,10))});assert.equal(undone,2);assert.equal(tree.root.findByProps({role:'status'}).children.join(''),'已恢复先前编辑状态，生成结果保留在历史。');
  tree.unmount();console.log('React cancellation races and SE undo flow fixtures passed');
}
main().catch(error=>{console.error(error);process.exitCode=1});
