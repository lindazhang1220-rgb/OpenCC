const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),Module=require('node:module'),esbuild=require('esbuild');
const React=require('react'),Renderer=require('../vendor/react-test-renderer'),{act}=Renderer;
async function main(){
  const runtime=JSON.parse(fs.readFileSync(process.argv[2],'utf8'));
  const virtual={name:'fixture-event',setup(b){b.onResolve({filter:/^@tauri-apps\/api\/event$/},()=>({path:'event',namespace:'fixture'}));b.onLoad({filter:/.*/,namespace:'fixture'},()=>({contents:'export const listen=async()=>()=>{};',loader:'js'}));}};
  const bundle=await esbuild.build({entryPoints:[path.join(__dirname,'src/main.jsx')],bundle:true,platform:'node',format:'cjs',write:false,external:['react','react-dom/client'],loader:{'.css':'empty'},plugins:[virtual]});
  const mod=new Module(path.join(__dirname,'fixture-bundle.cjs'),module);mod.filename=path.join(__dirname,'fixture-bundle.cjs');mod.paths=Module._nodeModulePaths(__dirname);mod._compile(bundle.outputFiles[0].text,mod.filename);
  global.crypto=require('node:crypto').webcrypto;global.localStorage={getItem:()=>null,setItem:()=>{}};
  let sent=null;const media={mode:'file',filePath:'D:/fixture.wav',sha256:'a'.repeat(64)};
  const presentation={uiLocale:'zh-Hans',source:'subtitle-edit',resolution:'native-culture'};
  const snapshot={sourceSessionId:'s',documentId:'doc',documentRevision:'r',presentation,visible:{filename:null,subtitles:[],media},capabilities:{createNew:true}};
  global.window={__TAURI_INTERNALS__:{invoke:async(cmd,args)=>{
    if(cmd==='release_media'||cmd==='record_start')return; if(cmd==='get_runtime_status')return {status:runtime};if(cmd==='get_source_context')return {source:'Subtitle Edit',sessionId:'s',filename:null,subtitles:[],speakers:[],media,presentation};
    if(cmd==='host_request'&&args.action==='snapshot')return {status:'ok',payload:snapshot};
    if(cmd==='host_request'&&args.action==='prepare-current-media')return {status:'ok',payload:{
      schema:'OpenCC.SE.CurrentMediaReady/1',status:'ready',ready:true,operationId:args.operationId,
      sourceSessionId:'s',reusedCurrentMedia:true,afterDocumentId:'doc',afterRevision:'r',inputMedia:media,snapshot
    }};
    if(cmd==='start_generation'){sent=args;return;}throw Error('unexpected '+cmd);
  }}};
  let tree;await act(async()=>{tree=Renderer.create(React.createElement(mod.exports.App));await new Promise(r=>setTimeout(r,30))});
  const select=label=>tree.root.findAllByType('label').find(x=>x.children[0]===label).findByType('select');
  async function set(label,value){await act(async()=>{select(label).props.onChange({target:{value}});await Promise.resolve()});}
  const asrOption=id=>select('识别模型').findAllByType('option').find(option=>option.props.value===id);
  const explicitCudaSources={qwen06:'zh',cohere:'en',canary:'en','cohere-arabic':'ar','gigaam-v3':'ru'};
  const requiresManualSource='请手动选择支持的源语言';
  const unsupportedSubtitleSource='所选源语言不支持字幕';
  const sourceHint=()=>tree.root.findAllByProps({id:'asr-source-language-hint'})[0];
  await set('处理方式','asr');await set('设备','gpu');await set('源语言','auto');
  assert.equal(select('识别模型').props['aria-describedby'],'asr-source-language-hint');
  assert.equal(sourceHint().props.role,'status');
  assert(sourceHint().children.includes('需要指定源语言'));
  assert(sourceHint().children.includes(requiresManualSource));
  for(const id of Object.keys(explicitCudaSources)){
    const option=asrOption(id);
    assert(sourceHint().findByType('span').children.join('').includes(option.children.join('').split(' · ')[0]),id);
    assert.equal(option.props.disabled,true,id);
    assert(option.children.join('').includes(requiresManualSource),id);
    assert(option.props['aria-label'].includes(requiresManualSource),id);
  }
  assert.equal(asrOption('qwen17').props.disabled,false);
  for(const [id,language] of Object.entries(explicitCudaSources)){
    await set('源语言',language);
    assert.equal(asrOption(id).props.disabled,false,id);
    assert(!asrOption(id).children.join('').includes(requiresManualSource),id);
  }
  assert.equal(sourceHint(),undefined);
  await set('源语言','zh');
  assert.equal(asrOption('gigaam-v3').props.disabled,true);
  assert(asrOption('gigaam-v3').children.join('').includes(unsupportedSubtitleSource));
  await set('设备','cpu');await set('源语言','auto');
  assert(asrOption('qwen06').children.join('').includes('不可用'));
  assert(!asrOption('qwen06').children.join('').includes(requiresManualSource));
  assert.equal(sourceHint(),undefined);
  await set('源语言','zh');await set('识别模型','qwen17');await set('处理方式','both');await set('翻译模型','index2b');
  async function input(label,value){const field=tree.root.findAllByType('label').find(x=>x.children[0]===label).findByType('input');await act(async()=>{field.props.onChange({target:{value}});await Promise.resolve()});}
  await input('音轨编号','2');await input('开始时间（秒）','0.250');await input('结束时间（秒，可留空）','0.750');
  const button=tree.root.findAllByType('button').find(x=>x.children.includes('识别并翻译'));assert(button&&!button.props.disabled);
  await act(async()=>{button.props.onClick();await new Promise(r=>setTimeout(r,10))});assert(sent);
  assert.equal(sent.selection.options.modelId,'qwen17');assert.equal(sent.selection.options.sourceLanguage,'zh');assert.equal(sent.selection.options.backend,'cpu');assert.equal(sent.selection.translation.modelId,'index2b');assert.equal(sent.selection.translation.targetLanguage,'en');
  assert.deepEqual(sent.selection.media,{audioTrack:1,clipStartMs:250,clipEndMs:750});
  tree.unmount();console.log('Shared UI selection reaches start command; no host or model was run.');
}
main().catch(error=>{console.error(error);process.exitCode=1});
