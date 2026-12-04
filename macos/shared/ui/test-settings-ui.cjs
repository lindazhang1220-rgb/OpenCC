const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),Module=require('node:module'),esbuild=require('esbuild');
const React=require('react'),Renderer=require('react-test-renderer'),{act}=Renderer;
async function main(){
  const runtime=JSON.parse(fs.readFileSync(process.argv[2],'utf8'));
  const virtual={name:'fixture-event',setup(b){b.onResolve({filter:/^@tauri-apps\/api\/event$/},()=>({path:'event',namespace:'fixture'}));b.onLoad({filter:/.*/,namespace:'fixture'},()=>({contents:'export const listen=async()=>()=>{};',loader:'js'}));}};
  const bundle=await esbuild.build({entryPoints:[path.join(__dirname,'src/main.jsx')],bundle:true,platform:'node',format:'cjs',write:false,external:['react','react-dom/client'],loader:{'.css':'empty'},plugins:[virtual]});
  const mod=new Module(path.join(__dirname,'fixture-bundle.cjs'),module);mod.filename=path.join(__dirname,'fixture-bundle.cjs');mod.paths=Module._nodeModulePaths(__dirname);mod._compile(bundle.outputFiles[0].text,mod.filename);
  const webcrypto=require('node:crypto').webcrypto;Object.defineProperty(globalThis,'crypto',{value:{getRandomValues:webcrypto.getRandomValues.bind(webcrypto)},configurable:true});global.localStorage={getItem:()=>null,setItem:()=>{}};
  let sent=null,failSnapshot=false,failStart=false;const media={mode:'file',filePath:'/tmp/fixture.wav',sha256:'a'.repeat(64)};
  global.window={__TAURI_INTERNALS__:{invoke:async(cmd,args)=>{
    if(cmd==='release_media')return;
    if(cmd==='get_runtime_status')return {status:runtime};if(cmd==='get_source_context')return {source:'Subtitle Edit',sessionId:'s',filename:null,subtitles:[],speakers:[],media};
    if(cmd==='host_request'&&args.action==='prepare-current-media')return {status:'ok',payload:{schema:'OpenCC.SE.CurrentMediaReady/1',status:'ready',ready:true,operationId:args.operationId,sourceSessionId:'s',reusedCurrentMedia:true,afterDocumentId:'doc',afterRevision:'r',inputMedia:media,snapshot:{sourceSessionId:'s',documentId:'doc',documentRevision:'r',visible:{filename:null,subtitles:[],media},capabilities:{createNew:true}}}};
    if(cmd==='host_request'&&args.action==='snapshot'){if(failSnapshot)throw Error('snapshot fixture');return {status:'ok',payload:{sourceSessionId:'s',documentId:'doc',documentRevision:'r',visible:{filename:null,subtitles:[],media},capabilities:{createNew:true}}};}
    if(cmd==='start_generation'){if(failStart)throw Error('进程创建：fixture');sent=args;return;}if(cmd==='record_start')return;throw Error('unexpected '+cmd);
  }}};
  let tree;await act(async()=>{tree=Renderer.create(React.createElement(mod.exports.App));await new Promise(r=>setTimeout(r,30))});
  const select=label=>tree.root.findAllByType('label').find(x=>x.children[0]===label).findByType('select');
  async function set(label,value){await act(async()=>{select(label).props.onChange({target:{value}});await Promise.resolve()});}
  await set('源语言','zh');await set('识别模型','qwen17');await set('处理方式','both');await set('翻译模型','index2b');
  const button=tree.root.findAllByType('button').find(x=>x.children.includes('识别并翻译'));assert(button&&!button.props.disabled);
  await act(async()=>{button.props.onClick();await new Promise(r=>setTimeout(r,10))});
  assert(sent,tree.root.findByProps({role:'status'}).children.join(''));assert.equal(sent.selection.options.modelId,'qwen17');assert.equal(sent.selection.options.sourceLanguage,'zh');assert.equal(sent.selection.options.backend,'metal');assert.equal(sent.selection.translation.modelId,'index2b');assert.equal(sent.selection.translation.targetLanguage,'en');assert(/^[0-9a-f]{32}$/.test(sent.requestId));
  tree.unmount();
  Object.defineProperty(globalThis,'crypto',{value:{},configurable:true});sent=null;
  await act(async()=>{tree=Renderer.create(React.createElement(mod.exports.App));await new Promise(r=>setTimeout(r,30))});
  await set('源语言','zh');await set('识别模型','qwen17');await set('处理方式','both');await set('翻译模型','index2b');
  const failButton=tree.root.findAllByType('button').find(x=>x.children.includes('识别并翻译'));await act(async()=>{failButton.props.onClick();await Promise.resolve()});
  assert.equal(sent,null);assert(tree.root.findByProps({role:'status'}).children.join('').includes('准备任务失败'));
  tree.unmount();Object.defineProperty(globalThis,'crypto',{value:{getRandomValues:webcrypto.getRandomValues.bind(webcrypto)},configurable:true});failSnapshot=true;
  await act(async()=>{tree=Renderer.create(React.createElement(mod.exports.App));await new Promise(r=>setTimeout(r,30))});
  await set('源语言','zh');await set('识别模型','qwen17');await set('处理方式','both');await set('翻译模型','index2b');
  const snapshotButton=tree.root.findAllByType('button').find(x=>x.children.includes('识别并翻译'));await act(async()=>{snapshotButton.props.onClick();await new Promise(r=>setTimeout(r,5))});
  assert(tree.root.findByProps({role:'status'}).children.join('').includes('读取宿主状态失败'));
  failSnapshot=false;failStart=true;await act(async()=>{snapshotButton.props.onClick();await new Promise(r=>setTimeout(r,5))});
  const message=tree.root.findByProps({role:'status'}).children.join('');assert(message.includes('启动任务进程失败')&&message.includes('进程创建'));
  tree.unmount();console.log('Mac UI fallback and preflight/snapshot/process error stages passed; no host or model was run.');
}
main().catch(error=>{console.error(error);process.exitCode=1});
