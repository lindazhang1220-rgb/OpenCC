const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),Module=require('node:module'),esbuild=require('esbuild');
const React=require('react'),Renderer=require('react-test-renderer'),{act}=Renderer;
async function main(){
  const runtime=JSON.parse(fs.readFileSync(process.argv[2],'utf8'));
  const virtual={name:'event-fixture',setup(b){b.onResolve({filter:/^@tauri-apps\/api\/event$/},()=>({path:'event',namespace:'fixture'}));b.onLoad({filter:/.*/,namespace:'fixture'},()=>({contents:'export const listen=async(topic,cb)=>{if(topic!=="opencc-worker")return ()=>{};globalThis.__retentionListener=cb;return ()=>{delete globalThis.__retentionListener;};}',loader:'js'}));}};
  const bundle=await esbuild.build({entryPoints:[path.join(__dirname,'src/main.jsx')],bundle:true,platform:'node',format:'cjs',write:false,external:['react','react-dom/client'],loader:{'.css':'empty'},plugins:[virtual]});
  const mod=new Module(path.join(__dirname,'retention-bundle.cjs'),module);mod.filename=path.join(__dirname,'retention-bundle.cjs');mod.paths=Module._nodeModulePaths(__dirname);mod._compile(bundle.outputFiles[0].text,mod.filename);
  global.crypto=require('node:crypto').webcrypto;global.localStorage={getItem:()=>null,setItem:()=>{}};
  const media={mode:'file',filePath:'D:/fixture.wav',sha256:'b'.repeat(64)},ctx={source:'Subtitle Edit',sessionId:'s',media};
  let sent=null,applyCount=0,queryCount=0,revision='r',capability=true,commit=false,empty=false,committedOperation=null;
  const snapshot=()=>({sourceSessionId:'s',documentId:'doc',documentRevision:revision,visible:{filename:empty?null:'existing.srt',subtitles:empty?[]:[{start:0,end:1,text:'unsaved'}],media},capabilities:{currentNewDocument:capability,safeAutoApply:empty}});
  global.window={__TAURI_INTERNALS__:{invoke:async(cmd,args)=>{
    if(cmd==='release_media')return; if(cmd==='get_runtime_status')return {status:runtime};if(cmd==='get_source_context')return ctx;
    if(cmd==='host_request'&&args.action==='snapshot')return {status:'ok',payload:snapshot()};
    if(cmd==='host_request'&&args.action==='prepare-current-media'){
      const after=snapshot();
      return {status:'ok',payload:{schema:'OpenCC.SE.CurrentMediaReady/1',status:'ready',ready:true,
        operationId:args.operationId,sourceSessionId:'s',reusedCurrentMedia:true,afterDocumentId:after.documentId,
        afterRevision:after.documentRevision,inputMedia:media,snapshot:after}};
    }
    if(cmd==='start_generation'){sent=args;return;}
    if(cmd==='host_request'&&args.action==='apply'){applyCount++;assert.equal(args.payload.target,'current-new-document');assert.equal(args.payload.sourceMediaPath,media.filePath);if(applyCount===1)assert.equal(args.payload.transcript.segments[0].text,'test result');commit=true;committedOperation=args.operationId;throw Error('lost acknowledgement');}
    if(cmd==='host_request'&&args.action==='query-apply'){queryCount++;assert.equal(args.payload.sourceSessionId,'s');return {status:'ok',payload:{status:commit?'applied':'unknown',receipt:{operationId:committedOperation,status:'applied',displayed:true,persisted:false,saveAsRequired:true,undoAvailable:true,afterRevision:'applied',afterDocumentId:'doc',suggestedFileName:'fixture.srt'}}};}
    if(cmd==='cancel_generation'||cmd==='record_cancel'||cmd==='record_apply'||cmd==='record_state_probe')return;throw Error('unexpected '+cmd);
  }}};
  let tree;await act(async()=>{tree=Renderer.create(React.createElement(mod.exports.App));await new Promise(r=>setTimeout(r,25))});
  const field=(label,type)=>tree.root.findAllByType('label').find(x=>x.children[0]===label).findByType(type);
  async function change(label,value){await act(async()=>{field(label,'select').props.onChange({target:{value}});await Promise.resolve()})}
  await change('设备','cpu');await change('源语言','zh');await change('识别模型','qwen17');await change('处理方式','both');await change('翻译模型','index2b');await change('目标语言','en');
  const fillLabel='回填当前窗口（可撤销，需另存）';
  const auto=tree.root.findAllByType('label').find(x=>x.children.includes('安全时自动送回')).findByType('input');assert(auto);await act(async()=>auto.props.onChange({target:{checked:false}}));
  const start=tree.root.findAllByType('button').find(x=>x.children.includes('识别并翻译'));assert(!start.props.disabled);
  await act(async()=>{start.props.onClick();await new Promise(r=>setTimeout(r,10))});assert(sent);
  const row={start:0,end:1,text:'test result'},transcript={segments:[row],originalSegments:[row],speakers:[],language:'zh',timeBase:'normalized-input-relative',inputIdentity:{normalizedWavPath:media.filePath,normalizedSha256:'a'.repeat(64),sourceSessionId:'s',audioTrack:0,clipStartMs:0,clipEndMs:null}};
  const sourceRow={...row,text:'原文'},sourceTranscript={...transcript,segments:[sourceRow],originalSegments:[sourceRow]};
  await act(async()=>{global.__retentionListener({payload:{kind:'terminal',requestId:sent.requestId,result:{status:'succeeded',transcript,sourceTranscript}}});await new Promise(r=>setTimeout(r,20))});
  assert.equal(applyCount,0);assert(tree.root.findAllByType('h2').some(x=>x.children.includes('生成结果预览')));
  let send=tree.root.findAllByType('button').find(x=>x.children.includes(fillLabel));assert(send);
  revision='changed';await act(async()=>{send.props.onClick();await new Promise(r=>setTimeout(r,10))});assert.equal(applyCount,0);
  assert(tree.root.findAllByType('h2').some(x=>x.children.includes('生成结果预览')));
  revision='r';
  const refresh=tree.root.findAllByType('button').find(x=>x.children.includes('刷新来源状态'));assert(refresh);
  await act(async()=>{await refresh.props.onClick();});
  send=tree.root.findAllByType('button').find(x=>x.children.includes(fillLabel));assert(send);
  await act(async()=>{send.props.onClick();await new Promise(r=>setTimeout(r,10))});assert.equal(applyCount,1);
  const retry=tree.root.findAllByType('button').find(x=>x.children.includes('核对上次送回'));assert(retry);
  await act(async()=>{retry.props.onClick();await new Promise(r=>setTimeout(r,10))});assert.equal(queryCount,1);assert.equal(applyCount,1);
  assert(tree.root.findAllByType('bdi').some(node=>node.children.includes('fixture.srt')));
  assert(tree.root.findAllByType('h2').some(x=>x.children.includes('生成结果预览')));
  const close=tree.root.findAllByType('button').find(x=>x.children.includes('关闭结果预览'));await act(async()=>close.props.onClick());
  empty=true;revision='r2';await act(async()=>auto.props.onChange({target:{checked:true}}));
  const previousRequestId=sent.requestId;
  const again=tree.root.findAllByType('button').find(x=>x.children.includes('识别并翻译'));await act(async()=>{again.props.onClick();await new Promise(r=>setTimeout(r,10))});
  assert.notEqual(sent.requestId,previousRequestId);
  const cancel=tree.root.findAllByType('button').find(x=>x.children.includes('取消处理'));assert(cancel);await act(async()=>{cancel.props.onClick();await new Promise(r=>setTimeout(r,10))});
  await act(async()=>{global.__retentionListener({payload:{kind:'terminal',requestId:sent.requestId,result:{status:'succeeded',transcript,sourceTranscript}}});await new Promise(r=>setTimeout(r,20))});
  assert.equal(applyCount,1);assert(tree.root.findAllByType('h2').some(x=>x.children.includes('生成结果预览')));
  tree.unmount();console.log('PASS: result retention, no duplicate apply, and cancellation preventing automatic delivery; no host/model run.');
}
main().catch(e=>{console.error(e);process.exitCode=1});
