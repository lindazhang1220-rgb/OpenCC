const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),Module=require('node:module'),esbuild=require('esbuild');
const React=require('react'),Renderer=require('react-test-renderer'),{act}=Renderer;
async function main(){
  const runtime=JSON.parse(fs.readFileSync(process.argv[2],'utf8'));
  const virtual={name:'fixture-event',setup(b){b.onResolve({filter:/^@tauri-apps\/api\/event$/},()=>({path:'event',namespace:'fixture'}));b.onLoad({filter:/.*/,namespace:'fixture'},()=>({contents:'export const listen=async(topic,cb)=>{if(topic!=="opencc-worker")return ()=>{};globalThis.__listener=cb;return ()=>{delete globalThis.__listener;};};',loader:'js'}));}};
  const bundle=await esbuild.build({entryPoints:[path.join(__dirname,'src/main.jsx')],bundle:true,platform:'node',format:'cjs',write:false,external:['react','react-dom/client'],loader:{'.css':'empty'},plugins:[virtual]});
  const mod=new Module(path.join(__dirname,'fixture-bundle.cjs'),module);mod.filename=path.join(__dirname,'fixture-bundle.cjs');mod.paths=Module._nodeModulePaths(__dirname);mod._compile(bundle.outputFiles[0].text,mod.filename);
  global.crypto=require('node:crypto').webcrypto;global.localStorage={getItem:()=>null,setItem:()=>{}};
  const subtitles=[{start:0,end:1,text:'你好'},{start:1,end:2,text:'世界'}];
  const snapshot={documentId:'doc',documentRevision:'revision',visible:{filename:'doc',subtitles,media:null},selectedIndices:[1],capabilities:{translate:true,translateSelected:true},outputFormat:{name:'SRT',capabilities:{speakerLabels:'unsupported',styles:'unsupported'}},metadataPresence:{speakerLabels:true,styles:true}};
  let submitted,applied,applyObservation;
  global.window={__TAURI_INTERNALS__:{invoke:async(cmd,args)=>{
    if(cmd==='get_runtime_status')return {status:runtime};if(cmd==='get_source_context')return {source:'Subtitle Edit',sessionId:'s',filename:'doc',subtitles,speakers:[],media:null};
    if(cmd==='host_request'&&args.action==='snapshot')return {status:'ok',payload:structuredClone(snapshot)};
    if(cmd==='start_text_translation'){submitted=args;return;}
    if(cmd==='host_request'&&args.action==='apply'){applied=args;return {status:'unknown',payload:{operationId:args.operationId,status:'applied',displayed:true,persisted:false}};}
    if(cmd==='record_apply'){applyObservation=args;return;}if(cmd==='release_media'||cmd==='record_start')return;
    throw Error('unexpected '+cmd);
  }}};
  let tree;await act(async()=>{tree=Renderer.create(React.createElement(mod.exports.App));await new Promise(r=>setTimeout(r,20))});
  const select=label=>tree.root.findAllByType('label').find(x=>x.children[0]===label).findByType('select');
  async function set(label,value){await act(async()=>{select(label).props.onChange({target:{value}});await Promise.resolve()});}
  await set('设备','cpu');await set('源语言','zh');await set('处理方式','existing');await set('翻译范围','selected');await set('目标语言','en');await set('翻译模型','index2b');
  const button=tree.root.findAllByType('button').find(x=>x.children.includes('翻译已有字幕'));assert(button&&!button.props.disabled);
  await act(async()=>{button.props.onClick();await new Promise(r=>setTimeout(r,5))});
  assert.deepEqual(submitted.cues,[{id:'1',text:'世界',startMs:1000,endMs:2000}]);assert.equal(submitted.options.modelId,'index2b');
  await act(async()=>{global.__listener({payload:{kind:'terminal',requestId:submitted.requestId,result:{status:'succeeded',transcript:{cues:[{id:'1',sourceText:'世界',translatedText:'world',startMs:1000,endMs:2000}]}}}});await new Promise(r=>setTimeout(r,15))});
  assert.equal(applied,undefined);const bilingual = process.argv.includes('--bilingual');
  if (bilingual) {
    const preview = tree.root.findByProps({id:'held-result-preview'});
    const picker = preview.findAllByType('select').find(field =>
      field.findAllByType('option').some(option => option.props.value === 'bilingual'));
    assert(picker);
    await act(async () => picker.props.onChange({target:{value:'bilingual'}}));
  }
  const send=tree.root.findAllByType('button').find(x=>x.children.includes('送回字幕'));assert(send);
  snapshot.documentRevision='changed';await act(async()=>{send.props.onClick();await new Promise(r=>setTimeout(r,10))});assert.equal(applied,undefined);assert(tree.root.findAllByType('h2').some(x=>x.children.includes('生成结果预览')));snapshot.documentRevision='revision';
  await act(async()=>{send.props.onClick();await new Promise(r=>setTimeout(r,15))});
  assert.equal(applied.payload.scope,'selected');assert.equal(applied.payload.documentRevision,'revision');assert.equal(applied.payload.changes[0].index,1);assert.equal(applied.payload.changes[0].translatedText,bilingual ? '世界\nworld' : 'world');
  assert(Number.isFinite(Date.parse(applyObservation.submittedUtc)));assert(applyObservation.submitToReplyMs>=applyObservation.elapsedMs);assert(Date.parse(applyObservation.submittedUtc)<=Date.parse(applyObservation.startedUtc));
  assert.equal(tree.root.findAllByProps({role:'status'}).some(x=>x.children.join('').includes('请在编辑器保存')),true);
  assert.equal(tree.root.findAllByProps({role:'alert'}).some(x=>x.children.join('').includes('SRT无法保存说话人标签、样式')),true);
  tree.unmount();console.log('Selected-only translation request and guarded host apply fixture passed.');
}
main().catch(e=>{console.error(e);process.exitCode=1});
