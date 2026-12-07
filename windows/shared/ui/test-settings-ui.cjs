const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),Module=require('node:module'),esbuild=require('esbuild');
const React=require('react'),Renderer=require('react-test-renderer'),{act}=Renderer;
async function main(){
  const runtime=JSON.parse(fs.readFileSync(process.argv[2],'utf8'));
  const virtual={name:'fixture-event',setup(b){b.onResolve({filter:/^@tauri-apps\/api\/event$/},()=>({path:'event',namespace:'fixture'}));b.onLoad({filter:/.*/,namespace:'fixture'},()=>({contents:'export const listen=async()=>()=>{};',loader:'js'}));}};
  const bundle=await esbuild.build({entryPoints:[path.join(__dirname,'src/main.jsx')],bundle:true,platform:'node',format:'cjs',write:false,external:['react','react-dom/client'],loader:{'.css':'empty'},plugins:[virtual]});
  const mod=new Module(path.join(__dirname,'fixture-bundle.cjs'),module);mod.filename=path.join(__dirname,'fixture-bundle.cjs');mod.paths=Module._nodeModulePaths(__dirname);mod._compile(bundle.outputFiles[0].text,mod.filename);
  global.crypto=require('node:crypto').webcrypto;
  const storage=new Map();
  global.localStorage={getItem:key=>storage.get(key)??null,setItem:(key,value)=>storage.set(key,value)};
  const initialModels='D:/OpenCC/Models', selectedModels='D:/OpenCC/More Models', selectedSubtitles='D:/Captions';
  let folders={modelDirectory:initialModels,subtitleDirectory:null,customModelDirectory:false,modelRestartRequired:false};
  let nextFolder=null;
  let sent=null, downloadSource='auto';const media={mode:'file',filePath:'D:/fixture.wav',sha256:'a'.repeat(64)};
  const presentation={uiLocale:'zh-Hans',source:'subtitle-edit',resolution:'native-culture'};
  const snapshot={sourceSessionId:'s',documentId:'doc',documentRevision:'r',presentation,visible:{filename:null,subtitles:[],media},capabilities:{createNew:true}};
  global.window={__TAURI_INTERNALS__:{invoke:async(cmd,args)=>{
    if(cmd==='release_media'||cmd==='record_start')return; if(cmd==='get_runtime_status')return {status:runtime};if(cmd==='get_source_context')return {source:'Subtitle Edit',sessionId:'s',filename:null,subtitles:[],speakers:[],media,presentation};
    if(cmd==='host_request'&&args.action==='snapshot')return {status:'ok',payload:snapshot};
    if(cmd==='host_request'&&args.action==='prepare-current-media')return {status:'ok',payload:{
      schema:'OpenCC.SE.CurrentMediaReady/1',status:'ready',ready:true,operationId:args.operationId,
      sourceSessionId:'s',reusedCurrentMedia:true,afterDocumentId:'doc',afterRevision:'r',inputMedia:media,snapshot
    }};
    if(cmd==='start_generation'){sent=args;return;}
    if(cmd==='folder_preferences')return folders;
    if(cmd==='choose_folder_preference'){
      if(nextFolder!==null){
        folders=args.kind==='models'
          ? {...folders,modelDirectory:nextFolder,customModelDirectory:true,modelRestartRequired:true}
          : {...folders,subtitleDirectory:nextFolder,customSubtitleDirectory:true};
        nextFolder=null;
      }
      return folders;
    }
    if(cmd==='reset_folder_preference'){
      folders=args.kind==='models'
        ? {...folders,modelDirectory:initialModels,customModelDirectory:false,modelRestartRequired:false}
        : {...folders,subtitleDirectory:null,customSubtitleDirectory:false};
      return folders;
    }
    if(cmd==='resource_sources'){
      if(args.mode!=='read')downloadSource=args.mode;
      return {status:{mode:downloadSource}};
    }
    throw Error('unexpected '+cmd);
  }}};
  const dialogMock={open:false,showModal(){this.open=true;},close(){this.open=false;}};
  let tree;await act(async()=>{
    tree=Renderer.create(React.createElement(mod.exports.App),{createNodeMock:element=>element.type==='dialog'?dialogMock:null});
    await new Promise(r=>setTimeout(r,30));
  });
  const select=label=>tree.root.findAllByType('label').find(x=>x.children[0]===label).findByType('select');
  async function set(label,value){await act(async()=>{select(label).props.onChange({target:{value}});await Promise.resolve()});}
  await act(async()=>{tree.root.findByProps({'aria-label':'设置'}).props.onClick();});
  assert.equal(dialogMock.open,true);
  assert.equal(tree.root.findByProps({className:'app-settings-version'}).children.join(''),'OpenCC ' + require('./src-tauri/tauri.conf.json').version);
  const folderSection=kind=>tree.root.findByProps({'aria-labelledby':'folder-'+kind});
  const folderPath=kind=>folderSection(kind).findByProps({className:'app-settings-path'});
  const folderButton=(kind,label)=>folderSection(kind).findAllByType('button').find(button=>button.children.includes(label));
  const updateFolder=async(kind,label,path=null)=>{nextFolder=path;await act(async()=>folderButton(kind,label).props.onClick());};
  assert.equal(folderPath('models').findByType('bdi').children[0],initialModels);
  assert.equal(folderPath('subtitles').children[0],'默认文件夹');
  await updateFolder('models','选择文件夹…',selectedModels);
  assert.equal(folderPath('models').findByType('bdi').children[0],selectedModels);
  assert.match(folderSection('models').findByProps({role:'status'}).children[0],/重新打开 OpenCC/);
  await updateFolder('models','选择文件夹…');
  assert.equal(folderPath('models').findByType('bdi').children[0],selectedModels);
  await updateFolder('subtitles','选择文件夹…',selectedSubtitles);
  assert.equal(folderPath('subtitles').findByType('bdi').children[0],selectedSubtitles);
  await updateFolder('subtitles','恢复默认');
  assert.equal(folderPath('subtitles').children[0],'默认文件夹');
  await updateFolder('models','恢复默认');
  assert.equal(folderPath('models').findByType('bdi').children[0],initialModels);
  assert.equal(folderSection('models').findAllByProps({role:'status'}).length,0);
  assert.equal(select('下载来源').props.value,'auto');
  await set('下载来源','modelscope');
  assert.equal(select('下载来源').props.value,'modelscope');
  await set('界面语言','en');
  assert.equal(storage.get('opencc.ui-language.v1'),'en');
  assert.equal(tree.root.findByType('main').props.lang,'en');
  await set('Interface language','auto');
  assert.equal(tree.root.findByType('main').props.lang,'zh-Hans');
  await act(async()=>{
    tree.root.findByProps({'aria-label':'关闭'}).props.onClick();
    tree.root.findByType('dialog').props.onClose();
  });
  assert.equal(dialogMock.open,false);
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
  await set('源语言','en');await set('处理方式','both');await set('目标语言','zh');await set('源语言','zh');
  assert.equal(select('目标语言').findAllByType('option').find(option=>option.props.value==='zh').props.disabled,true);
  assert.match(tree.root.findByProps({id:'translation-language-guidance'}).children.join(''),/源语言与目标语言相同/);
  assert.equal(tree.root.findAllByType('label').some(label=>label.children[0]==='翻译模型'),false);
  await set('目标语言','en');
  assert.equal(tree.root.findAllByProps({id:'translation-language-guidance'}).length,0);
  assert.equal(select('翻译模型').findAllByType('option').find(option=>option.props.value==='index2b').props.disabled,false);
  await set('识别模型','qwen17');await set('翻译模型','index2b');
  async function input(label,value){const field=tree.root.findAllByType('label').find(x=>x.children[0]===label).findByType('input');await act(async()=>{field.props.onChange({target:{value}});await Promise.resolve()});}
  await input('音轨（混合声道）','2');await input('开始时间（秒）','0.250');await input('结束时间（秒，可留空）','0.750');
  const button=tree.root.findAllByType('button').find(x=>x.children.includes('识别并翻译'));assert(button&&!button.props.disabled);
  await act(async()=>{button.props.onClick();await new Promise(r=>setTimeout(r,10))});assert(sent);
  assert.equal(sent.selection.options.modelId,'qwen17');assert.equal(sent.selection.options.sourceLanguage,'zh');assert.equal(sent.selection.options.backend,'cpu');assert.equal(sent.selection.translation.modelId,'index2b');assert.equal(sent.selection.translation.targetLanguage,'en');
  assert.deepEqual(sent.selection.media,{audioTrack:1,clipStartMs:250,clipEndMs:750});
  tree.unmount();console.log('Shared UI selection reaches start command; no host or model was run.');
}
main().catch(error=>{console.error(error);process.exitCode=1});
