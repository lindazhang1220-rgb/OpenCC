const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),Module=require('node:module'),esbuild=require('esbuild');
const React=require('react'),Renderer=require('../vendor/react-test-renderer'),{act}=Renderer;
async function main(){
  const runtime=JSON.parse(fs.readFileSync(process.argv[2],'utf8'));
  const virtual={name:'event-fixture',setup(b){b.onResolve({filter:/^@tauri-apps\/api\/event$/},()=>({path:'event',namespace:'fixture'}));b.onLoad({filter:/.*/,namespace:'fixture'},()=>({contents:'export const listen=async(_name,cb)=>{globalThis.__retentionListener=cb;return ()=>{};}',loader:'js'}));}};
  const bundle=await esbuild.build({entryPoints:[path.join(__dirname,'src/main.jsx')],bundle:true,platform:'node',format:'cjs',write:false,external:['react','react-dom/client'],loader:{'.css':'empty'},plugins:[virtual]});
  const mod=new Module(path.join(__dirname,'retention-bundle.cjs'),module);mod.filename=path.join(__dirname,'retention-bundle.cjs');mod.paths=Module._nodeModulePaths(__dirname);mod._compile(bundle.outputFiles[0].text,mod.filename);
  global.crypto=require('node:crypto').webcrypto;global.localStorage={getItem:()=>null,setItem:()=>{}};
  const media={mode:'file',filePath:'D:/fixture.wav'},ctx={source:'Subtitle Edit',sessionId:'s',media};
  let sent=null,applyCount=0,queryCount=0,revision='r',capability=true,commit=false,empty=false,committedOperation=null,nativeUsable=true,ensures=0,toolReleases=0,toolMode='ready',rejectTool=null;
  const snapshot=()=>({documentId:'doc',documentRevision:revision,visible:{filename:empty?null:'existing.srt',subtitles:empty?[]:[{start:0,end:1,text:'unsaved'}],media},capabilities:{createNew:empty,createNewWindow:capability,safeAutoApply:empty}});
  global.window={__TAURI_INTERNALS__:{invoke:async(cmd,args)=>{
    if(cmd==='release_media')return; if(cmd==='get_runtime_status')return {status:runtime};if(cmd==='get_source_context')return ctx;
    if(cmd==='host_request'&&args.action==='snapshot')return {status:'ok',payload:snapshot()};
    if(cmd==='start_generation'){sent=args;return;}
    if(cmd==='host_request'&&args.action==='media-tool-probe')return {status:'ok',payload:{usable:nativeUsable,path:'D:/native-ffmpeg.exe',sha256:'b'.repeat(64)}};
    if(cmd==='ensure_media_tool'){ensures++;if(toolMode==='cancel')return new Promise((_,reject)=>{rejectTool=reject});return {schema:'OpenCC.MediaToolLease/1',sourceSessionId:'s',operationId:args.operationId,leaseId:'tool-lease',platform:'windows-x64',path:'D:/managed/ffmpeg.exe',sha256:'c'.repeat(64),origin:'managed'};}
    if(cmd==='release_media_tool'){toolReleases++;assert.equal(args.leaseId,'tool-lease');return;}
    if(cmd==='cancel_media_tool'){assert(rejectTool);rejectTool(Error('cancelled'));return;}
    if(cmd==='host_request'&&args.action==='apply'){applyCount++;assert.equal(args.payload.target,'new-window');assert(args.payload.mediaTool);if(applyCount===1)assert.equal(args.payload.transcript.segments[0].text,'test result');commit=true;committedOperation=args.operationId;throw Error('lost acknowledgement');}
    if(cmd==='host_request'&&args.action==='query-apply'){queryCount++;assert.equal(args.payload.sourceSessionId,'s');return {status:'ok',payload:{status:commit?'applied':'unknown',receipt:{operationId:committedOperation,displayed:true,persisted:false}}};}
    if(cmd==='cancel_generation'||cmd==='record_cancel'||cmd==='record_apply'||cmd==='record_state_probe')return;throw Error('unexpected '+cmd);
  }}};
  let tree;await act(async()=>{tree=Renderer.create(React.createElement(mod.exports.App));await new Promise(r=>setTimeout(r,25))});
  const field=(label,type)=>tree.root.findAllByType('label').find(x=>x.children[0]===label).findByType(type);
  async function change(label,value){await act(async()=>{field(label,'select').props.onChange({target:{value}});await Promise.resolve()})}
  await change('设备','cpu');await change('源语言','zh');await change('识别模型','qwen17');await change('处理方式','both');await change('翻译模型','index2b');
  const auto=tree.root.findAllByType('label').find(x=>x.children.includes('安全时自动送回')).findByType('input');assert(auto);await act(async()=>auto.props.onChange({target:{checked:false}}));
  const start=tree.root.findAllByType('button').find(x=>x.children.includes('识别并翻译'));assert(!start.props.disabled);
  await act(async()=>{start.props.onClick();await new Promise(r=>setTimeout(r,10))});assert(sent);
  const row={start:0,end:1,text:'test result'},transcript={segments:[row],originalSegments:[row],speakers:[],language:'zh',timeBase:'normalized-input-relative',inputIdentity:{normalizedWavPath:media.filePath,normalizedSha256:'a'.repeat(64),sourceSessionId:'s',audioTrack:0,clipStartMs:0,clipEndMs:null}};
  const sourceRow={...row,text:'原文'},sourceTranscript={...transcript,segments:[sourceRow],originalSegments:[sourceRow]};
  await act(async()=>{global.__retentionListener({payload:{kind:'terminal',requestId:sent.requestId,result:{status:'succeeded',transcript,sourceTranscript}}});await new Promise(r=>setTimeout(r,20))});
  assert.equal(applyCount,0);assert(tree.root.findAllByType('h2').some(x=>x.children.includes('生成结果预览')));
  let send=tree.root.findAllByType('button').find(x=>x.children.includes('送回字幕'));assert(send);
  revision='changed';await act(async()=>{send.props.onClick();await new Promise(r=>setTimeout(r,10))});assert.equal(applyCount,0);
  assert(tree.root.findAllByType('h2').some(x=>x.children.includes('生成结果预览')));
  revision='r';send=tree.root.findAllByType('button').find(x=>x.children.includes('送回字幕'));
  await act(async()=>{send.props.onClick();await new Promise(r=>setTimeout(r,10))});assert.equal(applyCount,1);
  const retry=tree.root.findAllByType('button').find(x=>x.children.includes('核对并重试'));assert(retry);
  await act(async()=>{retry.props.onClick();await new Promise(r=>setTimeout(r,10))});assert.equal(queryCount,1);assert.equal(applyCount,1);
  assert.equal(ensures,0);
  assert(tree.root.findAllByType('h2').some(x=>x.children.includes('生成结果预览')));
  const close=tree.root.findAllByType('button').find(x=>x.children.includes('关闭结果预览'));await act(async()=>close.props.onClick());
  empty=true;revision='r2';await act(async()=>auto.props.onChange({target:{checked:true}}));
  const again=tree.root.findAllByType('button').find(x=>x.children.includes('识别并翻译'));await act(async()=>{again.props.onClick();await new Promise(r=>setTimeout(r,10))});
  const cancel=tree.root.findAllByType('button').find(x=>x.children.includes('取消'));assert(cancel);await act(async()=>{cancel.props.onClick();await new Promise(r=>setTimeout(r,10))});
  await act(async()=>{global.__retentionListener({payload:{kind:'terminal',requestId:sent.requestId,result:{status:'succeeded',transcript,sourceTranscript}}});await new Promise(r=>setTimeout(r,20))});
  assert.equal(applyCount,1);assert(tree.root.findAllByType('h2').some(x=>x.children.includes('生成结果预览')));
  async function generateNext(){const close=tree.root.findAllByType('button').find(x=>x.children.includes('关闭结果预览'));await act(async()=>close.props.onClick());empty=false;revision='r3';const start=tree.root.findAllByType('button').find(x=>x.children.includes('识别并翻译'));await act(async()=>{start.props.onClick();await new Promise(r=>setTimeout(r,10))});await act(async()=>{global.__retentionListener({payload:{kind:'terminal',requestId:sent.requestId,result:{status:'succeeded',transcript,sourceTranscript}}});await new Promise(r=>setTimeout(r,10))});}
  nativeUsable=false;await generateNext();let nextSend=tree.root.findAllByType('button').find(x=>x.children.includes('送回字幕'));await act(async()=>{nextSend.props.onClick();await new Promise(r=>setTimeout(r,15))});assert.equal(ensures,1);assert.equal(toolReleases,1);assert.equal(applyCount,2);
  await generateNext();toolMode='cancel';nextSend=tree.root.findAllByType('button').find(x=>x.children.includes('送回字幕'));await act(async()=>{nextSend.props.onClick();await new Promise(r=>setTimeout(r,10))});const cancelTool=tree.root.findAllByType('button').find(x=>x.children.includes('取消媒体准备'));assert(cancelTool);await act(async()=>{cancelTool.props.onClick();await new Promise(r=>setTimeout(r,10))});assert.equal(applyCount,2);assert.equal(ensures,2);
  tree.unmount();console.log('PASS: result retention, no duplicate apply, host-tool reuse, managed lease release and media cancellation; no host/model run.');
}
main().catch(e=>{console.error(e);process.exitCode=1});
