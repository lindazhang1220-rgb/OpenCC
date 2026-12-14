const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),Module=require('node:module'),esbuild=require('esbuild');
const React=require('react'),Renderer=require('react-test-renderer'),{act}=Renderer;
async function main(){
  if(process.argv.includes('--live-model-ranking-only')){
    const reference=require('./src/streaming-model-reference.json');
    const {checkLiveCatalogue}=require('./src/check-live-catalogue.cjs');
    const report=checkLiveCatalogue(reference);
    assert.equal(report.performanceTotal,15);
    assert.deepEqual(report.gaps.performance,[]);
    assert.equal(report.qualityTotal,123);
    assert.equal(report.ready,true);
    assert.deepEqual(report.gaps.quality,[]);
    assert.equal(report.overallOnly.length,20);
    assert(report.overallOnly.every(key=>key.startsWith('rumble-2-flash/')));
    const withoutSummary=structuredClone(reference);
    delete withoutSummary.configurations.find(c=>c.id==='rumble-2-flash').overallQuality;
    assert.deepEqual(checkLiveCatalogue(withoutSummary).gaps.quality,report.overallOnly);
    assert.equal(report.publisherSplits,25);
    assert(!report.gaps.quality.some(key=>key.startsWith('orukeet/')));
    assert(!report.gaps.quality.some(key=>key.startsWith('nemotron-')),'Keep pooled language scores.');
    assert(!report.gaps.quality.includes('orukeet/auto'));
    const tampered=structuredClone(reference);
    tampered.performanceSources.cpu.machine='.37';
    const row=tampered.configurations.find(c=>c.id==='qwen3-asr-0.6b');
    row.engineReadings.cuda.commitCount=0;
    delete row.languages.en.quality.value;
    delete tampered.configurations.find(c=>c.id==='orukeet').languages.fr.quality.cer;
    const bad=checkLiveCatalogue(tampered);
    assert.equal(bad.ready,false);
    assert.equal(bad.gaps.performance.filter(k=>k.endsWith('/cpu')).length,5);
    assert(bad.gaps.performance.includes(row.id+'/cuda'));
    assert(bad.gaps.quality.includes(row.id+'/en'));
    assert(bad.gaps.quality.includes('orukeet/fr'));
    assert(!bad.gaps.performance.some(k=>k.endsWith('/metal')));
    const small='qwen3-asr-0.6b',large='qwen3-asr-1.7b',third='controlled-third',other='controlled-other',missing='controlled-missing';
    assert.deepEqual(reference.configurations.filter(c=>c.id.startsWith('qwen3-asr-')).map(c=>[c.id,c.precision]),
      [[small,'INT8'],[large,'INT8']]);
    const nemotron=reference.configurations.find(profile=>profile.id==='nemotron-3.5-asr-streaming-0.6b');
    const nativeLocales=[...fs.readFileSync(path.join(__dirname,'../../../integrations/streaming/nemotron_languages.def'),'utf8')
      .matchAll(/^OPENCC_NEMOTRON_LANGUAGE\("([^"]+)"/gm)].map(match=>match[1]);
    const publishedLocales=Object.entries(nemotron.languages).flatMap(([locale,entry])=>entry.quality.locales??[locale]);
    assert.equal(Object.keys(nemotron.languages).length,28,'Pooled rows stay single measurements');
    assert.deepEqual(publishedLocales.sort(),nativeLocales.toSorted());
    const host=(p90,commitP90,extra={})=>({kind:'host-visible',group:'controlled-host-group',shownP50:p90/2,shownP90:p90,
      playbackRate:1,pace:true,backlogGrowing:false,tailComplete:true,immutableCommit:true,commitP90,...extra});
    const quality=(value,group,sourceLabel)=>({value,metric:'WER',group,sourceLabel,mode:'streaming',corpus:'controlled-corpus',normalization:'controlled-normalizer'});
    const rumble=reference.configurations.find(c=>c.id==='rumble-2-flash');
    assert.equal(rumble.publisherLanguages.length,45);
    assert.equal(rumble.overallQuality.value,6.96);
    assert.equal(rumble.overallQuality.measuredLanguages.length,9);
    assert.equal(rumble.overallQuality.aggregateLabel,'9 种语言综合');
    assert.deepEqual(report.publisherOnly[rumble.id],
      ['af','bn','bs','ca','ceb','eu','hr','is','lt','lv','mt','nb','sq','sr','uk']);
    const mk=rumble.languages.mk.quality;
    assert.equal(mk.value,12);
    assert.equal(mk.locale,'mk');
    assert.equal(mk.metric,'WER');
    assert.equal(reference.sources[mk.source],'https://www.reson8.dev/rumble-2-flash-open');
    assert(!mk.group && !mk.corpus && !mk.revision);
    assert(report.gaps.protocol.includes(rumble.id+'/mk') && !report.gaps.quality.includes(rumble.id+'/mk'));
    const fixture={performanceSources:reference.performanceSources,configurations:[
      {id:small,qualityDefaults:reference.configurations.find(c=>c.id===small).qualityDefaults,languages:{en:{quality:quality(2,'quality-pair','官方流式参考'),timing:{vlc:host(.8,2)}},
        fr:{timing:{vlc:{kind:'host-visible',group:'first-only',shownP90:.8}}},
        'zh-CN':reference.configurations.find(c=>c.id===small).languages['zh-CN']}},
      {id:large,qualityDefaults:reference.configurations.find(c=>c.id===large).qualityDefaults,languages:{en:{quality:quality(.1,'quality-singleton','OpenCC 参考'),timing:{vlc:host(1,1)}},
        fr:{timing:{vlc:{kind:'host-visible',group:'first-only',shownP90:.6}}},
        'zh-CN':reference.configurations.find(c=>c.id===large).languages['zh-CN']}},
      {id:third,languages:{en:{quality:quality(2,'quality-pair','官方流式参考'),timing:{vlc:host(1.2,.1,{eofOnlyFinalization:true})}}}},
      {id:other,languages:{en:{timing:{vlc:host(.01,.01,{group:'separate-singleton'})}}}},
        {id:missing,languages:{en:{timing:{vlc:host(.001,.001,{kind:'sdk-event'})}}}},
        nemotron,rumble,
    ]};
    const plugin={name:'controlled-ranking-reference',setup(build){
      build.onResolve({filter:/^\.\/streaming-model-reference\.json$/},()=>({path:'reference',namespace:'rank-fixture'}));
      build.onLoad({filter:/.*/,namespace:'rank-fixture'},()=>({contents:JSON.stringify(fixture),loader:'json'}));
    }};
    const bundle=await esbuild.build({entryPoints:[path.join(__dirname,'src/streaming-model-comparison.jsx')],bundle:true,platform:'node',format:'cjs',write:false,external:['react'],plugins:[plugin]});
    const candidate=new Module(path.join(__dirname,'ranking-fixture.cjs'),module);
    candidate.filename=path.join(__dirname,'ranking-fixture.cjs');candidate.paths=Module._nodeModulePaths(__dirname);
    candidate._compile(bundle.outputFiles[0].text,candidate.filename);
    const models=fixture.configurations.filter(c=>c.id!==nemotron.id&&c.id!==rumble.id).map(c=>({id:c.id,name:c.id,precision:'INT8',selectable:true,devices:['cpu']}));
    const {createUiTranslator}=await import('./src/ui-locale.mjs');
    const {t}=createUiTranslator(null,'zh-Hans');
    const props={scenario:'vlc',language:'en',models,t,onSelect:()=>{}};
    let tree;await act(async()=>{tree=Renderer.create(React.createElement(candidate.exports.StreamingModelRows,props));});
    const rows=()=>tree.root.findAllByType('tr').filter(r=>r.props['data-model-id']);
    const ids=()=>rows().map(r=>r.props['data-model-id']);
    const select=()=>tree.root.findByType('select');
    const choose=async value=>act(async()=>select().props.onChange({target:{value}}));
    assert.deepEqual(ids().slice(0,2),[large,small],'Pace ranks only verified keep-up rows by stable lag');
    assert.equal(rows().find(r=>r.props['data-model-id']===third).props['data-rank'],undefined,'EOF-only receives no keep-up ordinal');
    assert(!rows().find(r=>r.props['data-model-id']===third).findAllByType('small').some(n=>n.children.join('')==='推荐'));
    const failed=candidate.exports.compareModelRows([
      {id:'failed-a',selectable:true,timing:host(.8,3,{pace:false})},
      {id:'failed-b',selectable:true,timing:host(.7,4,{eofOnlyFinalization:true})},
    ],'realtime','en');
    assert.equal(failed.available.realtime,false);
    assert(failed.rows.every(r=>r.rank===undefined&&r.selectable),'All failed models remain selectable without a #1');
    await choose('shownP90');
    assert.deepEqual(ids().slice(0,3),[small,large,third],'Do not regroup a timing sort by unrelated quality labels');
    assert.equal(rows().find(r=>r.props['data-model-id']===other).props['data-rank'],undefined,'A separate cohort singleton has no fabricated #1');
    assert.equal(rows().find(r=>r.props['data-model-id']===missing).props['data-rank'],undefined,'SDK timing is not visible timing');
    const before=ids();
    await act(async()=>tree.update(React.createElement(candidate.exports.StreamingModelRows,{...props,models:models.map(m=>({...m,selectable:false,devices:['metal'],unavailable:'缺少运行组件'}))})));
    assert.deepEqual(ids(),before,'Device/cache readiness cannot reorder shared references');
    await choose('quality');
    const rank=id=>rows().find(r=>r.props['data-model-id']===id).props['data-rank'];
    assert.equal(rank(small),1);assert.equal(rank(third),1,'Equal values share rank');assert.equal(rank(large),undefined);
    await act(async()=>tree.update(React.createElement(candidate.exports.StreamingModelRows,{...props,language:'fr'})));
    assert.equal(select().props.value,'catalogue','A stale quality selection resets even when timing is comparable');
    const offered=select().findAllByType('option').map(o=>o.props.value);
    assert(offered.includes('shownP90'));assert(!offered.includes('quality'));assert(!offered.includes('realtime'),'First text alone cannot sign pace');
    await act(async()=>tree.update(React.createElement(candidate.exports.StreamingModelRows,{...props,language:'zh-CN'})));
    await choose('quality');
    assert.equal(rank(large),1);assert.equal(rank(small),2);
    const visibleText=node=>typeof node==='string'?node:(Array.isArray(node)?node:node?.children??[]).map(visibleText).join(' ');
    const metricText=id=>visibleText(rows().find(row=>row.props['data-model-id']===id).children);
    assert.match(metricText(small),/字错率 3\.40?%/);
    assert.match(metricText(large),/字错率 2\.84%/);
    assert(!/参考|reference/i.test(visibleText(tree.toJSON())),'Provenance is not displayed as a generic source label');
    assert.equal(createUiTranslator(null,'zh-Hant').t('词错误率 {0}%'),'詞錯誤率 {0}%');
    assert(ids().includes(missing),'Missing metrics do not remove the model from the comparison');
    assert(!tree.root.findAllByType('td').some(td=>td.children.length===0),'No empty metric cells');
    await act(async()=>tree.update(React.createElement(candidate.exports.StreamingModelRows,{...props,language:'en',scenario:'microphone'})));
    assert(!select().findAllByType('option').some(o=>o.props.value==='shownP90'),'VLC visibility cannot rank microphone timing');
    const withNemotron=[...models,{id:nemotron.id,name:nemotron.name,languages:nativeLocales,selectable:true,devices:['cpu']}];
    const nemotronText=()=>visibleText(rows().find(row=>row.props['data-model-id']===nemotron.id).children);
    await act(async()=>tree.update(React.createElement(candidate.exports.StreamingModelRows,{...props,models:withNemotron,language:'en'})));
    await choose('quality');
    assert.match(nemotronText(),/词错率 8\.27%.*合计/,'English points to the same combined English benchmark');
    assert.equal(rank(nemotron.id),undefined,'NVIDIA results from another protocol cannot rank against Qwen');
    await act(async()=>tree.update(React.createElement(candidate.exports.StreamingModelRows,{...props,models:withNemotron,language:'en-GB'})));
    assert.match(nemotronText(),/词错率 8\.27%.*合计/,'An explicit region keeps the pooled scope visible');
    await act(async()=>tree.update(React.createElement(candidate.exports.StreamingModelRows,{...props,models:withNemotron,language:'en-AU'})));
    assert(!/错误率/.test(nemotronText()),'An unsupported region cannot borrow a score');
    await act(async()=>tree.update(React.createElement(candidate.exports.StreamingModelRows,{...props,models:withNemotron,language:'zh-CN'})));
    assert.match(nemotronText(),/字错率 20\.03%/);
    for (const [language,scope,metric] of [['en','英语',/官方词错率 6\.60?%/],['zh-CN','普通话',/官方字错率 5\.82%/],['mk','马其顿语',/官方词错率 12(?:\.0+)?%/],['ja','9 种语言综合',/错误率 6\.96%/]]) {
      await act(async()=>tree.update(React.createElement(candidate.exports.StreamingModelRows,{
        ...props,device:'cpu',language,languageLabel:value=>({en:'英语','zh-CN':'普通话',mk:'马其顿语'})[value],
        models:[{id:rumble.id,name:rumble.name,precision:'INT8',languages:['zh-CN','en','mk','ja']}],
      })));
      const group=name=>rows()[0].findByProps({'data-scope':name});
      assert.equal(group('performance').props['aria-label'],'普通话音频');
      const ids=new Set();
      for (const field of ['first','commit','speed','quality']) {
        const pair=rows()[0].findByProps({'data-field':field});
        const term=pair.findByType('dt'),value=pair.findByType('dd');
        assert.equal(term.props['aria-labelledby'],term.props.id+' '+value.props.id);
        assert(visibleText(value.children).length>0);
        ids.add(term.props.id);ids.add(value.props.id);
      }
      assert.equal(ids.size,8);
      assert.match(visibleText(group('performance').children),/1\.78.*2\.4.*3\.97/);
      assert.equal(group('quality').props['aria-label'],scope);
      assert.match(visibleText(group('quality').children),metric);
      assert.doesNotMatch(visibleText(tree.toJSON()),/测试|调试|估算|参考|基准|评测|实测|测量|FLEURS|LibriSpeech|AISHELL|benchmark|debug|estimate|reference/i);
      if(language==='ja')assert.equal(rows()[0].props['data-rank'],undefined);
      assert.equal(rows()[0].findByProps({className:'live-model-name'}).children.join(''),rumble.name);
    }
    await act(async()=>tree.unmount());
    console.log('Single model-ranking renderer check passed: independent metrics, language/scenario reset, same-cohort order/ties, readiness isolation, EOF-only rejection, missing-data selection and matched official Mandarin CER. Source/controlled UI only; no release ranking signed.');
    return;
  }
  const runtime=JSON.parse(fs.readFileSync(process.argv[2],'utf8'));
  const reference=require('./src/streaming-model-reference.json');
  const testLanguages=[...fs.readFileSync(path.join(__dirname,'../../../integrations/streaming/qwen_languages.def'),'utf8')
    .matchAll(/^OPENCC_QWEN_LANGUAGE\("([^"]+)"/gm)].map(match=>match[1]);
  const completeCatalogue={...reference,configurations:reference.configurations
    .map(model=>({...model,languages:Object.fromEntries(testLanguages.map(language=>[language,{
      quality:model.languages[language]?.quality ?? {value:4,metric:'WER',group:model.id,sourceLabel:'OpenCC 参考'},
      timing:Object.fromEntries(['vlc','microphone'].map(scenario=>[scenario,{
        kind:'host-visible',group:model.id,pace:true,shownP50:1.1,shownP90:1.9,
      }])),
    }]))}))};
  const virtual={name:'fixture-event',setup(b){b.onResolve({filter:/^@tauri-apps\/api\/event$/},()=>({path:'event',namespace:'fixture'}));b.onLoad({filter:/.*/,namespace:'fixture'},()=>({contents:'export const listen=async(topic, handler)=>{if(topic==="opencc-live-endpoints"){globalThis.endpointNotice=handler;return ()=>{if(globalThis.endpointNotice===handler)globalThis.endpointNotice=null;};}if(topic==="opencc-live-close")globalThis.liveCloseListener=handler;if(topic==="opencc-live-microphone")globalThis.liveMicListener=handler;if(topic==="opencc-live-model-progress")globalThis.liveModelProgress=handler;if(topic==="opencc-live-dictation")globalThis.hotHandler=handler;if(topic==="tauri://drag-drop")globalThis.liveDrop=handler;return ()=>{};};',loader:'js'}));}};
  const catalogueFixture={name:'complete-live-catalogue',setup(build){
    build.onResolve({filter:/^\.\/streaming-model-reference\.json$/},()=>({path:'reference',namespace:'test-catalogue'}));
    build.onLoad({filter:/.*/,namespace:'test-catalogue'},()=>({contents:JSON.stringify(completeCatalogue),loader:'json'}));
  }};
  async function buildEntry(ready, entryPath='src/main.jsx') {
    const bundle=await esbuild.build({entryPoints:[path.join(__dirname,entryPath)],bundle:true,platform:'node',format:'cjs',write:false,external:['react','react-dom/client'],loader:{'.css':'empty'},define:{__OPENCC_LIVE_CATALOGUE_READY__:String(ready)},plugins:ready?[virtual,catalogueFixture]:[virtual]});
    const result=new Module(path.join(__dirname,'fixture-bundle.cjs'),module);
    result.filename=path.join(__dirname,'fixture-bundle.cjs');
    result.paths=Module._nodeModulePaths(__dirname);
    result._compile(bundle.outputFiles[0].text,result.filename);
    return result.exports;
  }
  const entry=await buildEntry(true);
  global.crypto=require('node:crypto').webcrypto;
  const storage=new Map();
  global.localStorage={getItem:key=>storage.get(key)??null,setItem:(key,value)=>storage.set(key,value),removeItem:key=>storage.delete(key)};
  const initialModels='D:/OpenCC/Models', selectedModels='D:/OpenCC/More Models', selectedSubtitles='D:/Captions';
  let folders={modelDirectory:initialModels,subtitleDirectory:null,customModelDirectory:false,modelRestartRequired:false};
  const inheritedRecording={directory:'D:/Captions',custom:false,available:true};
  let recording=inheritedRecording, rejectedDirectory=null;
  const folderResult=()=>liveRequested?{...folders,recording}:folders;
  let nextFolder=null;
  let sent=null, downloadSource='auto';const media={mode:'file',filePath:'D:/fixture.wav',sha256:'a'.repeat(64)};
  let downloadSourceFailsOnce=false, legacyLiveSource=false;
  const nemotron='nemotron-3.5-asr-streaming-0.6b', qwen='qwen3-asr-0.6b';
  const qwenLanguages=testLanguages;
  const nemotronWeights='D:/Models/Nemotron/model.safetensors', qwenWeights='D:/Models/Qwen/model.gguf';
  let streaming={version:1,modelId:nemotron,weights:nemotronWeights,language:'en',device:'cpu'};
  const settingsWrites=[];
  let modelCache = { [nemotron]: nemotronWeights };
  let liveRequested=false;
  const hostId='11111111-1111-4111-8111-111111111111';
  const secondId='22222222-2222-4222-8222-222222222222';
  let micSession=null,savePending=false;
  let micSource=null, recordingPrep='ok', finishRecordingPrep;
  const recordingChecks=[];
  let playbackDevices=[], holdInputScan=false, finishInputScan;
  const trayApps = new Set();
  let microphoneList=[{id:'physical-mic',label:'USB Microphone',default:1}];
  let rejectLiveStop=false, reservedShortcut=null;
  const shortcutWrites=[];
  let lastLiveRequest=null;
  const liveRequests=[];
  let pendingMedia;
  let finishMediaRequest;
  let cancelledMedia;
  let rejectMedia=false;
  let hostLookupFails=false;
  let deferHostLookup=false, completeHostLookup;
  let runtimeAbsent=false, setupPresent=false, setupOpened=0;
  const captionPhases=[];
  let liveDownloadEnabled=false, pendingDownload=null;
  const cancelledDownloads=[];
  let liveState={host:'VLC',enabled:false,ready:false,playback:'waiting',captionsPublished:false,error:'',requestId:''};
  const presentation={uiLocale:'zh-Hans',source:'subtitle-edit',resolution:'native-culture'};
  const snapshot={sourceSessionId:'s',documentId:'doc',documentRevision:'r',presentation,visible:{filename:null,subtitles:[],media},capabilities:{createNew:true}};
  global.window={__TAURI_INTERNALS__:{invoke:async(cmd,args)=>{
    if(cmd==='workspace_language')return;
    if(cmd==='set_live_shortcut'){
      shortcutWrites.push(args.shortcut);
      if(reservedShortcut && args.shortcut?.key===reservedShortcut)throw Error('busy');
      globalThis.hotRegistration=args.shortcut;return;
    }
    if(cmd==='dismiss_live_dictation'){globalThis.hotDismissed=args.session;return;}
    if(cmd==='current_workspace')return liveRequested?'live':'offline';
    if(cmd==='live_setup_available')return setupPresent;
    if(cmd==='live_caption_action' && args.action==='preparing'){captionPhases.push(args);return;}
    if(cmd==='live_model_resources'&&liveDownloadEnabled)return [
      {modelId:'qwen3-asr-0.6b',downloadable:true},
      {modelId:nemotron,downloadable:downloadSource!=='modelscope',
        alternativeProvider:downloadSource==='modelscope'?'huggingface':undefined},
    ];
    if(cmd==='prepare_live_model'&&liveDownloadEnabled)return new Promise((resolve,reject)=>{
      pendingDownload={...args,resolve,reject};
    });
    if(cmd==='prepare_live_recording'){
      recordingChecks.push(args);
      if(args.recordingDirectory===null){
        assert(args.overlay);
        if(/^file:(iina|vlc):0:/.test(args.input))assert(args.overlay.waiting);
        else if(/^(app:|render:|file:(?:vlc|potplayer)$|browser:)/.test(args.input))assert.equal(args.overlay.waiting,'等待声音');
        else assert(globalThis.hotRegistration && !globalThis.hotRegistration.record);
        if(recordingPrep==='await-default-input')return new Promise(resolve=>{finishRecordingPrep=resolve;});
        return true;
      }
      if(recordingPrep==='pending')return new Promise(resolve=>{finishRecordingPrep=resolve;});
      if(recordingPrep==='fail')throw Error('resource unavailable');
      if(recordingPrep==='unsupported')return false;
      return true;
    }
    if(cmd==='cancel_live_model'){cancelledDownloads.push(args.operation);return;}
    if(cmd==='open_live_setup'){setupOpened++;return;}
    if(cmd==='list_live_hosts'){
      if(args?.selectedApp && trayApps.has(args.selectedApp)) return {disconnectedApp:null,hosts:[]};
      if(deferHostLookup)return new Promise(resolve=>{completeHostLookup=resolve;});
      if(hostLookupFails)throw Error('host discovery unavailable');
      return {launchingHost:hostId,hosts:[{id:hostId,label:'VLC',title:''},{id:secondId,label:'VLC · Second',title:'Second'}]};
    }
    if(cmd==='list_live_inputs'){
      const seen=[...playbackDevices,...microphoneList];
      if(holdInputScan)return new Promise(resolve=>{finishInputScan=()=>resolve(seen);});
      return seen;
    }
    if(cmd==='get_live_host_state')return liveState;
    if(cmd==='choose_live_input_media')return {status:'selected',path:'D:/clip.mov'};
    if(cmd==='request_live_host_media'){
      pendingMedia=args;
      if(rejectMedia)throw 'invalid_video_url';
      return new Promise(resolve=>{finishMediaRequest=resolve;});
    }
    if(cmd==='cancel_live_host_media'){
      cancelledMedia=args;
      liveState={...liveState,mediaCancelledId:args.requestId,enabled:false,stopping:false};
      return;
    }
    if(cmd==='start_live_microphone'){
      if(args.input.startsWith('browser:'))assert.equal(args.mediaUrl,recordingChecks.at(-1).mediaUrl);
      const playback=/^(app:|render:|file:(?:vlc|potplayer)$|file:(?:vlc|iina):0:|browser:)/.test(args.input);
      const textOnly=playback?args.recordingDirectory===null:args.dictation===true && globalThis.hotRegistration?.record!==true;
      assert(!playback || !args.dictation);
      assert.equal(args.session,recordingChecks.at(-1).operation);
      assert.equal(args.input,recordingChecks.at(-1).input);
      assert.deepEqual(args.additionalInputs,recordingChecks.at(-1).additionalInputs);
      assert.equal(args.localMedia,recordingChecks.at(-1).localMedia);
      assert.equal(args.recordingDirectory,textOnly?null:recording.directory);
      assert.equal(args.recordingDirectory,recordingChecks.at(-1).recordingDirectory);
      if(!textOnly && args.recordingDirectory===rejectedDirectory)throw 'live_recording_folder_unwritable';
      micSession=args.session;micSource=args.input; globalThis.hotMic=args.dictation===true;
      if (args.session === globalThis.pendingShortcut) return;
      globalThis.liveMicListener({payload:{event:'ready',session:micSession,textOnly,frames:480,sampleRate:48000,sourceLabel:'USB Microphone'}});
      return;
    }
    if(cmd==='recover_live_recordings')return globalThis.recoveredTakes??[];
    if(cmd==='resolve_live_close'){
      if(args.keepOpen)globalThis.recoveryActions.push(args.discard);
      assert.equal(micSession,null);
      globalThis.liveCloseDecisions.push(args.discard);
      return;
    }
    if(cmd==='save_live_recording'){
      assert.equal(micSession,null);
      assert.deepEqual(Object.keys(args),['session','request']);
      assert.match(args.request,/^[a-f0-9-]{36}$/);
      globalThis.lastSaveRequest=args.request;
      globalThis.lastSaveSession=args.session;
      if(globalThis.liveSaveFailure==='timing')throw 'timing';
      if(globalThis.liveSaveFailure==='recording_name_taken')throw 'recording_name_taken';
      if(globalThis.liveSaveFailure)throw Error('controlled save failure');
      return globalThis.liveSaveTarget;
    }
    if(cmd==='stop_live_microphone'){
      assert.equal(args.session,micSession);
      if(recordingChecks.at(-1).recordingDirectory===null){
        globalThis.liveMicListener({payload:{event:'final',session:micSession,textOnly:true,dictation:null,recordingIssue:''}});
        micSession=null;
        return;
      }
      if(savePending){
        globalThis.liveMicListener({payload:{event:'saving',session:micSession,text:'The final text.'}});
        micSession=null;
        return;
      }
      globalThis.liveMicListener({payload:{event:'final',session:micSession,text:'The final text.',draft:true,hasTimedText:true,destination:recording.directory,sampleRate:48000,frames:194400,recordingPath:recording.directory+'/OpenCC Live 2026-12-12 153000.mp3'}});
      micSession=null;
      return;
    }
    if(cmd==='request_live_host_enabled'){
      lastLiveRequest=args;
      liveRequests.push(args);
      if(!args.enabled&&rejectLiveStop)throw Error('Stop acknowledgement lost');
      liveState={...liveState,enabled:args.enabled,ready:args.enabled,requestId:args.requestId};
      return;
    }
    if(cmd==='streaming_models'){
      assert(liveRequested, 'offline settings must not load the Live model directory');
      return [
      {id:nemotron,name:'Nemotron 3.5 Streaming 0.6B',devices:['cpu','cuda'],languages:['en-US','en-GB','zh-CN'],
        hasCachedWeights:!liveDownloadEnabled || Boolean(modelCache[nemotron])},
      ...(process.argv.some(arg=>arg==='--live-profile-draft-only'||arg==='--live-scenes-only'||arg==='--live-app-launch-only'||arg==='--live-meeting-inputs-only'||arg==='--live-download-only') ? [{id:'orukeet',name:'Orukeet r3 Q8_0',devices:['cpu','cuda'],languages:['auto'],hasCachedWeights:true}] : []),
      ...(process.argv.includes('--live-download-only')?[{id:'rumble-2-flash',name:'Rumble-2-Flash INT8',devices:[],languages:['en'],hasCachedWeights:false}]:[]),
      {id:qwen,name:'Qwen3-ASR 0.6B',precision:'INT8',devices:['cpu','cuda'],languages:qwenLanguages,hasCachedWeights:!liveDownloadEnabled},
      {id:'qwen3-asr-1.7b',name:'Qwen3-ASR 1.7B',precision:'INT8',devices:['cpu','cuda'],languages:qwenLanguages},
      ].map(model=>runtimeAbsent?{...model,devices:[]}:model);
    }
    if(cmd==='get_streaming_profile')return streaming;
    if(cmd==='set_streaming_options'){
      settingsWrites.push({...args});
      const weights=modelCache[args.modelId] ?? streaming?.modelWeights?.[args.modelId]
        ?? (streaming?.modelId===args.modelId ? streaming.weights : null);
      if(!weights)throw 'The selected model is not ready. Try another model.';
      const nativeLanguage=args.modelId===nemotron&&args.language==='en'?'en-US':args.language;
      streaming={version:1,modelId:args.modelId,language:args.language,nativeLanguage,device:args.device,weights,
        modelWeights:{...streaming?.modelWeights,[args.modelId]:weights}};
      return streaming;
    }
    if(cmd==='release_media'||cmd==='record_start')return; if(cmd==='get_runtime_status')return {status:runtime};if(cmd==='get_source_context')return {source:'Subtitle Edit',sessionId:'s',filename:null,subtitles:[],speakers:[],media,presentation};
    if(cmd==='host_request'&&args.action==='snapshot')return {status:'ok',payload:snapshot};
    if(cmd==='host_request'&&args.action==='prepare-current-media')return {status:'ok',payload:{
      schema:'OpenCC.SE.CurrentMediaReady/1',status:'ready',ready:true,operationId:args.operationId,
      sourceSessionId:'s',reusedCurrentMedia:true,afterDocumentId:'doc',afterRevision:'r',inputMedia:media,snapshot
    }};
    if(cmd==='start_generation'){sent=args;return;}
    if(cmd==='folder_preferences')return folderResult();
    if(cmd==='choose_folder_preference'){
      if(args.kind==='recordings'){
        assert(liveRequested);
        if(nextFolder)recording={directory:nextFolder,available:true,custom:true};
        nextFolder=null;
        return folderResult();
      }
      if(nextFolder!==null){
        folders=args.kind==='models'
          ? {...folders,modelDirectory:nextFolder,customModelDirectory:true,modelRestartRequired:true}
          : {...folders,subtitleDirectory:nextFolder,customSubtitleDirectory:true};
        nextFolder=null;
      }
      return folderResult();
    }
    if(cmd==='reset_folder_preference'){
      if(args.kind==='recordings'){
        assert(liveRequested);
        recording=inheritedRecording;
        return folderResult();
      }
      folders=args.kind==='models'
        ? {...folders,modelDirectory:initialModels,customModelDirectory:false,modelRestartRequired:false}
        : {...folders,subtitleDirectory:null,customSubtitleDirectory:false};
      return folderResult();
    }
    if(cmd==='resource_sources'){
      if(legacyLiveSource && args.mode!=='read') throw 'LIVE_SOURCE_UPDATE_REQUIRED';
      if(args.mode!=='read' && downloadSourceFailsOnce) {
        downloadSourceFailsOnce=false;
        throw Error('Provider preference write failed');
      }
      if(args.mode!=='read')downloadSource=args.mode;
      return {status:{mode:downloadSource}};
    }
    throw Error('unexpected '+cmd);
  }}};
  const dialogMock={open:false,showModal(){this.open=true;},close(){this.open=false;}};
  if(process.argv.includes('--live-home-only')){
    const words=require('../../../integrations/file-host/workspace-strings.json');
    assert.equal(Object.keys(words).length,36);
    assert(Object.values(words).every(row=>row.home && row.finish));
    const api=window.__TAURI_INTERNALS__,original=api.invoke;
    for(const main of ['src/main.jsx','../../../macos/shared/ui/src/main.jsx']){
      liveRequested=true;
      let live,returns=0,focus;
      storage.set('opencc.live.ui-language.v1','zh-Hans');
      globalThis.liveCloseDecisions=[];
      globalThis.recoveryActions=[];
      globalThis.recoveredTakes=[{session:'held',finishedAt:1725800000000,duration:27,timed:true}];
      api.invoke=async(cmd,args)=>{
        if(cmd==='current_workspace')return {page:'live',home:true};
        if(cmd==='select_workspace'){
          assert.deepEqual(args,{page:'home',from:'live'});returns++;return 'home';
        }
        if(cmd==='resolve_live_close')assert.equal(args.keepOpen,true);
        return original(cmd,args);
      };
      const build=await buildEntry(false,main);
      await act(async()=>{live=Renderer.create(React.createElement(build.DesktopEntry),
        {createNodeMock:n=>n.type==='dialog'?dialogMock:null});});
      const dialog=()=>live.root.findByProps({'aria-labelledby':'live-close-title'});
      const home=()=>act(async()=>live.root.findByProps({className:'secondary workspace-back'}).props.onClick());
      const click=label=>act(async()=>dialog().findAllByType('button').find(b=>b.children.includes(label)).props.onClick());
      await click('返回');
      await home();
      assert(dialogMock.open);
      globalThis.liveSaveTarget=null;
      await click('保存');
      assert.equal(returns,0);
      await click('返回');
      assert.equal(returns,0);
      await home();
      globalThis.liveSaveTarget={path:'D:/Review/held.mp3',hasTimedText:true};
      globalThis.document={querySelector:selector=>({focus:()=>{focus=selector;}})};
      await click('保存');
      delete globalThis.document;
      assert.equal(returns,1);
      assert.equal(focus,'.workspace-choice.live');
      assert.equal(globalThis.lastSaveSession,'held');
      assert.equal(live.root.findAllByProps({className:'workspace-choices'}).length,1);
      assert(!micSession && !pendingDownload);
      await act(async()=>live.unmount());
      dialogMock.open=false;
      console.log(main+' Home: Cancel stays; Save retains original session and returns once; no capture.');
    }
    return;
  }
  if(process.argv.includes('--live-caption-preview-only')){
    liveRequested=true;
    storage.set('opencc.live.ui-language.v1','zh-Hans');
    const api=window.__TAURI_INTERNALS__, base=api.invoke, calls=[];
    let deferred=false, complete;
    api.invoke=async(cmd,args)=>{
      if(cmd!=='live_caption_action')return base(cmd,args);
      calls.push(args);
      if(deferred && args.action==='preview')return new Promise(resolve=>{complete=resolve;});
    };
    for(const entryPath of ['src/main.jsx','../../../macos/shared/ui/src/main.jsx']){
      const build=await buildEntry(false,entryPath);
      let live;
      await act(async()=>{live=Renderer.create(React.createElement(build.DesktopEntry),
        {createNodeMock:n=>n.type==='dialog'?dialogMock:null});});
      const open=()=>act(async()=>live.root.findByProps({'aria-label':'设置'}).props.onClick());
      const close=()=>act(async()=>{dialogMock.close();live.root.findByType('dialog').props.onClose();});
      const panel=()=>live.root.findByProps({className:'live-caption-preview'});
      const check=()=>act(async()=>panel().findByType('input').props.onChange({target:{checked:true}}));
      for(const scene of ['video','meeting','dictation']){
        await act(async()=>live.root.findByProps({'data-scene':scene}).props.onClick());
        const n=calls.length;
        await open();
        assert.equal(calls.length,n);
        assert.equal(panel().findByType('input').props.checked,false);
        deferred=scene==='dictation';
        await check();
        const {session,preview,action}=calls[n];
        assert.equal(action,'preview');
        assert.match(session,/^preview-/);
        assert.equal(preview.layout,scene);
        assert.equal(preview.stop,'关闭');
        assert(!preview.input && !preview.modelId);
        if(!deferred){
          await act(async()=>panel().findByProps({'aria-label':'放大字号'}).props.onClick());
          assert.deepEqual(calls.at(-1),{session,action:'larger'});
        }
        await close();
        assert.deepEqual(calls.at(-1),{session,action:'close'});
        if(deferred){
          await act(async()=>complete());
          assert.deepEqual(calls.at(-1),{session,action:'close'});
        }
        assert(!micSession && !pendingDownload && !recordingChecks.length && !settingsWrites.length);
      }
      await act(async()=>live.unmount());
      console.log(entryPath+' settings preview: three scoped layouts, delayed close, no input, model or profile action.');
    }
    return;
  }
  async function stopDuringMeetingLoad(live, firstInput) {
    const bridge=window.__TAURI_INTERNALS__;
    const invoke=bridge.invoke;
    const button=()=>live.root.findByProps({'data-live-action':'meeting'});
    const status=()=>live.root.findByType('output').children.join('');
    const click=()=>act(async()=>{assert(!button().props.disabled);button().props.onClick();});
    let loading,stops=0;
    bridge.invoke=async(cmd,args)=>{
      if(cmd==='start_live_microphone'){
        assert.equal(args.input,firstInput);
        assert.equal(args.session,recordingChecks.at(-1).operation);
        loading=args.session;
        return; // Worker accepted, no audio packet yet.
      }
      if(cmd==='stop_live_microphone'){
        assert(loading && args.session===loading);
        stops++;
        return;
      }
      return invoke(cmd,args);
    };
    const emit=event=>act(async()=>globalThis.liveMicListener({payload:{session:loading,...event}}));
    try {
      await click();
      assert.equal(status(),'加载模型');
      assert.equal(button().children.join(''),'停止');
      assert(live.root.findByProps({'data-scene':'video'}).props.disabled);
      assert(live.root.findByProps({className:'live-input-checklist'}).findAllByType('input').every(input=>input.props.disabled));
      if (firstInput.startsWith('input:')) {
        await emit({event:'microphone-permission',session:'old'});
        assert.equal(status(),'加载模型');
        await emit({event:'microphone-permission'});
        assert.equal(status(),'等待麦克风授权…');
        assert(!button().props.disabled);
        await emit({event:'connecting-input'});
        await emit({event:'microphone-permission'});
        assert.equal(status(),'正在连接音源…');
      }
      await click();
      assert.equal(stops,1);
      assert(button().props.disabled && status()==='正在停止…');
      await emit({event:'connecting-input'});
      await emit({event:'waiting'});
      assert.equal(status(),'正在停止…');
      await emit({event:'final',frames:0,sampleRate:48000,recordingIssue:'empty'});
      await emit({event:'ready',frames:480,sampleRate:48000});
      assert.equal(button().children.join(''),'开始');
      assert(!button().props.disabled);
      assert.equal(live.root.findByProps({id:'opencc-live-instruction'}).children.join(''),'未收到声音，未生成录音。');
      assert(!live.root.findAllByProps({className:'live-recording-result'}).length);
      console.log('Meeting: Stop while loading, no early restart, no false device failure or empty file, late ready ignored.');
    } finally {bridge.invoke=invoke;}
  }
  if(process.argv.includes('--live-cache-retry-only')){
    liveRequested=true;
    storage.set('opencc.live.ui-language.v1','zh-Hans');
    const app={kind:'application',label:'Meeting',id:'app:410:600',active:false,meetingMix:true};
    playbackDevices=[app];
    microphoneList=[];
    const original=window.__TAURI_INTERNALS__.invoke;
    for(const device of ['cpu','metal']){
      const metal=device==='metal';
      storage.delete('opencc.live.scenes.v1');
      storage.delete('opencc.live.processing.v1'); // independent native preferences per device
      streaming={version:1,modelId:qwen,weights:qwenWeights,language:'en',device,precision:'INT8'};
      modelCache[qwen]=qwenWeights;
      const starts=[],prepared=[];
      window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{
        if(cmd==='prepare_live_model'){prepared.push(args.modelId);return;}
        if(cmd==='start_live_microphone'){
          starts.push(args);
          if(starts.length===1){
            if(metal)return; // Worker check completes later on Metal.
            throw 'live_model_unavailable';
          }
        }
        const data=await original(cmd,args);
        return cmd==='streaming_models'?data.map(row=>({...row,devices:[device]})):data;
      };
      const candidate=await buildEntry(false,metal?'../../../macos/shared/ui/src/main.jsx':'src/main.jsx');
      let live;
      try{
        await act(async()=>{live=Renderer.create(React.createElement(candidate.DesktopEntry));});
        const source=()=>live.root.findByProps({id:'opencc-live-source'});
        const toggle=()=>live.root.findByProps({role:'switch'});
        const retry=()=>live.root.findAllByType('button').filter(n=>n.children.includes('重试'));
        const failed=session=>act(async()=>globalThis.liveMicListener({payload:{
          event:'final',session,textOnly:true,recordingIssue:'live_model_unavailable'}}));
        await act(async()=>source().props.onChange({target:{value:app.id}}));
        assert(!toggle().props.disabled);
        await act(async()=>toggle().props.onClick());
        assert.equal(starts.length,1);
        if(metal)await failed(starts[0].session);
        assert.equal(retry().length,1);
        assert.equal(toggle().props['aria-checked'],false);
        assert(!micSession && !prepared.length);
        assert(live.root.findByProps({id:'opencc-live-instruction'}).children.includes('模型准备失败。'));
        const first=recordingChecks.at(-1);
        await act(async()=>retry()[0].props.onClick());
        assert.deepEqual(prepared,[first.modelId]);
        assert.equal(starts.length,2);
        assert.notEqual(starts[0].session,starts[1].session);
        assert.equal(starts[1].input,app.id);
        for(const field of ['modelId','language','device'])assert.equal(recordingChecks.at(-1)[field],first[field]);
        assert.equal(first.device,device);
        assert.equal(micSession,starts[1].session);
        await failed(starts[0].session);
        assert.equal(toggle().props['aria-checked'],true);
        assert(!retry().length);
        await act(async()=>toggle().props.onClick());
        assert(!micSession);
        console.log(device+': missing model, one explicit retry, same choice, fresh session, stale failure ignored');
      }finally{if(live)await act(async()=>live.unmount());}
    }
    window.__TAURI_INTERNALS__.invoke=original;
    return;
  }
  if(process.argv.includes('--live-recovery-only')){
    liveRequested=true;
    storage.set('opencc.live.ui-language.v1','zh-Hans');
    globalThis.liveCloseDecisions=[];
    globalThis.recoveryActions=[];
    globalThis.recoveredTakes=[
      {session:'last',finishedAt:1725800000000,duration:27,timed:true},
      {session:'prior',finishedAt:1725700000000,duration:7,timed:false,interrupted:true},
    ];
    const candidate=await buildEntry(false);
    let live;
    await act(async()=>{live=Renderer.create(React.createElement(candidate.DesktopEntry),
      {createNodeMock:n=>n.type==='dialog'?dialogMock:null});});
    const dialog=()=>live.root.findAllByProps({'aria-labelledby':'live-close-title'})[0];
    const click=label=>act(async()=>dialog().findAllByType('button').find(b=>b.children.includes(label)).props.onClick());
    assert(dialog().findByProps({dir:'ltr'}).children.includes('MP3 + SRT'));
    globalThis.liveSaveTarget=null;
    await click('保存');
    assert.equal(globalThis.lastSaveSession,'last');
    assert.deepEqual(globalThis.liveCloseDecisions,[]);
    globalThis.liveSaveTarget={path:'D:/Review/recovered.mp3',hasTimedText:true};
    await click('保存');
    assert.deepEqual(globalThis.recoveryActions,[null]);
    assert(dialog().findByProps({dir:'ltr'}).children.includes('MP3'));
    assert(dialog().findByProps({id:'live-close-title'}).children.includes('录音中断。'));
    await click('放弃本段');
    assert.deepEqual(globalThis.recoveryActions,[null,'prior']);
    assert(!dialog() && !micSession && !recordingChecks.length && !settingsWrites.length);
    assert.deepEqual(live.root.findByProps({className:'live-result-files'}).findAllByType('bdi').map(v=>v.children.join('')),['recovered.mp3','recovered.srt']);
    await act(async()=>live.unmount());
    globalThis.recoveredTakes=[globalThis.recoveredTakes[1]];
    await act(async()=>{live=Renderer.create(React.createElement(candidate.DesktopEntry),
      {createNodeMock:n=>n.type==='dialog'?dialogMock:null});});
    await click('返回');
    assert(!dialog());
    const result=()=>live.root.findByProps({className:'live-recording-result'}).findByType('span');
    assert(result().children.includes('录音中断。'));
    globalThis.liveSaveTarget={path:'D:/Review/recovered.mp3',hasTimedText:false};
    await act(async()=>live.root.findAllByType('button').find(b=>b.children.includes('保存')).props.onClick());
    assert(result().children.includes('录音中断，已保存部分录音。'));
    assert.deepEqual(live.root.findByProps({className:'live-result-files'}).findAllByType('bdi').map(v=>v.children.join('')),['recovered.mp3']);
    assert(!micSession && !recordingChecks.length);
    await act(async()=>live.unmount());
    console.log('Recovery: pair and audio-only, cancel save, keep Live open, explicit discard, Back retains the draft, no capture.');
    return;
  }
  if(process.argv.includes('--live-stop-ack-only')){
    liveRequested=true;
    let live;
    await act(async()=>{live=Renderer.create(React.createElement(entry.DesktopEntry));});
    const toggle=()=>live.root.findByProps({role:'switch'});
    const status=()=>live.root.findByType('output').children.join('');
    const button=label=>live.root.findAllByType('button').find(node=>node.children.filter(child=>typeof child==='string').join('')===label);
    await act(async()=>toggle().props.onClick());
    assert.equal(liveState.enabled,true);
    rejectLiveStop=true;
    await act(async()=>toggle().props.onClick());
    const stop={...lastLiveRequest};
    assert.equal(stop.enabled,false);
    liveState={...liveState,enabled:false,ready:false,requestId:'stale-off-before-this-stop'};
    await act(async()=>{await new Promise(resolve=>setTimeout(resolve,650));});
    assert.notEqual(status(),'已关闭','A stale Off must not be presented as acknowledgement of this stop.');
    assert(button('再次关闭'));
    assert.equal(live.root.findByProps({id:'opencc-live-source'}).props.disabled,true);
    rejectLiveStop=false;
    liveState={...liveState,requestId:stop.requestId};
    await act(async()=>{await new Promise(resolve=>setTimeout(resolve,650));});
    assert.equal(status(),'已关闭');
    assert.equal(button('再次关闭'),undefined);
    assert.equal(live.root.findByProps({id:'opencc-live-source'}).props.disabled,false);
    assert.equal(liveRequests.length,2,'Polling must not send another On or change sources.');
    await act(async()=>live.unmount());
    console.log('Live stop remains unconfirmed for stale Off and clears only on the matching stop receipt.');
    return;
  }
  if(process.argv.includes('--live-dictation-setup-only')){
    const invoke=window.__TAURI_INTERNALS__.invoke;
    for(const mac of [false,true]){
      storage.clear();
      settingsWrites.length=0;
      recordingChecks.length=0;
      streaming=null;liveRequested=true;liveDownloadEnabled=true;modelCache={};pendingDownload=null;
      const device=mac?'metal':'cpu';
      const input=mac?'input:12:verified':'physical-mic';
      microphoneList=[{id:input,label:'USB Microphone',kind:'microphone',default:true}];
      storage.set('opencc.live.ui-language.v1','zh-Hans');
      storage.set('opencc.live.scenes.v1',JSON.stringify({selected:'dictation',sources:{dictation:'mic:'+input}}));
      storage.set('opencc.live.processing.v1',JSON.stringify({modelId:qwen,language:'en',device}));
      storage.set('opencc.live.dictation.shortcut.v1',JSON.stringify({key:68,modifiers:7,hold:!mac,record:false}));
      window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{
        const out=await invoke(cmd,args);
        return mac && cmd==='streaming_models'?out.map(item=>({...item,devices:['metal']})):out;
      };
      const app=await buildEntry(false,mac?'../../../macos/shared/ui/src/main.jsx':undefined);
      let ui;
      await act(async()=>{ui=Renderer.create(React.createElement(app.DesktopEntry));});
      const message=()=>JSON.stringify(ui.toJSON());
      const action=()=>ui.root.findByProps({'data-live-action':'dictation'});
      const event=(event,session)=>globalThis.hotHandler({payload:{event,session}});
      assert(globalThis.hotRegistration);
      assert(message().includes('首次按快捷键只准备模型，不开启麦克风。'));
      assert(!pendingDownload && !micSession);
      let task;
      async function cold(){
        const first=crypto.randomUUID();
        await act(async()=>{task=event('start',first);});
        assert.equal(globalThis.hotDismissed,first);
        assert(pendingDownload && pendingDownload.modelId===qwen);
        const op=pendingDownload.operation;
        assert.notEqual(first,op);
        assert(!pendingDownload.input && !pendingDownload.recordingDirectory);
        assert(pendingDownload.dictationSetup.ready.includes('再按快捷键'));
        await act(async()=>event('cancel',first)); // stale key-up cannot cancel a different transfer
        assert(!cancelledDownloads.includes(op));
        await act(async()=>globalThis.liveModelProgress({payload:{operation:op,modelId:qwen,bytesDone:15,bytesTotal:100}}));
        assert.equal(ui.root.findByType('progress').props.value,15);
        assert.equal(recordingChecks.length,0);
        assert.equal(settingsWrites.length,0);
        assert(!micSession);
        return op;
      }
      const cancelled=await cold();
      await act(async()=>action().props.onClick());
      assert(cancelledDownloads.includes(cancelled));
      await act(async()=>{pendingDownload.resolve();await task;});
      assert(!micSession && !streaming && !message().includes('模型已就绪'));
      await cold();
      await act(async()=>{pendingDownload.reject(new Error('offline'));await task;});
      assert(message().includes('模型准备失败。') && !micSession);
      const success=await cold();
      assert.notEqual(success,cancelled);
      await act(async()=>{modelCache[qwen]=qwenWeights;pendingDownload.resolve();await task;});
      assert(message().includes('模型已就绪，请再按快捷键开始听写。'));
      assert(!micSession && !streaming && recordingChecks.length===0 && settingsWrites.length===0);
      const next=crypto.randomUUID();
      await act(async()=>event('start',next));
      assert.equal(recordingChecks.length,1);
      assert.equal(recordingChecks[0].operation,next);
      assert.equal(micSession,next);
      assert.equal(micSource,input);
      assert(!recordingChecks[0].recordingDirectory);
      assert.deepEqual(settingsWrites,[{modelId:qwen,language:'en',device}]);
      await act(async()=>{globalThis.liveMicListener({payload:{session:next,event:'cancelled'}});micSession=null;});
      await act(async()=>ui.unmount());
      console.log('Dictation setup',device,mac?'toggle':'hold','released old target, isolated progress and cancel, late success ignored, failed retry, no microphone or settings write until fresh shortcut.');
    }
    return;
  }
  if(process.argv.includes('--live-discovery-recovery-only')){
    liveRequested=true;
    storage.set('opencc.live.ui-language.v1','zh-Hans');
    const original=window.__TAURI_INTERNALS__.invoke;
    let outcome='live_input_runtime_missing';
    window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{
      if(cmd==='prepare_live_recording')throw 'live_installation_invalid';
      if(cmd==='list_live_inputs'){
        if(typeof outcome==='string')throw outcome;
        return outcome;
      }
      return original(cmd,args);
    };
    const candidate=await buildEntry(false);
    for(const installer of [false,true]){
      setupPresent=installer;
      outcome='live_input_runtime_missing';
      let live;
      await act(async()=>{live=Renderer.create(React.createElement(candidate.DesktopEntry));});
      const screen=()=>JSON.stringify(live.toJSON());
      const button=label=>live.root.findAllByType('button').find(n=>n.children.includes(label));
      const source=()=>live.root.findByProps({id:'opencc-live-source'});
      const scan=async(value)=>{outcome=value;await act(async()=>source().props.onFocus());};
      assert(screen().includes('实时字幕组件不可用。'));
      assert.equal(Boolean(button('修复安装…')),installer);
      assert.equal(screen().includes('请重新运行当前版本的 OpenCC Setup。'),!installer);
      assert(!button('重试'));
      assert(live.root.findByProps({role:'switch'}).props.disabled);
      assert.equal(setupOpened,0);
      if(installer){
        await act(async()=>button('修复安装…').props.onClick());
        assert.equal(setupOpened,1);
      }
      await scan('transient');
      assert(button('重试') && !button('修复安装…'));
      await scan([]);
      assert(!button('重试') && !screen().includes('实时字幕组件不可用。'));
      await scan([{kind:'application',id:'app:35:4300',label:'Silent player',active:0}]);
      assert.equal(source().props.value,'auto');
      await act(async()=>source().props.onChange({target:{value:'app:35:4300'}}));
      const sw=live.root.findByProps({role:'switch'});
      assert(!sw.props.disabled && !sw.props['aria-checked']);
      await act(async()=>live.root.findByProps({id:'opencc-record-playback'}).props.onChange({target:{checked:true}}));
      await act(async()=>sw.props.onClick());
      assert(sw.props.disabled && !sw.props['aria-checked']);
      assert.equal(source().props.value,'app:35:4300');
      assert(screen().includes('实时字幕组件不可用。'));
      assert.equal(Boolean(button('修复安装…')),installer);
      assert.equal(screen().includes('请重新运行当前版本的 OpenCC Setup。'),!installer);
      assert(!button('重试') && !screen().includes('字幕资源准备失败。'));
      assert(!micSession && !pendingDownload && !recordingChecks.length);
      await act(async()=>live.unmount());
    }
    console.log('Discovery and preparation distinguish missing components from transient errors. Setup availability gates repair, selection retained, capture off.');
    return;
  }
  if(process.argv.includes('--live-scenes-only') || process.argv.includes('--live-app-launch-only') || process.argv.includes('--live-meeting-inputs-only')){
    liveRequested=true;
    const pref='opencc.live.scenes.v1';
    storage.set('opencc.live.ui-language.v1','zh-Hans');
    storage.set('opencc.live.source.v1','file');
    storage.set('opencc.live.browser.v1','browser:edge');
    storage.set('opencc.live.dictation.shortcut.v1',JSON.stringify({key:68,modifiers:7,hold:false,record:false}));
    streaming={version:1,modelId:qwen,weights:qwenWeights,language:'en',device:'cpu',precision:'INT8'};
    modelCache[qwen]=qwenWeights;
    playbackDevices=[{kind:'application',id:'app:35:4300',label:'Spoken Lesson',active:0},
      {kind:'output',id:'render:headset',label:'Headset',preferred:1}];
    const candidate=await buildEntry(false);
    let live;
    const mount=()=>act(async()=>{live=Renderer.create(React.createElement(candidate.DesktopEntry),
      {createNodeMock:n=>n.type==='dialog'?dialogMock:null});});
    const by=p=>live.root.findByProps(p);
    const many=p=>live.root.findAllByProps(p);
    const source=()=>by({id:'opencc-live-source'});
    const options=()=>source().findAllByType('option').map(r=>r.props.value);
    const choose=scene=>act(async()=>by({'data-scene':scene}).props.onClick());
    const pick=value=>act(async()=>source().props.onChange({target:{value}}));
    const press=p=>act(async()=>by(p).props.onClick());
    const selected=id=>by({'data-scene':id}).props['aria-pressed'];
    await mount();
    assert.deepEqual(live.root.findAllByType('button').filter(n=>n.props['data-scene']).map(n=>n.props['data-scene']),['video','dictation','meeting']);
    assert.equal(many({id:'opencc-live-source'}).length,1,'First Live entry opens the video form directly');
    assert(selected('video') && !by({role:'switch'}).props['aria-checked']);
    assert(!globalThis.hotRegistration && !micSession && !pendingDownload);
    assert.equal(recordingChecks.length,0);
    assert(selected('video') && options().includes('render:headset') && options().includes('app:35:4300'));
    assert.equal(source().props.value,'auto','An obsolete file choice must not resolve to an input.');
    const liveField=label=>live.root.findAllByType('label').find(node=>node.children[0]===label).findByType('select');
    const optionFor=id=>liveField('识别模型').findByProps({value:id});
    assert(!optionFor('orukeet').props.disabled);
    await act(async()=>liveField('识别模型').props.onChange({target:{value:'orukeet'}}));
    assert.match(by({id:'live-model-guidance'}).children.join(''),/请选择「自动识别」/);
    await act(async()=>liveField('源语言').props.onChange({target:{value:'auto'}}));
    assert(!optionFor('orukeet').props.disabled);
    assert(!optionFor(qwen).props.disabled);
    await act(async()=>liveField('识别模型').props.onChange({target:{value:qwen}}));
    assert.match(by({id:'live-model-guidance'}).children.join(''),/请指定识别语言/);
    assert.equal(recordingChecks.length,0);
    assert(!settingsWrites.length);
    await act(async()=>liveField('源语言').props.onChange({target:{value:'en'}}));
    await act(async()=>liveField('识别模型').props.onChange({target:{value:qwen}}));
    assert(!optionFor(qwen).props.disabled);
    assert(!globalThis.liveDrop,'Live must not register a file-drop handler');
    assert(!options().includes('file') && !options().includes('url'));
    assert(!many({type:'url'}).length && !many({className:'live-media'}).length);
    await pick('file');
    await pick('url');
    assert.equal(source().props.value,'auto');
    assert(!pendingMedia && !micSession && !live.root.findAllByType('button').some(n=>n.children.includes('选择文件…') || n.children.includes('视频链接')));
    assert(!options().includes('mic:physical-mic'));
    // Two independent browser launches, neither with an audio session yet.
    if(process.argv.includes('--live-meeting-inputs-only')){
      playbackDevices=playbackDevices.map(x=>({...x,meetingMix:1}));
      microphoneList=microphoneList.map(x=>({...x,meetingMix:1}));
      await act(async()=>source().props.onFocus());
      await choose('meeting');
      const boxes=()=>by({className:'live-input-checklist'}).findAllByType('input');
      const select=i=>act(async()=>boxes()[i].props.onChange());
      const info=()=>by({id:'live-meeting-save'}).children.join('');
      const record={'data-live-action':'meeting'};
      assert.equal(boxes().length,3);
      assert(boxes().every(box=>!box.props.checked));
      await select(2);
      await stopDuringMeetingLoad(live,'physical-mic');
      await select(2);
      await select(0);
      assert.match(info(),/未选择麦克风/);
      await select(1);
      assert.match(info(),/录制两次/);
      await select(2);
      assert.match(info(),/耳机/);
      assert(!info().includes('未选择麦克风'));
      assert(!micSession);
      assert.equal(recordingChecks.length,1);
      assert.equal(JSON.parse(storage.get(pref)).sources.meeting,'auto');
      await press(record);
      assert.equal(micSource,'app:35:4300');
      assert.deepEqual(recordingChecks.at(-1).additionalInputs,['render:headset','physical-mic']);
      const first=micSession;
      await select(2);
      assert(dialogMock.open && boxes()[2].props.checked);
      await act(async()=>live.root.findAllByType('dialog').find(n=>n.props['aria-labelledby']==='live-change-title').props.onCancel({preventDefault(){}}));
      assert.equal(micSession,first);
      assert(boxes()[2].props.checked);
      await press(record);
      // A meeting may start with a device, followed by more than one app.
      // A minimized app stays eligible, but a new process never inherits its box.
      await select(0);
      const originalApps=[
        {kind:'application',id:'app:70:1301',label:'Call',active:0,meetingMix:1},
        {kind:'application',id:'app:71:1302',label:'Slides',active:1,meetingMix:1},
      ];
      const headset=playbackDevices.find(row=>row.id==='render:headset');
      const refresh=()=>act(async()=>by({className:'live-meeting-inputs'}).props.onToggle({currentTarget:{open:true}}));
      const summary=()=>source().children.join('');
      const grouped=label=>by({className:'live-input-checklist'}).findAllByType('label')
        .filter(n=>n.findAllByType('bdi').some(b=>b.children.join('')===label));
      playbackDevices=[...originalApps,headset];
      await refresh();
      await select(0);
      await select(1);
      assert.equal(summary(),'Headset + USB Microphone + Call + Slides');
      const bridge=window.__TAURI_INTERNALS__;
      const scopeText=()=>by({id:'playback-scope'}).children.join('');
      assert.match(scopeText(),/所选应用所有窗口和标签页.*系统声音包含通知音/);
      await select(2); // Remove system output. Microphone remains first.
      assert.equal(summary(),'USB Microphone + Call + Slides');
      assert.equal(scopeText(),'包含所选应用所有窗口和标签页的声音。');
      await select(3);
      assert.equal(summary(),'Call + Slides');
      assert.equal(scopeText(),'包含所选应用所有窗口和标签页的声音。');
      await select(0);
      await select(1);
      for(const i of [2,3,0,1]) await select(i);
      assert.equal(summary(),'Headset + USB Microphone + Call + Slides');
      const original=bridge.invoke;
      const checkedLaunches=new Set();
      bridge.invoke=async(cmd,args)=>{
        if(cmd==='list_live_hosts' && args?.selectedApp){
          const id=args.selectedApp;
          checkedLaunches.add(id);
          return {hosts:[],disconnectedApp:trayApps.has(id)||playbackDevices.some(d=>d.id===id)?null:id};
        }
        return original(cmd,args);
      };
      playbackDevices=[headset];
      originalApps.forEach(item=>trayApps.add(item.id));
      await refresh();
      assert.equal(checkedLaunches.size,2);
      for(const app of originalApps)assert(grouped(app.label)[0].findByType('input').props.checked);
      assert(!by(record).props.disabled);
      checkedLaunches.clear();
      // No manual refresh: a secondary app exits while the picker is closed.
      trayApps.delete(originalApps[0].id);
      playbackDevices=[headset,{...originalApps[0],id:'app:70:9999'}];
      await act(async()=>{await new Promise(resolve=>setTimeout(resolve,1130));});
      assert.equal(checkedLaunches.size,2);
      assert(by(record).props.disabled);
      assert.equal(summary(),'Headset + USB Microphone + Call + Slides');
      assert.equal(grouped('Call').length,1);
      assert.equal(grouped('Call')[0].findByType('input').props.checked,false);
      const lost=by({className:'live-input-checklist'}).findAllByType('label')
        .find(node=>node.children.includes('声音来源已断开。'));
      assert(lost && lost.children.includes('Call') && lost.findByType('input').props.checked);
      assert.equal(by({className:'live-input-checklist'}).findAllByType('label')[0],lost);
      assert.equal(source().props['aria-describedby'],'opencc-live-instruction');
      assert(by({id:'opencc-live-instruction'}).children.includes('请取消勾选已断开的音源。'));
      const scrolled={scrollTop:440};
      await act(async()=>by({className:'live-meeting-inputs'}).props.onToggle({currentTarget:{open:true,querySelector:()=>scrolled}}));
      assert.equal(scrolled.scrollTop,0);
      assert.equal(by({id:'opencc-live-instruction'}).findByType('bdi').children.join(''),'Call');
      assert.equal(recordingChecks.length,2);
      await act(async()=>lost.findByType('input').props.onChange());
      assert.equal(summary(),'Headset + USB Microphone + Slides');
      assert(!by(record).props.disabled);
      await press(record);
      assert.equal(micSource,'render:headset');
      assert.deepEqual(recordingChecks.at(-1).additionalInputs,['physical-mic','app:71:1302']);
      const originalSession=micSession;
      await press(record);
      // The active meeting must remain stoppable through the close guard,
      // even when a previous export has not finished writing yet.
      globalThis.liveCloseDecisions=[];
      let failFirst;
      globalThis.liveSaveTarget=new Promise((_,fail)=>{failFirst=fail;});
      await act(async()=>{live.root.findAllByType('button').find(b=>b.children.includes('保存')).props.onClick();});
      assert.equal(globalThis.lastSaveSession,originalSession);
      await act(async()=>globalThis.liveMicListener({payload:{
        event:'save-confirmed',session:originalSession,request:globalThis.lastSaveRequest}}));
      assert(!by(record).props.disabled && !micSession);
      await press(record);
      const following=micSession;
      assert(following && following!==originalSession);
      const guard=()=>by({'aria-labelledby':'live-close-title'});
      await act(async()=>globalThis.liveCloseListener({}));
      await act(async()=>guard().findAllByType('button').find(b=>b.children.includes('停止')).props.onClick());
      assert.equal(micSession,null);
      assert.equal(guard().findAllByType('button').length,1,'Cannot discard a pending save');
      await act(async()=>{failFirst(Error('controlled storage failure'));});
      assert(many({className:'live-recording-result'}).some(row=>
        row.findByType('span').children.includes('保存失败。')));
      await act(async()=>guard().findAllByType('button').find(b=>b.children.includes('放弃本段')).props.onClick());
      assert.equal(globalThis.liveCloseDecisions.at(-1),following);
      assert.equal(many({className:'live-recording-result'}).length,1);
      console.log('Windows: stopped the next meeting via the close dialog, a failed earlier save remained recoverable, and discard affected only the next meeting.');
      bridge.invoke=original;
      // Use the meeting card, not the legacy single-source selector.
      globalThis.liveCloseDecisions=[];
      await act(async()=>globalThis.liveCloseListener({}));
      const exit=()=>by({'aria-labelledby':'live-close-title'});
      const trySave=()=>act(async()=>exit().findAllByType('button').find(b=>b.children.includes('保存')).props.onClick());
      globalThis.liveSaveFailure='recording_name_taken';
      await trySave();
      assert(exit().findByProps({role:'alert'}).children.includes('已有同名文件，请更换文件名。'));
      assert.equal(globalThis.lastSaveSession,originalSession);
      globalThis.liveSaveFailure=true;
      await trySave();
      assert(exit().findByProps({role:'alert'}).children.includes('保存失败。'));
      assert(exit().findByProps({role:'alert'}).children.includes('请检查保存位置。'));
      globalThis.liveSaveFailure=false;
      globalThis.liveSaveTarget=null;
      await trySave();
      assert.deepEqual(globalThis.liveCloseDecisions,[]);
      assert.equal(globalThis.lastSaveSession,originalSession);
      const prepares=recordingChecks.length;
      globalThis.liveSaveTarget={path:'D:/Test/Meeting.mp3',hasTimedText:true};
      await trySave();
      assert.equal(globalThis.lastSaveSession,originalSession);
      assert.deepEqual(globalThis.liveCloseDecisions,[null]);
      assert.equal(recordingChecks.length,prepares);
      assert.deepEqual(by({className:'live-result-files'}).findAllByType('bdi').map(n=>n.children.join('')),['Meeting.mp3','Meeting.srt']);
      console.log('Meeting exit: failed save, cancelled retry and paired success on the same session. No extra capture.');
      console.log('Meeting: device first, two tray apps retained, exited launch blocked, same-name replacement unchecked, remaining inputs intact.');
      await act(async()=>live.unmount());
      console.log('Meeting picker: 3 explicit sources, overlap and mic warnings, no auto-start, exact request, cancellation intact.');
      return;
    }
    const launchAt=seconds=>'app:37'+seconds+':'+(BigInt(new Date(2026,0,6,11,24,seconds).getTime())+11644473600000n)*10000n;
    const browserRows=[12,48].map(s=>({id:launchAt(s),label:'Google Chrome',kind:'application',active:0}));
    const originalInputs=playbackDevices;
    playbackDevices=[...originalInputs,...browserRows];
    const refreshApps=()=>act(async()=>source().props.onFocus());
    await refreshApps();
    const browserText=i=>source().findByProps({value:browserRows[i].id}).children.join('');
    assert.match(browserText(0),/Google Chrome.*11:24:12.*启动/);
    assert.match(browserText(1),/Google Chrome.*11:24:48.*启动/);
    await pick(browserRows[1].id);
    playbackDevices=[{...browserRows[1],active:1},browserRows[0],...originalInputs];
    await refreshApps();
    assert.equal(source().props.value,browserRows[1].id);
    assert.match(by({id:'playback-scope'}).children.join(''),/11:24:48.*所有窗口和标签页/);
    assert.equal(recordingChecks.length,0);
    playbackDevices=[...originalInputs,browserRows[0]];
    trayApps.add(browserRows[1].id);
    await refreshApps();
    assert.equal(source().props.value,browserRows[1].id,'The exact app is still running in the tray');
    assert.equal(options().filter(id=>id===browserRows[1].id).length,1);
    assert(!by({role:'switch'}).props.disabled,'A silent launch is eligible without a current audio session');
    assert.equal(recordingChecks.length,0);
    trayApps.clear();
    await refreshApps();
    assert.equal(source().props.value,'auto');
    assert(options().includes(browserRows[0].id) && !options().includes(browserRows[1].id));
    assert(by({role:'switch'}).props.disabled,'Never silently take over another process');
    assert(!live.root.findAllByType('button').some(btn=>btn.children.includes('重新选择')));
    if (process.argv.includes('--live-app-launch-only')) {
      await act(async()=>live.unmount());
      console.log('Application selection: silent launch retained in tray, replacement blocked, no automatic capture.');
      return;
    }
    const checkStatus=(control,expected)=>{
      const refs=control.props['aria-describedby'].split(' ');
      assert.equal(refs[0],'opencc-live-status');
      for(const id of refs)assert.equal(many({id}).length,1,'Broken status reference: '+id);
      const region=by({id:refs[0]});
      assert.equal(region.props.role,'status');
      assert.equal(region.props['aria-live'],'polite');
      assert.equal(region.props['aria-atomic'],'true');
      assert.equal(region.children.join(''),expected);
      assert(!region.findAllByProps({role:'timer'}).length);
      return region;
    };
    checkStatus(by({role:'switch'}),'已关闭');
    assert(by({role:'switch'}).props['aria-describedby'].includes('opencc-live-instruction'));
    const quiet=source().findByProps({value:'app:35:4300'});
    assert(!quiet.children.join('').includes('等待声音') && !quiet.props.disabled);
    await pick('app:35:4300');
    assert.equal(recordingChecks.length,0,'Choosing an idle app must not arm capture.');
    assert.equal(by({role:'switch'}).props.disabled,false);
    playbackDevices[0].active=1;
    await act(async()=>source().props.onFocus());
    assert.equal(source().props.value,'app:35:4300');
    assert.equal(options().filter(value=>value==='app:35:4300').length,1);
    assert.equal(by({id:'opencc-record-playback'}).props.checked,false);
    assert.equal(by({role:'switch'}).props['aria-checked'],false);
    const sourceActions=by({className:'live-source'}).findAll(n=>
      typeof n.type==='string' && ['button','select','input'].includes(n.type));
    assert.deepEqual(sourceActions.map(n=>n.props.id||n.props.role),
      ['opencc-live-source','opencc-record-playback','switch']);
    await choose('dictation');
    assert(!options().includes('file') && !options().includes('app:35:4300'));
    assert(!many({role:'switch'}).length);
    await pick('mic:physical-mic');
    assert(globalThis.hotRegistration);
    assert.equal(recordingChecks.length,0);
    const id=crypto.randomUUID();
    await act(async()=>globalThis.hotHandler({payload:{event:'start',session:id}}));
    assert(globalThis.hotMic && micSession===id);
    checkStatus(by({'data-live-action':'dictation'}),'正在听写');
    assert.equal(recordingChecks.at(-1).recordingDirectory,null);
    assert.equal(recordingChecks.at(-1).overlay.stop,'停止');
    assert.equal(by({'data-live-action':'dictation'}).children.join(''),'停止');
    await act(async()=>{globalThis.liveMicListener({payload:{event:'final',session:id,textOnly:true,dictation:'inserted'}});micSession=null;});
    await choose('meeting');
    assert(!globalThis.hotRegistration);
    assert.equal(source().props.value,'auto');
    assert(options().includes('mic:physical-mic') && options().includes('app:35:4300') && !options().includes('url'));
    const meetingScope=()=>by({id:'live-meeting-save'}).children.join('');
    assert.match(meetingScope(),/线上会议.*现场会议/);
    assert(!by({id:'opencc-live-status'}).children.length);
    await pick('app:35:4300');
    assert.match(meetingScope(),/未选择麦克风/);
    await pick('render:headset');
    assert.match(by({id:'playback-scope'}).children.join(''),/系统声音包含通知音/);
    assert.match(meetingScope(),/可能录不到你的发言/);
    await pick('mic:physical-mic');
    assert.match(meetingScope(),/不另录系统声音/);
    assert.equal(many({className:'live-instruction',role:'status'}).filter(n=>n.children.includes('选择声音来源')).length,0);
    const record={'data-live-action':'meeting'};
    assert.equal(by(record).props.disabled,false);
    assert.equal(by(record).children.join(''),'开始');
    assert.equal(recordingChecks.length,1);
    recordingPrep='pending';
    await press(record);
    const cancelButtons=live.root.findAllByType('button').filter(b=>b.children.includes('取消'));
    assert.equal(cancelButtons.length,1,'Only one action can cancel meeting preparation.');
    assert.equal(cancelButtons[0].props['data-live-action'],'meeting');
    const stoppedOperation=recordingChecks.at(-1).operation;
    await press(record);
    await act(async()=>finishRecordingPrep(true));
    assert.equal(micSession,null,'A late prepare result cannot reopen a cancelled meeting.');
    assert(cancelledDownloads.includes(stoppedOperation));
    recordingPrep='ok';
    await press(record);
    const take=micSession;
    assert(take && !globalThis.hotMic && recordingChecks.at(-1).overlay);
    assert.equal(recordingChecks.at(-1).overlay.meeting,'录音中');
    await act(async()=>globalThis.liveMicListener({payload:{event:'recording',session:take,frames:48000*3675,sampleRate:48000}}));
    assert.equal(by({role:'timer'}).children.join(''),'1:01:15');
    assert.equal(by({role:'timer'}).props['aria-live'],'off');
    checkStatus(by(record),'录音中');
    assert.equal(by(record).children.join(''),'停止');
    assert.equal(recordingChecks.at(-1).overlay.stop,by(record).children.join(''));
    await act(async()=>globalThis.liveCloseListener({}));
    const exitDialog=live.root.findByProps({'aria-labelledby':'live-close-title'});
    assert(exitDialog.findAllByType('button').some(node=>node.children.includes('停止')));
    await act(async()=>exitDialog.props.onCancel({preventDefault(){}}));
    assert(by(record).props['aria-describedby'].includes('live-meeting-save'));
    assert.equal(recordingChecks.at(-1).recordingDirectory,recording.directory);
    await choose('video');
    assert(dialogMock.open && selected('meeting'));
    assert.equal(by({'aria-labelledby':'live-change-title'}).findAllByType('button')[1].children.join(''),'停止');
    const dialog=()=>by({'aria-labelledby':'live-change-title'});
    await act(async()=>dialog().props.onCancel({preventDefault(){}}));
    assert.equal(micSession,take);
    await choose('video');
    await act(async()=>dialog().findAllByType('button')[1].props.onClick());
    assert(selected('video') && !micSession);
    assert.equal(source().props.value,'app:35:4300');
    assert.equal(many({className:'live-transcript'}).length,0);
    const warning={id:'live-previous-take'};
    const syncAudio=checked=>act(async()=>by({id:'opencc-record-playback'}).props.onChange({target:{checked}}));
    assert(by({id:'scene-unsaved-meeting'}).children.includes('未保存的录音'));
    assert.equal(many(warning).length,0,'Caption-only playback cannot replace a recording');
    await syncAudio(true);
    assert(by(warning).children.includes('开始下次录音后，未保存的内容将清除。'));
    assert(by(warning).findByType('span').children.includes('会议录音实时转录'));
    assert(by({role:'switch'}).props['aria-describedby'].includes(warning.id));
    assert.equal(many({className:'live-transcript'}).length,0);
    await syncAudio(false);
    assert.equal(many(warning).length,0);
    await choose('meeting');
    assert.equal(many({className:'live-transcript'}).length,1);
    const failedTake=by({className:'live-transcript'}).findByType('button');
    globalThis.liveSaveFailure=true;
    await act(async()=>failedTake.props.onClick());
    globalThis.liveSaveFailure=false;
    assert.equal(globalThis.lastSaveSession,take);
    await choose('video');
    await syncAudio(true);
    assert.equal(many(warning).length,0,'Failed saves stay protected');
    assert(by({id:'scene-unsaved-meeting'}).children.includes('保存失败。'));
    globalThis.liveSaveTarget={path:'D:/Saved/partial.mp3',hasTimedText:false,subtitlePending:true};
    await choose('meeting');
    await act(async()=>by({className:'live-transcript'}).findByType('button').props.onClick());
    await choose('video');
    assert(by({id:'scene-unsaved-meeting'}).children.includes('录音已保存，字幕未保存。'));
    assert.equal(many(warning).length,0);
    globalThis.liveSaveTarget=null;
    assert(!micSession);
    await syncAudio(false);
    await choose('meeting');
    assert.equal(many({className:'live-transcript'}).length,1);
    console.log('Cross-scene draft: origin marked, warning only for a replacing recording, failed save protected.');
    assert.equal(source().props.value,'mic:physical-mic');
    assert(!JSON.stringify([...storage]).includes('app:35:4300'));
    assert.equal(JSON.parse(storage.get(pref)).selected,'meeting');
    await act(async()=>live.unmount());
    await mount();
    assert(selected('meeting') && source().props.value==='mic:physical-mic');
    assert(!micSession && !globalThis.hotRegistration && !pendingDownload && !lastLiveRequest);
    assert.equal(recordingChecks.length,3);
    await choose('video');
    await pick('app:35:4300');
    const captions={role:'switch'};
    const region=checkStatus(by(captions),'已关闭');
    assert.equal(by(captions).props.title,'开始');
    await press(captions);
    const activeId=micSession;
    assert(activeId && by(captions).props['aria-checked']);
    assert.equal(by(captions).props.title,'停止');
    assert.equal(recordingChecks.at(-1).overlay.stop,'停止');
    const sendText=session=>act(async()=>globalThis.liveMicListener({payload:{event:'text',session,activity:true}}));
    await sendText(take);
    assert.strictEqual(checkStatus(by(captions),'等待声音'),region);
    await sendText(activeId);
    assert.strictEqual(checkStatus(by(captions),'识别中'),region);
    assert.equal(by({id:'opencc-live-switch-label'}).children[0],'实时字幕');
    await press(captions);
    await sendText(activeId);
    assert.strictEqual(checkStatus(by(captions),'已关闭'),region);
    // An unacknowledged stop must never carry the requested scene into another take.
    await choose('meeting');
    await press(record);
    const pendingTake=micSession;
    assert(pendingTake && pendingTake!==take);
    const bridge=window.__TAURI_INTERNALS__;
    const send=bridge.invoke;
    const stops=[];
    bridge.invoke=(cmd,args)=>{
      if(cmd!=='stop_live_microphone')return send(cmd,args);
      assert.equal(args.session,pendingTake);
      return new Promise((resolve,reject)=>stops.push({resolve,reject}));
    };
    await choose('video');
    await act(async()=>dialog().findAllByType('button')[1].props.onClick());
    assert.equal(stops.length,1);
    assert.equal(by({id:'live-change-title'}).children.join(''),'正在停止…');
    const deliver=event=>act(async()=>globalThis.liveMicListener({payload:{event,session:pendingTake}}));
    await deliver('stop-failed');
    assert(selected('meeting') && !dialogMock.open);
    assert.equal(by(record).children.join(''),'停止');
    assert.equal(by(record).props.disabled,false);
    assert(by({'data-scene':'video'}).props.disabled);
    await press(record);
    assert.equal(stops.length,2);
    await act(async()=>stops[0].reject(new Error('delayed failure')));
    checkStatus(by(record),'正在停止…');
    await deliver('saving');
    checkStatus(by(record),'正在定稿…');
    assert.equal(recordingChecks.at(-1).overlay.finalizing,'正在定稿…');
    await deliver('stop-failed');
    await deliver('recording');
    checkStatus(by(record),'正在定稿…');
    assert(by(record).props.disabled);
    assert.equal(stops.length,2);
    await act(async()=>send('stop_live_microphone',{session:pendingTake}));
    assert(selected('meeting') && !micSession);
    assert.equal(by(record).children.join(''),'开始');
    await act(async()=>stops[1].reject(new Error('late dispatch failure after final')));
    await deliver('stop-failed');
    assert.equal(by(record).children.join(''),'开始');
    assert(!live.root.findAllByType('button').some(n=>n.children.includes('重试')));
    assert(selected('meeting') && !dialogMock.open);
    bridge.invoke=send;
    const lower=by({className:'live-models-and-results'}).findAllByType('section');
    assert(lower[0].props.className.includes('live-processing'));
    assert(lower.some(n=>n.props.className==='live-transcript'));
    console.log('Stop retry: same take only, no stale switch or retry, final wins over late dispatch.');
    await act(async()=>live.unmount());
    console.log('Accessibility: linked status across three scenes, timer excluded, stale session text ignored.');
    console.log('Scenes: single cancel during prep, no late start, three explicit cards, isolated inputs, opt-in shortcut, meeting overlay without insertion, cancel/stop before switch, result ownership, idle reopen.');
    return;
  }
  if(process.argv.includes('--live-language-picks-only') || process.argv.includes('--live-picker-copy-only')){
    const {uiLocaleOptions,createUiTranslator}=await import('./src/ui-locale.mjs');
    const strings=require('./src/ui-resources.json');
    for(const {value} of uiLocaleOptions){
      const {t,fallbacks}=createUiTranslator(null,value);
      for(const key of ['听看音视频','光标听写','会议录音实时转录','推荐','模型对比','自动识别','请选择「自动识别」。','请指定识别语言。','此模型不支持{0}。',
                        '按语言查看','25 种语言合计','原版模型 · 离线','官方字错率','官方词错率',
                        '录音已保存，字幕未保存。','重试保存','正在保存字幕…','关闭',
                        '开始','停止','取消','加载模型','识别中','正在听写','录音中','等待声音','正在停止…',
                        '未保存的录音','无法读取未保存的录音。','包含所选应用所有窗口和标签页的声音。','未收到声音，未生成录音。','正在生成字幕…','录音已停止，正在处理音频…','正在生成字幕，可先选择保存位置。','声音来源已断开。','实时字幕组件不可用。','修复安装…','请重新运行当前版本的 OpenCC Setup。','重试','按一次开始，再按一次停止','设置未更改。','正在读取模型目录','无法读取字幕模型。']){
        assert(strings[value][key]?.trim(),value+' '+key);
        assert.equal(t(key),strings[value][key]);
      }
      assert.equal(t('推荐'),t('推荐（').replace(/[(（]$/u,'').trim(),value);
      for(const action of ['实时字幕','实时听写','录音']){
        const copy=t('从{0}换成{1}？'+action+'会停止。');
        assert.deepEqual(copy.match(/\{\d+\}/g)?.sort(),['{0}','{1}'],value);
      }
      assert.deepEqual([...fallbacks],[],value);
    }
    console.log('Live picker and scene-change copy: '+uiLocaleOptions.length+' interface languages');
    if(process.argv.includes('--live-picker-copy-only'))return;
  }
  if(process.argv.includes('--live-language-picks-only')){
    liveRequested=true; streaming=null;liveDownloadEnabled=true;
    const original=window.__TAURI_INTERNALS__.invoke;
    const tags=[...fs.readFileSync(path.join(__dirname,'../../../integrations/streaming/nemotron_languages.def'),'utf8')
      .matchAll(/^OPENCC_NEMOTRON_LANGUAGE\("([^"]+)"/gm)].map(m=>m[1]);
    assert.equal(tags.length,32);
    let live,mac,resolveCatalogue;
    window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{
      if(cmd==='streaming_models' && resolveCatalogue===null)
        return new Promise(resolve=>{resolveCatalogue=resolve;});
      if(cmd==='streaming_models')return reference.configurations.map(({id,name,precision})=>({
        id,name,precision,devices:mac?['metal']:['cpu','cuda'],hasCachedWeights:false,
        languages:id===nemotron?tags:id==='orukeet'?['auto']:qwenLanguages
      }));
      return original(cmd,args);
    };
    for(mac of [false,true]){
      const key='opencc.live.processing.v1';
      storage.delete(key);
      storage.set('opencc.live.ui-language.v1','zh-Hans');
      const candidate=await buildEntry(false,mac?'../../../macos/shared/ui/src/main.jsx':'src/main.jsx');
      const mount=()=>act(async()=>{live=Renderer.create(React.createElement(candidate.DesktopEntry));});
      const select=label=>live.root.findAllByType('label').find(node=>node.children[0]===label).findByType('select');
      const change=(label,value)=>act(async()=>select(label).props.onChange({target:{value}}));
      const pick=()=>select('识别模型').props.value;
      resolveCatalogue=null;
      await mount();
      const screen=()=>JSON.stringify(live.toJSON());
      assert(screen().includes('正在读取模型目录'));
      assert(!screen().includes('此版本暂不支持'));
      await act(async()=>{resolveCatalogue([]);});
      assert(screen().includes('无法读取字幕模型。'));
      const retry=live.root.findAllByType('button').filter(n=>n.children.includes('重试'));
      assert.equal(retry.length,1);
      assert(!retry[0].props.disabled);
      await act(async()=>retry[0].props.onClick());
      assert(!screen().includes('无法读取字幕模型。'));
      assert(!micSession && !pendingDownload && !storage.has(key));
      const videoCard=live.root.findByProps({'data-scene':'video'});
      assert.deepEqual(videoCard.findByProps({id:videoCard.props['aria-labelledby']}).children,['听看音视频']);
      const disclosure=live.root.findByProps({className:'live-models'});
      assert.equal(disclosure.type,'details');assert(!disclosure.props.open);
      assert(disclosure.findAllByType('summary')[0].children.includes('模型对比'));
      const languages=select('源语言').findAllByType('option').map(o=>o.props.value);
      for(const locale of ['en','es','fr','pt','ar','ja','ko','zh-CN','yue','auto'])assert.equal(languages.filter(v=>v===locale).length,1,locale);
      assert(!languages.some(v=>v!=='zh-CN' && v.includes('-')),'No duplicate regional prompts');
      assert(!JSON.stringify(live.toJSON()).includes('英语（英国）'));
      assert(!JSON.stringify(live.toJSON()).includes('英语（美国）'));
      const choice=()=>select('识别模型').findAllByType('option');
      assert.equal(choice().length,5);
      assert.equal(choice().filter(n=>n.children.join('').includes('推荐')).length,1);
      assert(choice().find(o=>o.props.value===pick()).children.join('').includes('推荐'));
      await change('识别模型',nemotron);
      await change('源语言','zh-CN');
      await change('识别模型',qwen);
      await change('源语言','fr');
      await change('识别模型','qwen3-asr-1.7b');
      // Ukrainian routes to Nemotron. Rumble lists it upstream, but the
      // pinned config and current native prompt table do not accept it.
      await change('源语言','uk');
      assert.equal(pick(),nemotron);
      const rumbleGroup=select('识别模型').findAllByType('optgroup').find(group=>
        group.findAllByType('option').some(item=>item.props.value==='rumble-2-flash'));
      assert(rumbleGroup.props.label.endsWith(' · 此版本暂不支持'));
      assert(!rumbleGroup.findAllByType('option').some(item=>item.props.value===qwen));
      assert(!languages.includes('mt') && !languages.includes('af'));
      assert(!micSession && !pendingDownload);
      await change('源语言','en');
      assert.equal(pick(),nemotron);
      if(!mac){await change('设备','cpu');assert.equal(pick(),nemotron);}
      await change('源语言','zh-CN');assert.equal(pick(),qwen);
      await act(async()=>live.unmount());
      await mount();assert.equal(select('源语言').props.value,'zh-CN');assert.equal(pick(),qwen);
      await change('源语言','fr');assert.equal(pick(),'qwen3-asr-1.7b');
      const comparison=()=>live.root.findByProps({className:'live-models'});
      const compared=()=>comparison().findAllByType('tr').filter(row=>row.props['data-model-id']);
      assert.equal(select('识别模型').findByType('optgroup').props.label,'请选择「自动识别」。');
      const autoRow=()=>compared().find(row=>row.props['data-model-id']==='orukeet');
      assert(autoRow().findByProps({'data-field':'quality'}).findByType('strong').children.includes('5.01%'));
      assert.equal(autoRow().findAllByProps({className:'live-language-scores'}).length,0);
      await act(async()=>comparison().findByType('select').props.onChange({target:{value:'speed'}}));
      assert.equal(compared().filter(row=>row.props['data-rank']).length,2);
      await change('源语言','auto');assert.equal(pick(),'orukeet');
      assert.equal(choice().length,5);
      assert.equal(choice()[0].props.value,'orukeet');
      const specific=select('识别模型').findByType('optgroup');
      assert.equal(specific.props.label,'请指定识别语言。');
      assert.equal(specific.findAllByType('option').filter(o=>!o.props.disabled).length,4);
      assert.equal(compared()[0].props['data-model-id'],'orukeet');
      const scores=autoRow().findByProps({className:'live-language-scores'});
      assert(!scores.props.open);
      assert.equal(scores.findAllByProps({role:'rowheader'}).length,25);
      assert.deepEqual(scores.findByProps({'data-language':'fr'}).findAllByProps({role:'cell'}).map(n=>n.children[0]),['5.01%','1.7%']);
      assert(autoRow().findByProps({'data-field':'quality'}).findByType('strong').children.includes('9.85%'));
      assert.equal(compared().length,5);
      assert(compared().every(row=>!row.props['data-rank'] && row.findByProps({'data-field':'speed'})));
      assert.equal(comparison().findAllByType('select').length,0);
      await change('源语言','en');assert.equal(pick(),nemotron);
      assert.equal(comparison().findByType('select').props.value,'catalogue');
      assert(!JSON.parse(storage.get(key)).modelsByLanguage.auto);
      await act(async()=>live.unmount());
      storage.set(key,JSON.stringify({device:mac?'metal':'cpu',language:'en-GB',modelId:nemotron}));
      await mount();
      assert.equal(select('源语言').props.value,'en');assert.equal(pick(),nemotron);
      assert.equal(recordingChecks.length,0);assert.equal(settingsWrites.length,0);assert(!pendingDownload);
      await act(async()=>live.unmount());
      console.log((mac?'macOS':'Windows')+' one folded comparison, '+languages.length+' language choices, suggestions, explicit overrides, relaunch and en-GB migration; no preparation or capture.');
    }
    return;
  }
  if(process.argv.includes('--live-profile-draft-only')){
    liveRequested=true;streaming=null;modelCache={[qwen]:qwenWeights,[nemotron]:nemotronWeights};
    const candidate=await buildEntry(false);
    let live;
    await act(async()=>{live=Renderer.create(React.createElement(candidate.DesktopEntry));});
    const select=label=>live.root.findAllByType('label').find(node=>node.children[0]===label).findByType('select');
    const row=()=>live.root.findByProps({'data-model-id':qwen});
    const change=async(label,value)=>act(async()=>select(label).props.onChange({target:{value}}));
    const toggle=async()=>act(async()=>live.root.findByProps({role:'switch'}).props.onClick());
    await change('源语言','ja');
    await change('设备','gpu');
    assert(select('识别模型').props.value);
    assert.equal(live.root.findByProps({role:'switch'}).props.disabled,true);
    await change('识别模型',qwen);
    assert.equal(row().props['data-current'],true);
    assert.equal(settingsWrites.length,0,'Choosing settings must not prepare resources.');
    assert.equal(liveRequests.length,0);
    assert.equal(streaming,null);
    await act(async()=>live.unmount());
    await act(async()=>{live=Renderer.create(React.createElement(candidate.DesktopEntry));});
    assert.equal(select('源语言').props.value,'ja');
    assert.equal(select('设备').props.value,'gpu');
    assert.equal(select('识别模型').props.value,qwen);
    assert.equal(storage.has('opencc.processing.v1'),false);
    await toggle();
    assert.deepEqual(settingsWrites,[{modelId:qwen,language:'ja',device:'cuda'}]);
    await toggle();
    await change('源语言','en');
    await change('识别模型',nemotron);
    assert.equal(settingsWrites.length,1);
    await toggle();
    assert.deepEqual(settingsWrites[1],{modelId:nemotron,language:'en',device:'cuda'});
    assert.equal(streaming.nativeLanguage,'en-US');
    await toggle();
    await change('源语言','en-GB');
    assert.equal(streaming.nativeLanguage,'en-US');
    assert.equal(settingsWrites.length,2);
    await change('源语言','auto');
    assert.equal(select('识别模型').props.value,'orukeet','Automatic language uses only a compatible model');
    assert(!select('识别模型').findByProps({value:'orukeet'}).props.disabled);
    await change('源语言','en-GB');
    assert.equal(select('识别模型').props.value,nemotron,'Returning to a supported locale preserves the explicit choice');
    assert.equal(settingsWrites.length,2);
    await act(async()=>live.unmount());
    console.log('OpenCC Live form retained separately. Exact language, model and CUDA applied only on Start.');
    return;
  }
  const appleShortcut=process.argv.includes('--live-mac-shortcut-only');
  if(appleShortcut || process.argv.includes('--live-shortcut-only')){
    const pref='opencc.live.dictation.shortcut.v1';
    const saved=()=>JSON.parse(storage.get(pref)??'null');
    streaming={version:1,modelId:qwen,weights:qwenWeights,language:'en',device:'cpu',precision:'INT8'};
    modelCache[qwen]=qwenWeights;
    liveRequested=true;
    storage.set('opencc.live.ui-language.v1','zh-Hans');
    storage.set('opencc.live.scenes.v1',JSON.stringify({selected:'dictation',sources:{dictation:'mic:physical-mic'}}));
    let deny=appleShortcut;
    const accessCalls=[],onFocus=new Set();
    const returnFromPrivacy=()=>act(async()=>{ for(const fn of [...onFocus])fn(); });
    if(appleShortcut){
      streaming.device='metal';
      microphoneList=[{id:'input:12:verified',label:'USB Microphone',kind:'microphone',default:true}];
      storage.set('opencc.live.scenes.v1',JSON.stringify({selected:'dictation',sources:{dictation:'mic:'+microphoneList[0].id}}));
      storage.set('opencc.live.processing.v1',JSON.stringify({modelId:qwen,language:'en',device:'metal'}));
      window.addEventListener=(name,fn)=>{if(name==='focus')onFocus.add(fn);};
      window.removeEventListener=(name,fn)=>{if(name==='focus')onFocus.delete(fn);};
      const original=window.__TAURI_INTERNALS__.invoke;
      window.__TAURI_INTERNALS__.invoke=async (cmd,args)=>{
        if(cmd==='set_live_shortcut' && args.shortcut){
          accessCalls.push(args.requestAccess===true);
          if(deny)throw 'dictation_access';
        }
        const data=await original(cmd,args);
        return cmd==='streaming_models'?data.map(item=>({...item,devices:['metal']})):data;
      };
    }
    const candidate=await buildEntry(false,appleShortcut?'../../../macos/shared/ui/src/main.jsx':undefined);
    let ui;
    await act(async()=>{ui=Renderer.create(React.createElement(candidate.DesktopEntry),
      {createNodeMock:n=>n.type==='dialog'?dialogMock:null});});
    const find=props=>ui.root.findByProps(props);
    const section=()=>find({className:'live-shortcut'});
    const click=button=>act(async()=>button.props.onClick());
    const capture=()=>section().findByProps({'aria-pressed':false});
    const suggested=()=>section().findAllByType('button').find(b=>b.children.includes('使用'));
    const bound=()=>ui.root.findAllByType('kbd').map(n=>n.children.join(''));
    const type=async(key,mods={})=>{
      await click(capture());
      const field=section().findByProps({'aria-pressed':true});
      assert(field.children.includes('按下组合键'));
      await act(async()=>field.props.onKeyDown({key,code:'Key'+key,...mods,preventDefault(){},stopPropagation(){}}));
    };
    await click(find({'aria-label':'设置'}));
    assert.equal(saved(),null);
    assert.equal(shortcutWrites.length,0);
    await type('Escape');
    await type('A');
    assert.equal(section().findAllByProps({role:'alert'}).length,1);
    if(appleShortcut){
      await click(suggested());
      assert.equal(saved(),null);
      assert(section().findByProps({role:'alert'}).children.join('').includes('辅助功能'));
      await returnFromPrivacy();
      assert.equal(saved(),null);
      assert.deepEqual(accessCalls,[true,false]);
      dialogMock.close();
      await act(async()=>find({className:'app-settings-dialog'}).props.onClose());
      deny=false;
      await returnFromPrivacy();
      assert.equal(saved(),null,'Closing Settings abandoned the unconfirmed key');
      assert.deepEqual(accessCalls,[true,false]);
      await click(find({'aria-label':'设置'}));
      deny=true;
      await type('D',{metaKey:true,ctrlKey:true,shiftKey:true});
      deny=false;
      await returnFromPrivacy();
      await returnFromPrivacy();
      assert.deepEqual(accessCalls,[true,false,true,false]);
      assert.equal(section().findAllByProps({role:'alert'}).length,0);
      assert(!micSession && !recordingChecks.length);
      assert.deepEqual(bound(),['⌃⇧⌘D']);
      assert.deepEqual(saved(),{key:68,modifiers:14,hold:false,record:false});
      reservedShortcut=74;
      await type('J',{metaKey:true,shiftKey:true});
      assert.deepEqual(bound(),['⌃⇧⌘D']);
      assert.equal(section().findAllByProps({role:'alert'}).length,1);
      reservedShortcut=null;
      await type('J',{metaKey:true,shiftKey:true});
      assert.deepEqual(bound(),['⇧⌘J']);
      await act(async()=>section().findByType('select').props.onChange({target:{value:'hold'}}));
      await act(async()=>section().findByType('input').props.onChange({target:{checked:true}}));
      assert.deepEqual(saved(),{key:74,modifiers:12,hold:true,record:true});
      await click(section().findAllByType('button').find(b=>b.children.includes('清除')));
      assert.equal(globalThis.hotRegistration,null);
      await click(suggested());
      assert.deepEqual(saved(),{key:68,modifiers:7,hold:false,record:false});
      assert(!micSession && !recordingChecks.length);
      await act(async()=>find({className:'app-settings-dialog'}).props.onClose());
      const pending=crypto.randomUUID();
      globalThis.pendingShortcut=pending;
      const shortcut=(event,session)=>act(async()=>globalThis.hotHandler({payload:{event,session}}));
      const state=()=>ui.root.findByType('output').children.join('');
      const count=accessCalls.length;
      await shortcut('access','');
      await returnFromPrivacy();
      assert.deepEqual(accessCalls.slice(count),[false]);
      assert(!micSession && !recordingChecks.length);
      console.log('Mac: settings return checks access without prompting, no capture, no repeated bind, abandoned selection ignored, saved key restored.');
      await shortcut('start',pending);
      assert.equal(micSession,pending);
      assert.equal(state(),'加载模型');
      await shortcut('cancel',pending);
      assert.equal(state(),'正在取消…');
      await act(async()=>{globalThis.liveMicListener({payload:{event:'cancelled',session:pending}});micSession=null;});
      delete globalThis.pendingShortcut;
      const id=crypto.randomUUID();
      await shortcut('start',id);
      await shortcut('cancel',pending);
      assert.equal(state(),'正在听写');
      await shortcut('stopping',id);
      assert.equal(state(),'正在停止…');
      assert.equal(micSession,id);
      assert.equal(recordingChecks.at(-1).recordingDirectory,null);
      assert.equal(recordingChecks.at(-1).overlay.waiting,'正在听写');
      assert.equal(micSource,microphoneList[0].id);
      await act(async()=>{
        globalThis.liveMicListener({payload:{event:'final',textOnly:true,dictation:'inserted',session:id,recordingIssue:''}});
        micSession=null;
      });
      assert(!micSession && !ui.root.findAllByProps({'data-live-action':'dictation'}).length);
      assert(!JSON.stringify(ui.toJSON()).includes('录音和字幕已保存。'));
      await act(async()=>ui.unmount());
      assert.equal(globalThis.hotRegistration,null);
      console.log('Mac shortcut renderer: cancel before audio, stale cancel ignored, first packet before dictation, finalize on stop, opt-in, access denial, Cmd capture, conflict rollback, hold, recording opt-in, clear, text-only reset, exact mic, no recording directory, disarm.');
      return;
    }
    await type('D',{metaKey:true,ctrlKey:true,shiftKey:true});
    assert.equal(shortcutWrites.length,0);
    await click(suggested());
    const first={key:89,modifiers:6,hold:false,record:false};
    assert.deepEqual(saved(),first);
    assert.deepEqual(globalThis.hotRegistration,first);
    assert.deepEqual(bound(),['Ctrl + Shift + Y']);
    reservedShortcut=74;
    await type('J',{ctrlKey:true,shiftKey:true});
    assert.equal(section().findAllByProps({role:'alert'}).length,1);
    assert.deepEqual(saved(),first);
    assert.deepEqual(globalThis.hotRegistration,first);
    assert.deepEqual(bound(),['Ctrl + Shift + Y']);
    assert(ui.root.findAll(n=>n.type==='p' && n.children.includes('不保存录音')).length);
    await type('Escape');
    assert.deepEqual(bound(),['Ctrl + Shift + Y']);
    reservedShortcut=null;
    await type('J',{ctrlKey:true,shiftKey:true});
    assert.deepEqual(bound(),['Ctrl + Shift + J']);
    assert.equal(section().findAllByProps({role:'alert'}).length,0);
    const option=()=>section().findByType('select');
    await act(async()=>option().props.onChange({target:{value:'hold'}}));
    await act(async()=>section().findByType('input').props.onChange({target:{checked:true}}));
    assert.deepEqual(saved(),{key:74,modifiers:6,hold:true,record:true});
    assert.deepEqual(globalThis.hotRegistration,saved());
    await click(section().findAllByType('button').find(b=>b.children.includes('清除')));
    assert.equal(globalThis.hotRegistration,null);
    assert.equal(saved(),null);
    assert.deepEqual(bound(),[]);
    await click(suggested());
    assert.deepEqual(saved(),first,'Restoring must not restore recording consent');
    dialogMock.close(); // Native close clears dialog.open before firing the close event.
    await act(async()=>find({className:'app-settings-dialog'}).props.onClose());
    await click(find({'data-scene':'video'}));
    assert.equal(globalThis.hotRegistration,null);
    assert.deepEqual(saved(),first);
    reservedShortcut=first.key;
    await click(find({'data-scene':'dictation'}));
    assert.equal(globalThis.hotRegistration,null);
    assert.deepEqual(bound(),[]);
    assert.deepEqual(saved(),first);
    await act(async()=>globalThis.hotHandler({payload:{event:'start',session:'stale-press'}}));
    assert.equal(globalThis.hotDismissed,'stale-press');
    await click(find({'aria-label':'设置'}));
    const attempts=shortcutWrites.length;
    const retry=()=>section().findAllByType('button').find(b=>b.children.includes('重试'));
    await click(retry());
    assert.equal(shortcutWrites.length,attempts+1,'no automatic retries');
    assert.deepEqual(bound(),[]);
    reservedShortcut=null;
    await click(retry());
    assert.equal(shortcutWrites.length,attempts+2);
    assert.equal(retry(),undefined);
    assert.deepEqual(saved(),first);
    assert.deepEqual(globalThis.hotRegistration,first);
    assert.deepEqual(bound(),['Ctrl + Shift + Y']);
    assert.equal(micSession,null);
    assert.equal(recordingChecks.length,0);
    assert(!ui.root.findAllByProps({'data-live-action':'dictation'}).length);
    await act(async()=>ui.unmount());
    assert.equal(globalThis.hotRegistration,null);
    console.log('Live shortcut UI: opt-in, invalid/Meta/Escape, conflict keeps active label, replacement, hold, recording, clear, text-only restore, source disarm, occupied key on return, stale press dismissed, manual retry only, unmount disarm. Off throughout.');
    return;
  }
  if(process.argv.includes('--live-default-input-only')){
    streaming={version:1,modelId:qwen,weights:qwenWeights,language:'en',device:'cpu',precision:'INT8'};
    modelCache[qwen]=qwenWeights;
    liveRequested=true;
    storage.set('opencc.live.ui-language.v1','zh-Hans');
    storage.set('opencc.live.dictation.shortcut.v1',JSON.stringify({key:74,modifiers:6,hold:false}));
    const scenesKey='opencc.live.scenes.v1';
    const remembered=()=>JSON.parse(storage.get(scenesKey)).sources.dictation;
    storage.set(scenesKey,JSON.stringify({selected:'dictation',sources:{dictation:'default'}}));
    storage.set('opencc.live.processing.v1',JSON.stringify({modelId:qwen,language:'en',device:'cpu'}));
    const candidate=await buildEntry(false);
    let ui;
    const mount=()=>act(async()=>{ui=Renderer.create(React.createElement(candidate.DesktopEntry));});
    const source=()=>ui.root.findByProps({id:'opencc-live-source'});
    const pressKey=()=>globalThis.hotHandler({payload:{event:'start',session:crypto.randomUUID()}});
    const choose=async key=>{
      const row=source().findAllByType('option').find(i=>i.props.value===key&&!i.props.disabled);
      assert(row && row.children.join('').includes('USB Microphone'));
      assert(!row.children.join('').includes('physical-mic'));
      await act(async()=>source().props.onChange({target:{value:key}}));
      assert.equal(remembered(),key);
      assert(!micSession);
      assert(globalThis.hotRegistration);
    };
    const refresh=()=>act(async()=>globalThis.endpointNotice({}));
    const blocked=async()=>{
      assert.equal(remembered(),'default');
      assert(!ui.root.findAllByType('kbd').length);
      assert(!globalThis.hotRegistration && !micSession);
      const before=recordingChecks.length;
      await act(async()=>globalThis.hotHandler({payload:{event:'start',session:crypto.randomUUID()}}));
      assert.equal(recordingChecks.length,before);
      assert.equal(micSession,null);
    };
    const a=microphoneList[0],b={...a,id:'different-mic'};
    await mount();
    await blocked();
    await choose('default:physical-mic');
    await act(async()=>ui.unmount());
    await mount();
    assert.equal(source().props.value,'default:physical-mic');
    assert(globalThis.hotRegistration && !micSession);
    microphoneList=[{...a,default:0},b];
    await refresh();
    await blocked();
    microphoneList=[a];
    await refresh();
    await blocked();
    console.log('Default mic: legacy unbound, matching reopen, same-name replacement, return without re-arming.');
    await choose('default:physical-mic');
    recordingPrep='await-default-input';
    let pending;
    await act(async()=>{pending=pressKey();});
    assert.equal(recordingChecks[0].input,'default:physical-mic');
    microphoneList=[b];
    await refresh();
    await act(async()=>{finishRecordingPrep(true);await pending;});
    await blocked();
    assert.equal(micSource,null);
    console.log('Preparation: changed endpoint, stale success ignored, no start.');
    recordingPrep='ok';
    await choose('default:different-mic');
    const id=crypto.randomUUID();
    await act(async()=>globalThis.hotHandler({payload:{event:'start',session:id}}));
    assert.equal(micSession,id);
    assert.equal(micSource,'default:different-mic');
    assert.equal(recordingChecks.at(-1).recordingDirectory,null);
    await act(async()=>{
      micSession=null;
      globalThis.liveMicListener({payload:{event:'final',session:id,textOnly:true,recordingIssue:'source'}});
    });
    await blocked();
    await choose('mic:different-mic');
    microphoneList=[{...b,default:0},a];
    await refresh();
    assert.equal(source().props.value,'mic:different-mic');
    assert(globalThis.hotRegistration&&!micSession);
    await act(async()=>pressKey());
    assert.equal(micSource,'different-mic');
    assert.equal(recordingChecks.length,3);
    await act(async()=>{globalThis.liveMicListener({payload:{event:'cancelled',session:micSession}});micSession=null;});
    await act(async()=>ui.unmount());
    console.log('Explicit reselect binds B, source failure disarms, named device stays B after default changes.');
    return;
  }
  if(process.argv.includes('--live-output-loss-only')){
    streaming={version:1,modelId:qwen,weights:qwenWeights,language:'en',device:'cpu',precision:'INT8'};
    modelCache[qwen]=qwenWeights;
    liveRequested=true;
    const original={id:'render:a',kind:'output',label:'Headphones',preferred:1};
    playbackDevices=[original];
    storage.set('opencc.live.ui-language.v1','zh-Hans');
    storage.set('opencc.live.source.v1',original.id);
    storage.set('opencc.live.scenes.v1',JSON.stringify({selected:'video',sources:{video:original.id}}));
    const candidate=await buildEntry(false);
    let ui;
    await act(async()=>{ui=Renderer.create(React.createElement(candidate.DesktopEntry));});
    const source=()=>ui.root.findByProps({id:'opencc-live-source'});
    const record=()=>ui.root.findByProps({id:'opencc-record-playback'});
    const toggle=()=>ui.root.findByProps({role:'switch'});
    const result=()=>ui.root.findByProps({className:'live-recording-result'});
    const message=()=>result().findByType('span').children.join('').trim();
    const save=()=>act(async()=>ui.root.findAllByType('button').find(b=>b.children.includes('保存')).props.onClick());
    await act(async()=>record().props.onChange({target:{checked:true}}));
    const notice=globalThis.endpointNotice;
    assert.equal(typeof notice,'function');
    playbackDevices=[{...original,id:'render:b'}];
    await act(async()=>notice({}));
    assert.equal(source().props.value,original.id);
    assert(source().findByProps({value:original.id,disabled:true}));
    assert(toggle().props.disabled);
    assert.equal(toggle().props['aria-checked'],false);
    assert(!ui.root.findAllByProps({id:'opencc-record-playback'}).length);
    assert(JSON.stringify(ui.toJSON()).includes('声音来源已断开。'));
    playbackDevices=[original];
    await act(async()=>notice({}));
    assert(!toggle().props.disabled && !record().props.checked);
    assert(!micSession && recordingChecks.length===0);
    await act(async()=>record().props.onChange({target:{checked:true}}));
    holdInputScan=true;
    await act(async()=>notice({}));
    assert(finishInputScan);
    await act(async()=>toggle().props.onClick());
    const id=micSession;
    assert(id && micSource===original.id);
    assert.equal(recordingChecks[0].overlay.recognizing,'识别中');
    const indicator=()=>ui.root.findByProps({className:'live-recognition'}).props['data-active'];
    assert(!indicator(),'Generic ready cannot prove a non-silent signal');
    await act(async()=>globalThis.liveMicListener({payload:{event:'ready',session:'old',frames:480,sampleRate:48000,onset:true}}));
    assert(!indicator());
    await act(async()=>globalThis.liveMicListener({payload:{event:'ready',session:id,frames:480,sampleRate:48000,onset:true}}));
    assert(indicator());
    assert.equal(ui.root.findByProps({id:'opencc-live-status'}).children.join(''),'识别中');
    console.log('Onset: only current confirmed signal lights the indicator before text.');
    await act(async()=>globalThis.liveMicListener({payload:{event:'text',session:id,activity:true}}));
    assert(ui.root.findByProps({className:'live-recognition'}).props['data-active']);
    playbackDevices=[{...original,id:'render:b'}];
    await act(async()=>{
      micSession=null;
      globalThis.liveMicListener({payload:{event:'final',session:id,recordingIssue:'input',draft:true,hasTimedText:true,
        sampleRate:48000,frames:3160320,recordingPath:'D:/Captions/OpenCC Live sample.mp3'}});
    });
    holdInputScan=false;
    await act(async()=>finishInputScan());
    assert.equal(toggle().props['aria-checked'],false);
    assert(!ui.root.findByProps({className:'live-recognition'}).props['data-active']);
    assert(toggle().props.disabled && !ui.root.findAllByProps({id:'opencc-record-playback'}).length);
    assert.equal(source().props.value,'render:a');
    assert(source().findByProps({value:'render:a',disabled:true}));
    assert.equal(message(),'录音中断。');
    assert(result().findByProps({className:'live-duration'}).children.includes('01:05'));
    globalThis.liveSaveTarget=null;
    await save();
    assert.equal(message(),'录音中断。');
    await act(async()=>source().props.onChange({target:{value:'render:b'}}));
    assert(!toggle().props.disabled && !record().props.checked);
    await act(async()=>globalThis.liveMicListener({payload:{event:'ready',session:id,frames:1,sampleRate:48000}}));
    assert.equal(toggle().props['aria-checked'],false);
    globalThis.liveSaveTarget='D:/Captions/Recovered.mp3';
    await save();
    assert(message().includes('录音中断。') && message().includes('录音和字幕已保存。'));
    assert(result().findByProps({className:'live-result-length'}).children.includes('录音时长'));
    const saveAs=()=>ui.root.findAllByType('button').find(b=>b.children.includes('另存为…'));
    assert(!ui.root.findAllByType('button').some(b=>b.children.includes('保存')));
    globalThis.liveSaveTarget=null;
    await act(async()=>saveAs().props.onClick());
    assert(message().includes('录音和字幕已保存。'));
    globalThis.liveSaveFailure=true;
    await act(async()=>saveAs().props.onClick());
    globalThis.liveSaveFailure=false;
    assert(message().includes('另存失败。'));
    assert(!saveAs().props.disabled);
    assert.deepEqual(result().findAllByProps({dir:'ltr'}).map(x=>x.children.join('')),['Recovered.mp3','Recovered.srt']);
    console.log('Save As: after cancellation or failure, the original pair and duration remain visible without recapture.');
    assert.equal(recordingChecks.length,1);
    assert.equal(micSession,null);
    await act(async()=>ui.unmount());
    assert.equal(globalThis.endpointNotice,null);
    console.log('Windows endpoint notice: no focus change, stale same-name replacement blocked, consent cleared, no auto-start, listener released.');
    console.log('Output loss during a stale scan: off, no fallback to same-name device, duration retained, cancel and explicit reselection preserve Save, MP3 + SRT, no restart.');
    return;
  }
  if(process.argv.includes('--live-browser-only') || process.argv.includes('--live-mac-browser-only')){
    const macLink=process.argv.includes('--live-mac-browser-only');
    streaming={version:1,modelId:qwen,weights:qwenWeights,language:'en',device:macLink?'metal':'cpu',precision:'INT8'};
    modelCache[qwen]=qwenWeights;
    liveRequested=true;
    storage.set('opencc.live.ui-language.v1','zh-Hans');
    storage.set('opencc.live.source.v1','url');
    const key='opencc.live.browser.v1';
    const focusListeners=new Set();
    window.addEventListener=(event,fn)=>{if(event==='focus')focusListeners.add(fn);};
    window.removeEventListener=(event,fn)=>{if(event==='focus')focusListeners.delete(fn);};
    const edge={kind:'browser',id:'browser:edge',label:'Microsoft Edge',preferred:1,route:'browser:edge:new'};
    const inventory=macLink && process.env.OPENCC_TEST_MAC_BROWSERS
      ? JSON.parse(fs.readFileSync(process.env.OPENCC_TEST_MAC_BROWSERS,'utf8')) : null;
    const chrome=inventory
      ? inventory.find(item=>item.id==='browser:chrome')
      : {kind:'browser',id:'browser:chrome',label:'Google Chrome',route:'browser:chrome:app:35:784'};
    assert(chrome?.route && !chrome.busy);
    playbackDevices=inventory ?? [edge,chrome];
    if(macLink){
      const original=window.__TAURI_INTERNALS__.invoke;
      window.__TAURI_INTERNALS__.invoke=async (cmd,args)=>{
        if(cmd==='list_live_inputs')assert.deepEqual(args,{includeBrowsers:true});
        assert(!['list_live_hosts','fetch_url_media','request_live_host_media'].includes(cmd));
        const data=await original(cmd,args);
        return cmd==='streaming_models'?data.map(item=>({...item,devices:['metal']})):data;
      };
    }
    recording={directory:'D:/missing',available:false};
    recordingPrep='unsupported';
    const candidate=macLink ? await buildEntry(false,'../../../macos/shared/ui/src/main.jsx') : await buildEntry(false);
    let ui;
    const open=async()=>act(async()=>{ui=Renderer.create(React.createElement(candidate.DesktopEntry));});
    const close=async()=>act(async()=>ui.unmount());
    const field=()=>ui.root.findByProps({type:'url'});
    const browser=()=>ui.root.findByProps({className:'live-media'}).findByType('select');
    const pick=async value=>act(async()=>browser().props.onChange({target:{value}}));
    const enter=async value=>act(async()=>field().props.onChange({target:{value}}));
    const toggle=()=>ui.root.findByProps({role:'switch'});
    const off=()=>assert.equal(toggle().props['aria-checked'],false);
    const record=()=>ui.root.findByProps({id:'opencc-record-playback'});
    const keep=async checked=>act(async()=>record().props.onChange({target:{checked}}));
    const startStop=()=>act(async()=>toggle().props.onClick());
    const location=()=>ui.root.findAllByProps({id:'recording-location'}).length;
    const result=()=>ui.root.findAllByProps({className:'live-recording-result'}).length;
    const link='https://example.org/lesson?token=private';
    await open();
    await enter(link);
    assert.equal(browser().props.value,'','A system default is not consent.');
    assert.equal(storage.has(key),false);
    assert.equal(toggle().props.disabled,true);
    const displayed=browser().findAllByType('option').map(o=>o.children.join(''));
    assert.match(displayed[0],/用哪个浏览器打开？/);
    assert.deepEqual(displayed.slice(1),playbackDevices.map(app=>app.label+(app.preferred?' · 系统默认':'')));
    await pick(chrome.id);
    assert.equal(storage.get(key),chrome.id);
    assert.equal(toggle().props.disabled,false);
    assert.match(ui.root.findByProps({id:'playback-scope'}).children.join(''),/Google Chrome.*标签页/);
    assert(!record().props.checked && !location());
    await keep(true);
    assert.equal(toggle().props.disabled,true);
    assert(location());
    await enter(link+'2');
    assert(!record().props.checked && !location() && !toggle().props.disabled);
    await keep(true);
    assert.equal(recordingChecks.length,0);
    off();await close();
    await open();
    assert.equal(field().props.value,'');
    assert.equal(browser().props.value,chrome.id);
    off();
    await enter('https://me:pw@example.org/');
    assert.equal(toggle().props.disabled,true);
    await enter(link);
    assert.equal(toggle().props.disabled,false);
    assert.equal(recordingChecks.length,0);
    await act(async()=>toggle().props.onClick());
    assert.equal(recordingChecks.length,1);
    assert.equal(recordingChecks[0].input,chrome.route);
    if(macLink)assert.equal(recordingChecks[0].device,'metal');
    assert.equal(recordingChecks[0].mediaUrl,link);
    assert.equal(micSource,chrome.route);
    assert(!record().props.checked && record().props.disabled && !location());
    assert.equal(recordingChecks[0].recordingDirectory,null);
    assert(!pendingMedia);
    assert(!JSON.stringify([...storage]).includes('private'));
    // A browser can report busy on focus because it is playing our own link.
    const browserLabel=()=>browser().findAllByType('option').find(o=>o.props.value===chrome.id).children.join('');
    const recognizing=()=>ui.root.findByProps({className:'live-recognition'}).props['data-active'];
    const shows=status=>ui.root.findAllByType('output').some(o=>o.children.includes(status));
    playbackDevices=[edge,{...chrome,busy:1,route:''}];
    assert(focusListeners.size>0);
    await act(async()=>{for(const focus of focusListeners)await focus();});
    assert.equal(browserLabel(),chrome.label+(chrome.preferred?' · 系统默认':''));
    assert(shows('等待声音') && !recognizing() && !toggle().props.disabled);
    const activity=session=>act(async()=>globalThis.liveMicListener({payload:{session,event:'text',activity:true}}));
    await activity('old-session');
    assert(!recognizing());
    await activity(micSession);
    assert(shows('识别中') && recognizing());
    assert.equal(micSource,chrome.route);
    await act(async()=>toggle().props.onClick());
    off();
    assert(!recognizing() && !result());
    assert(toggle().props.disabled && browserLabel().includes('播放中'));
    console.log('Active browser: focus refresh cannot replace session state, stale events ignored, busy still blocks a new launch.');
    assert(!ui.root.findAllByProps({role:'alert'}).length);
    await close();
    recording=inheritedRecording;
    for(const devices of [[edge,{...chrome,busy:1,route:''}],[edge]]){
      playbackDevices=devices;
      await open();
      await enter(link);
      assert.equal(toggle().props.disabled,true);
      assert.notEqual(browser().props.value,edge.id);
      assert.equal(storage.get(key),chrome.id);
      assert.match(ui.root.findByProps({id:'live-media-notice'}).children.join(''),/暂停其他标签页|浏览器不可用/);
      off();
      if(devices.length===1){
        await pick(edge.id);
        assert.equal(storage.get(key),edge.id);
        assert.equal(toggle().props.disabled,false);
        off();
      }
      await close();
    }
    assert.equal(recordingChecks.length,1);
    console.log('URL: browser preference retained. Recording consent cleared on URL change and reopen. Captions work with no writable recording folder.');
    if(macLink){
      console.log('Mac Live renderer: user selected Chrome, Metal and original URL bound; no offline download, host or automatic opening; busy and missing browser controlled, second choice synthetic. Mock IPC only.');
      return;
    }
    playbackDevices=[{id:'file:vlc',kind:'player',label:'VLC'},
      {id:'app:3:1200',kind:'application',label:'Music',active:1},
      {id:'render:phones',kind:'output',label:'Headphones',preferred:1}];
    storage.set('opencc.live.source.v1','render:phones');
    await open();
    const selectSource=value=>act(async()=>ui.root.findByProps({id:'opencc-live-source'}).props.onChange({target:{value}}));
    assert(!record().props.checked && !location());
    await keep(true);
    await selectSource('app:3:1200');
    assert(!record().props.checked);
    await keep(true);
    await startStop();
    off();
    assert.equal(toggle().props.disabled,true);
    assert.equal(micSession,null);
    await keep(false);
    assert(!toggle().props.disabled);
    await startStop();
    assert.equal(micSource,'app:3:1200');
    assert.equal(recordingChecks.at(-1).recordingDirectory,null);
    await startStop();
    assert(!result());
    recordingPrep='ok';
    await keep(true);
    await startStop();
    assert(record().props.checked && record().props.disabled && location());
    assert.equal(recordingChecks.at(-1).recordingDirectory,recording.directory);
    await startStop();
    assert(result() && !record().props.checked);
    const old=recordingChecks.at(-1).operation;
    await act(async()=>globalThis.liveDrop({payload:{paths:['D:/课程.mp4']}}));
    assert(!record().props.checked && !location());
    await startStop();
    assert.equal(micSource,'file:vlc');
    assert(recordingChecks.at(-1).localMedia.endsWith('课程.mp4'));
    assert.equal(recordingChecks.at(-1).recordingDirectory,null);
    await act(async()=>globalThis.liveMicListener({payload:{event:'ready',session:old,frames:1000,sampleRate:48000}}));
    await startStop();
    assert(result());
    const pot={id:'file:potplayer',kind:'player',label:'PotPlayer'};
    playbackDevices.push(pot);
    await act(async()=>globalThis.liveDrop({payload:{paths:['D:/Lecture 2.mkv']}}));
    off();
    assert.equal(browser().props.value,'','Two players without an exact default require an explicit choice.');
    assert(toggle().props.disabled);
    pot.preferred=1;
    await act(async()=>globalThis.liveDrop({payload:{paths:['D:/Lecture 3.wav']}}));
    assert.equal(browser().props.value,'file:potplayer');
    await pick('file:vlc');
    await act(async()=>browser().props.onFocus());
    assert.equal(browser().props.value,'file:vlc','Manual player wins over shell preference.');
    await pick('file:potplayer');
    await keep(true);
    playbackDevices=playbackDevices.filter(x=>x!==pot);
    await act(async()=>browser().props.onFocus());
    assert(toggle().props.disabled && !ui.root.findAllByProps({id:'opencc-record-playback'}).length);
    assert.equal(browser().props.value,'','Do not silently fall back to VLC.');
    playbackDevices.push(pot);
    await act(async()=>browser().props.onFocus());
    assert(!record().props.checked,'Restoring a player must not restore recording consent.');
    await startStop();
    assert.equal(micSource,'file:potplayer');
    assert.equal(recordingChecks.at(-1).localMedia.split(/[\\/]/).pop(),'Lecture 3.wav');
    await startStop();
    console.log('Local file: no assumed default, explicit player survives refresh, no fallback on loss, original file and chosen player passed together.');
    await selectSource('render:phones');
    assert(!record().props.checked);
    await startStop();
    assert.equal(micSource,'render:phones');
    assert.equal(recordingChecks.at(-1).recordingDirectory,null);
    await startStop();
    assert(result() && !ui.root.findAllByProps({role:'alert'}).length);
    const sources=()=>ui.root.findByProps({id:'opencc-live-source'});
    await selectSource('app:3:1200');
    playbackDevices=[{id:'app:3:1300',kind:'application',label:'Music',active:1}];
    await act(async()=>sources().props.onFocus());
    assert.equal(sources().findAllByProps({value:'app:3:1200'}).length,0);
    assert.equal(sources().props.value,'auto');
    assert(toggle().props.disabled && result());
    await selectSource('app:3:1300');
    assert(!toggle().props.disabled && !record().props.checked && result());
    off();
    assert(!settingsWrites.length && !liveRequests.length);
    await close();
    console.log('Application, system output and file: scoped opt-in, blocked recording -> captions, active choice locked, previous unsaved MP3 and SRT retained.');
    return;
  }
  if(process.argv.includes('--live-wave-result-only') || process.argv.includes('--live-delivery-only')){
    storage.set('opencc.live.dictation.shortcut.v1', JSON.stringify({key:74,modifiers:6,hold:false}));
    streaming={version:1,modelId:qwen,weights:qwenWeights,language:'en',device:'cpu',precision:'INT8'};
    modelCache[qwen]=qwenWeights;
    liveRequested=true;
    storage.set('opencc.live.ui-language.v1','zh-Hans');
    const scenes=(selected)=>storage.set('opencc.live.scenes.v1',JSON.stringify({selected,
      sources:{meeting:'default:physical-mic',dictation:'default:physical-mic'}}));
    scenes('dictation');
    const candidate=await buildEntry(false);
    let ui;
    await act(async()=>{ui=Renderer.create(React.createElement(candidate.DesktopEntry));});
    const get=props=>ui.root.findByProps(props);
    const toggle=()=>get({'data-live-action':'meeting'});
    const choose=scene=>act(async()=>get({'data-scene':scene}).props.onClick());
    const idleDictation=()=>assert(!ui.root.findAllByProps({'data-live-action':'dictation'}).length && !micSession);
    const trigger=(event,session)=>act(async()=>globalThis.hotHandler({payload:{event,session}}));
    const click=button=>act(async()=>button.props.onClick());
    const source=()=>get({id:'opencc-live-source'});
    assert.match(source().findAllByType('option').find(o=>o.props.value==='default:physical-mic'&&!o.props.disabled).children.join(''),/USB Microphone/);
    assert.equal(micSession,null);
    assert.equal(recordingChecks.length,0);
    assert(ui.root.findAllByType('button').some(b=>b.props['aria-haspopup']==='dialog'&&b.children.some(c=>c.type==='kbd')));
    if(process.argv.includes('--live-delivery-only')){
      const feedback=()=>ui.root.findAllByProps({role:'alert'}).flatMap(node=>node.children).filter(x=>typeof x==='string');
      for(const [dictation,message,noSpeech=false] of [['delivery-unconfirmed','听写可能未完整输入，请检查原输入框。'],['not-inserted','文字未写入。'],['not-inserted','未识别到语音，请检查麦克风。',true],['inserted',null]]){
        const id=crypto.randomUUID();
        await act(async()=>globalThis.hotHandler({payload:{event:'start',session:id}}));
        assert.equal(micSession,id);
        const labels=recordingChecks.at(-1).overlay.feedback;
        assert.deepEqual(labels,{notInserted:'文字未写入。',unconfirmed:'听写可能未完整输入，请检查原输入框。',noSpeech:'未识别到语音，请检查麦克风。'});
        await act(async()=>{globalThis.liveMicListener({payload:{event:'final',textOnly:true,dictation,noSpeech,session:id,recordingIssue:''}});micSession=null;});
        idleDictation();
        assert.deepEqual(feedback(),message?[message]:[]);
        assert(!ui.root.findAllByType('button').some(b=>b.children.includes('重试')));
      }
      await act(async()=>ui.unmount());
      console.log('Partial delivery, refusal and success show distinct feedback. No retry, capture stays off.');
      return;
    }
    await choose('meeting');
    assert(!globalThis.hotRegistration && !micSession);
    recordingPrep='pending';
    let waiting;
    await act(async()=>{waiting=toggle().props.onClick();});
    assert.equal(recordingChecks.length,1);
    const check=recordingChecks[0];
    assert.deepEqual(check,{operation:check.operation,input:'default:physical-mic',recordingDirectory:recording.directory,
      modelId:qwen,device:'cpu',language:'en',overlay:check.overlay});
    assert.equal(check.overlay.stop,'停止');
    assert.equal(check.overlay.meeting,'录音中');
    assert(ui.root.findAllByType('output').some(o=>o.children.includes('正在准备字幕')));
    assert(toggle().children.includes('取消'));
    assert.equal(micSession,null);
    await click(ui.root.findAllByType('button').find(b=>b.children.includes('取消')));
    assert.deepEqual(cancelledDownloads,[check.operation]);
    await act(async()=>{finishRecordingPrep(true);await waiting;});
    assert.equal(micSession,null);
    assert.equal(toggle().children.join(''),'开始');
    recordingPrep='fail';
    await click(toggle());
    assert.equal(micSession,null);
    assert.equal(toggle().children.join(''),'开始');
    assert(ui.root.findAllByType('p').some(b=>b.children.includes('字幕资源准备失败。')));
    recordingPrep='ok';
    await click(ui.root.findAllByType('button').find(b=>b.children.includes('重试')));
    assert.equal(recordingChecks.length,3);
    assert.equal(micSession,recordingChecks.at(-1).operation);
    assert.notEqual(micSession,check.operation);
    assert.equal(settingsWrites.length,0);
    assert.equal(micSource,'default:physical-mic');
    assert(!globalThis.hotMic);
    assert.equal(globalThis.hotRegistration,null);
    console.log('Cached profile: captions prepared before audio, late success after cancel ignored, failure off, explicit retry scoped');
    const saved=()=>get({className:'live-recording-result'});
    globalThis.liveCloseDecisions=[];
    const closing=()=>ui.root.findAllByProps({'aria-labelledby':'live-close-title'})[0];
    const askClose=async()=>act(async()=>globalThis.liveCloseListener({}));
    const closeClick=async name=>click(closing().findAllByType('button').find(b=>b.children.includes(name)));
    const activeTake=micSession;
    await askClose();
    await closeClick('返回');
    assert(!closing() && micSession===activeTake);
    await askClose();
    await closeClick(recordingChecks.at(-1).overlay.stop);
    assert.equal(micSession,null);
    globalThis.liveSaveTarget=null;
    await closeClick('保存');
    assert.equal(globalThis.lastSaveSession,activeTake);
    assert(closing());
    globalThis.liveSaveFailure=true;
    await closeClick('保存');
    globalThis.liveSaveFailure=false;
    assert(closing().findByProps({role:'alert'}).children.includes('保存失败。'));
    await act(async()=>closing().props.onCancel({preventDefault(){}}));
    assert(!closing());
    assert.deepEqual(globalThis.liveCloseDecisions,[]);
    assert(saved().findByType('span').children.includes('保存失败。'));
    await askClose();
    await closeClick('放弃本段');
    assert.deepEqual(globalThis.liveCloseDecisions,[activeTake]);
    assert(!closing());
    await click(toggle());
    await click(toggle());
    assert(saved().findByType('span').children.includes('开始下次录音后，未保存的内容将清除。'));
    await choose('dictation');
    const say=async()=>{
      const plain=crypto.randomUUID();
      await trigger('start',plain);
      assert.equal(micSession,plain);
      assert.equal(recordingChecks.at(-1).recordingDirectory,null);
      await act(async()=>{globalThis.liveMicListener({payload:{event:'final',textOnly:true,dictation:'inserted',session:plain,recordingIssue:''}});micSession=null;});
      idleDictation();
      assert(!ui.root.findAllByType('p').some(p=>p.children.includes('录音未完整保存，请检查保存位置。')));
    };
    await say();
    assert(!ui.root.findAllByProps({className:'live-recording-result'}).length,'Meeting must not leak into dictation');
    await choose('meeting');
    assert(saved().findByType('span').children.includes('开始下次录音后，未保存的内容将清除。'));
    assert(!ui.root.findAllByType('button').some(b=>b.children.includes('打开文件夹')));
    const saveButton=()=>ui.root.findAllByType('button').find(b=>b.children.includes('保存'));
    globalThis.liveSaveTarget=null;
    await click(saveButton());
    assert(saved().findByType('span').children.includes('开始下次录音后，未保存的内容将清除。'));
    globalThis.liveSaveFailure=true;
    await click(saveButton());
    assert(saved().findByType('span').children.includes('保存失败。'));
    globalThis.liveSaveFailure=false;
    globalThis.liveSaveTarget=recording.directory+'/OpenCC Live 2026-12-12 153000.mp3';
    assert(!saved().findAllByType('bdi').some(b=>b.children.join('').endsWith('.srt')));
    await click(saveButton());
    assert(saved().findByType('span').children.includes('录音和字幕已保存。'));
    assert(!ui.root.findAllByType('button').some(b=>b.children.includes('重试保存')));
    assert.equal(toggle().children.join(''),'开始');
    await choose('dictation');
    const take=crypto.randomUUID();
    await trigger('start',take);
    assert.equal(micSession,take);
    assert(globalThis.hotMic);
    assert.equal(recordingChecks.at(-1).overlay.waiting,'正在听写');
    assert.equal(recordingChecks.at(-1).recordingDirectory,null);
    assert.equal(get({'data-live-action':'dictation'}).children.join(''),'停止');
    await trigger('stopping',take);
    await act(async()=>globalThis.liveMicListener({payload:{event:'cancelled',session:take}}));
    micSession=null;
    idleDictation();
    await choose('meeting');
    assert.equal(ui.root.findAllByType('textarea').length,0);
    await click(toggle());
    const id=micSession;
    assert(id);
    const receive=payload=>act(async()=>globalThis.liveMicListener({payload:{session:id,...payload}}));
    await receive({event:'recording',sampleRate:48000,frames:192000});
    assert.equal(get({role:'timer'}).children.join(''),'00:04');
    await receive({event:'recording',session:'stale',sampleRate:48000,frames:123});
    assert.equal(get({role:'timer'}).children.join(''),'00:04');
    assert.equal(toggle().props.disabled,false);
    const before=recording.directory;
    savePending=true;
    let stop;
    await act(async()=>{stop=toggle().props.onClick();});
    assert.equal(micSession,null);
    assert.equal(toggle().children.join(''),'开始');
    assert.equal(toggle().props.disabled,true);
    assert(ui.root.findAllByType('output').some(o=>o.children.includes('正在定稿…')));
    assert.equal(ui.root.findAllByProps({className:'live-recording-result'}).length,0);
    assert.equal(saveButton(),undefined);
    await receive({event:'text',committed:'Late text',tail:'preview'});
    assert.equal(ui.root.findAllByType('textarea').length,0);
    const base=before+'/OpenCC Live 2026-12-12 153001';
    await receive({event:'final',text:'The final text.',sampleRate:48000,frames:194400,
      recordingPath:base+'.mp3',draft:true,hasTimedText:true,destination:before});
    await act(async()=>{await stop;});
    globalThis.liveSaveTarget=base+'.mp3';
    await click(saveButton());
    assert(saved().findByType('span').children.includes('录音和字幕已保存。'));
    assert.equal(ui.root.findAllByType('textarea').length,0);
    nextFolder='D:/会话/后续目录';
    await click(get({className:'live-recording-location'}).findByType('button'));
    assert.notEqual(before,recording.directory);
    await choose('video');
    assert.equal(globalThis.hotRegistration,null);
    await trigger('start',take);
    assert.equal(globalThis.hotDismissed,take);
    assert.equal(micSession,null);
    await choose('meeting');
    const paths=saved().findAllByType('bdi').map(b=>b.children.join(''));
    assert(paths.includes(before+'/'));
    assert(paths.includes('OpenCC Live 2026-12-12 153001.mp3'));
    assert(paths.includes('OpenCC Live 2026-12-12 153001.srt'));
    assert(!saveButton());
    const saveAs=()=>ui.root.findAllByType('button').find(b=>b.children.includes('另存为…'));
    assert(saveAs() && !saveAs().props.disabled);
    assert(!ui.root.findAllByType('button').some(b=>b.children.includes('打开文件夹')||b.children.includes('复制')));
    recordingPrep='unsupported';
    await act(async()=>source().props.onChange({target:{value:'mic:physical-mic'}}));
    await click(toggle());
    assert.equal(toggle().children.join(''),'开始');
    assert.equal(toggle().props.disabled,true);
    assert(ui.root.findAllByType('p').some(b=>b.children.includes('此语言暂不支持录音字幕，请更换源语言。')));
    await choose('dictation');
    await say();
    await choose('meeting');
    assert(saved().findAllByType('bdi').some(b=>b.children.join('')===before+'/'));
    assert.equal(micSession,null);
    assert.equal(liveRequests.length,0);
    await act(async()=>ui.unmount());
    recordingPrep='ok';
    scenes('dictation');
    storage.set('opencc.live.dictation.shortcut.v1', JSON.stringify({key:74,modifiers:6,hold:false,record:true}));
    await act(async()=>{ui=Renderer.create(React.createElement(candidate.DesktopEntry),
      {createNodeMock:n=>n.type==='dialog'?dialogMock:null});});
    savePending=false; // prior asynchronous save is complete
    // When synchronised recording is requested, an unsupported timing
    // language must be explained. A second press must not capture audio.
    recordingPrep='unsupported';
    await trigger('start',crypto.randomUUID());
    assert(get({id:'opencc-live-instruction'}).children.includes('此语言暂不支持录音字幕。可关闭「同步录音」后继续。'));
    const blockedAt=recordingChecks.length;
    const blockedKey=crypto.randomUUID();
    await trigger('start',blockedKey);
    assert.equal(globalThis.hotDismissed,blockedKey);
    assert.equal(recordingChecks.length,blockedAt);
    idleDictation();
    const setRetention=async checked=>{
      await click(get({'aria-label':'设置'}));
      const field=get({className:'live-shortcut-record'}).findByType('input');
      assert(!field.props.disabled);
      await act(async()=>field.props.onChange({target:{checked}}));
      await click(get({'aria-label':'关闭'}));
      await act(async()=>get({className:'app-settings-dialog'}).props.onClose());
      assert.equal(globalThis.hotRegistration.record,checked);
      idleDictation();
    };
    await setRetention(false);
    assert.equal(ui.root.findAllByProps({id:'opencc-live-instruction'}).length,0);
    await say();
    assert.equal(recordingChecks.length,blockedAt+1);
    recordingPrep='ok';
    await setRetention(true);
    rejectedDirectory=recording.directory;
    await trigger('start',crypto.randomUUID());
    idleDictation();
    assert(JSON.stringify(ui.toJSON()).includes('请选择可写的文件夹。'));
    const beforeFolderRetry=recordingChecks.length;
    await trigger('start',crypto.randomUUID());
    assert.equal(recordingChecks.length,beforeFolderRetry);
    await setRetention(false);
    await say();
    await setRetention(true);
    nextFolder='D:/会话/已恢复';
    await click(get({className:'live-recording-location'}).findByType('button'));
    assert.equal(recording.directory,'D:/会话/已恢复');
    idleDictation();
    console.log('Dictation: incompatible timing and unwritable folders block new recording attempts. Turning recording off restores text-only; repairing the folder never starts capture.');
    // A released key while the worker is loading must not imply final text
    // or replace the previous audio. A stale stop cannot cancel a new take.
    const previous=crypto.randomUUID();
    await trigger('start',previous);
    assert.equal(micSession,previous);
    await act(async()=>{
      micSession=null;
      globalThis.liveMicListener({payload:{event:'final',session:previous,dictation:'inserted',draft:true,hasTimedText:true,
        sampleRate:48000,frames:48000,recordingIssue:'',recordingPath:recording.directory+'/previous.mp3'}});
    });
    const pending=crypto.randomUUID();
    globalThis.pendingShortcut=pending;
    await trigger('start',pending);
    assert.equal(micSession,pending);
    const liveMessage=()=>get({id:'opencc-live-status'}).children.join('');
    assert.equal(liveMessage(),'加载模型');
    await trigger('stopping',pending);
    assert.equal(liveMessage(),'正在取消…');
    await act(async()=>{globalThis.liveMicListener({payload:{event:'cancelled',session:pending}});micSession=null;});
    idleDictation();
    assert(saved().findByType('span').children.includes('开始下次录音后，未保存的内容将清除。'));
    delete globalThis.pendingShortcut;
    const optIn=crypto.randomUUID();
    await trigger('start',optIn);
    assert.equal(micSession,optIn);
    await trigger('stopping',pending);
    assert.equal(liveMessage(),'录音中');
    await trigger('stopping',optIn);
    assert.equal(liveMessage(),'正在停止…');
    console.log('Shortcut preparation: cancelled before audio, previous pair retained, late stop ignored, live stop finalizing.');
    assert.equal(recordingChecks.at(-1).recordingDirectory,recording.directory);
    assert.equal(recordingChecks.at(-1).overlay.waiting,'录音中');
    // Escape may arrive after the input has stopped but before the worker
    // finishes discarding an opted-in recording.
    await act(async()=>globalThis.liveMicListener({payload:{event:'saving',session:optIn}}));
    assert.equal(liveMessage(),'正在定稿…');
    await act(async()=>globalThis.liveMicListener({payload:{event:'cancelled',session:pending}}));
    assert.equal(liveMessage(),'正在定稿…');
    await act(async()=>{globalThis.liveMicListener({payload:{event:'cancelled',session:optIn}});micSession=null;});
    assert.equal(liveMessage(),'');
    idleDictation();
    await act(async()=>globalThis.liveMicListener({payload:{event:'saving',session:optIn}}));
    assert.equal(liveMessage(),'');
    console.log('Recorded dictation: late cancellation released only its own session. Stale events ignored.');
    const recoverable=()=>ui.root.findAllByProps({className:'live-transcript'});
    const record=async (issue,dictation,undelivered=false)=>{
      const id=crypto.randomUUID();
      await trigger('start',id);
      assert.equal(micSession,id);
      await act(async()=>{
        globalThis.liveMicListener({payload:{event:'final',session:id,draft:true,hasTimedText:true,dictation,undelivered,
          recordingIssue:issue,sampleRate:44100,frames:44100,recordingPath:recording.directory+'/'+id+'.mp3'}});
        micSession=null;
      });
      return id;
    };
    const failed=await record('');
    globalThis.liveSaveFailure=true;
    await click(saveButton());
    globalThis.liveSaveFailure=false;
    const interrupted=await record('gap');
    const lost=await record('','interrupted',true);
    assert(recoverable()[0].findByType('span').children.includes('文字未写入。'));
    globalThis.liveSaveTarget=null;
    await click(saveButton());
    const uncertain=await record('','delivery-unconfirmed',true);
    await record('','inserted');
    await record('');
    assert.equal(recoverable().length,5);
    assert(recoverable()[1].findByType('span').children.includes('听写可能未完整输入，请检查原输入框。'));
    assert(recoverable()[2].findByType('span').children.includes('文字未写入。'));
    const callsBeforeSave=recordingChecks.length;
    const retry=async(index,id,name)=>{
      const row=recoverable()[index];
      const button=row.findByType('button');
      assert(button.props['aria-label'].includes('保存'));
      globalThis.liveSaveTarget=recording.directory+'/'+name+'.mp3';
      await click(button);
      assert.equal(globalThis.lastSaveSession,id);
      const files=row.findAllByType('bdi').map(n=>n.children.join(''));
      assert(files.includes(name+'.mp3') && files.includes(name+'.srt'));
    };
    await retry(4,failed,'first');
    await retry(3,interrupted,'second');
    await retry(2,lost,'missed');
    await retry(1,uncertain,'uncertain');
    assert.equal(recordingChecks.length,callsBeforeSave);
    assert.equal(micSession,null);
    idleDictation();
    assert(recoverable()[1].findByType('span').children.includes('录音和字幕已保存。'));
    assert(recoverable()[1].findByType('p').children.includes('听写可能未完整输入，请检查原输入框。'));
    await record('');
    assert.equal(recoverable().length,1);
    console.log('Recovery: failed, interrupted, lost focus and unconfirmed results survived the next takes, saved by original ID, then retired.');
    const keep=await record('gap');
    const last=await record('');
    await askClose();
    await closeClick('放弃本段');
    assert.equal(recoverable().length,1);
    assert(closing());
    globalThis.liveSaveTarget=recording.directory+'/Close.mp3';
    await closeClick('保存');
    assert.deepEqual(globalThis.liveCloseDecisions,[activeTake,last,null]);
    assert.equal(globalThis.lastSaveSession,keep);
    assert(!closing());
    assert(saved().findByType('span').children.includes('录音和字幕已保存。'));
    console.log('Close: return, stop, save cancellation, failed save, Esc and scoped discard, next take saved, no new recording.');
    await act(async()=>ui.unmount());
    console.log('Shortcut: text only by default, unsaved previous pair retained, no alignment required, explicit recording preference passed.');
    console.log('Live recording: selected microphone only, shortcut start/stop/cancel, leaving dictation disarms, Off while saving, no transcript, no Copy or Open folder, Save cancel/failure/retry, paired result retained.');
    return;
  }
  if(process.argv.includes('--live-recording-folder-only')){
    liveRequested=true;
    storage.set('opencc.live.ui-language.v1','zh-Hans');
    storage.set('opencc.live.source.v1','mic:physical-mic');
    const candidate=await buildEntry(false);
    const open=async()=>{let ui;await act(async()=>{ui=Renderer.create(React.createElement(candidate.DesktopEntry),
      {createNodeMock:n=>n.type==='dialog'?dialogMock:null});});return ui;};
    let ui=await open();
    const find=props=>ui.root.findByProps(props);
    const invoke=async node=>act(async()=>node.props.onClick());
    const location=()=>find({id:'recording-location'}).findByType('bdi').children.join('');
    const change=()=>find({className:'live-recording-location'}).findByType('button');
    const toggle=()=>find({role:'switch'});
    assert.equal(location(),inheritedRecording.directory);
    nextFolder='D:/会话/会议';
    await invoke(change());
    assert.equal(location(),'D:/会话/会议');
    await invoke(change());
    assert.equal(location(),'D:/会话/会议','Cancelled chooser must preserve the old path.');
    await act(async()=>ui.unmount());
    ui=await open();
    assert.equal(location(),'D:/会话/会议');
    await invoke(find({'aria-label':'设置'}));
    const section=()=>find({'aria-labelledby':'folder-recordings'});
    assert.equal(section().findByType('bdi').children.join(''),location());
    assert.equal(ui.root.findAllByProps({'aria-labelledby':'folder-subtitles'}).length,0);
    const action=label=>section().findAllByType('button').find(b=>b.children.includes(label));
    await invoke(action('恢复默认'));
    assert.equal(location(),inheritedRecording.directory);
    nextFolder='D:/会话/播客';
    await invoke(action('选择文件夹…'));
    assert.equal(location(),'D:/会话/播客');
    assert.equal(folders.subtitleDirectory,null);
    assert.equal(folders.modelDirectory,initialModels);
    await act(async()=>{find({'aria-label':'关闭'}).props.onClick();ui.root.findByType('dialog').props.onClose();});
    assert.equal(micSession,null);
    assert.equal(liveRequests.length,0);
    assert.equal(pendingDownload,null);
    assert.equal(settingsWrites.length,0);
    assert.equal(toggle().props['aria-checked'],false);
    assert.equal(toggle().props.disabled,false);
    rejectedDirectory=recording.directory;
    await invoke(toggle());
    assert.equal(micSession,null);
    assert.equal(toggle().props['aria-checked'],false);
    assert.equal(toggle().props.disabled,true);
    assert.equal(location(),rejectedDirectory);
    assert(ui.root.findAllByProps({role:'alert'}).some(node=>node.children.includes('请选择可写的文件夹。')));
    nextFolder='D:/会话/新位置';
    await invoke(change());
    assert.equal(toggle().props.disabled,false);
    assert.equal(toggle().props['aria-checked'],false);
    assert.equal(micSession,null);
    await act(async()=>ui.unmount());
    console.log('Live recording folder: inherit, change, cancel, reopen, sync and reset. Invalid destination stayed Off; no offline writes.');
    return;
  }
  if(process.argv.includes('--live-mac-meeting-inputs-only')){
    liveRequested=true;
    streaming={version:1,modelId:qwen,weights:qwenWeights,language:'en',device:'metal'};
    modelCache[qwen]=qwenWeights;
    storage.set('opencc.live.ui-language.v1','zh-Hans');
    const app={kind:'application',label:'Meeting',id:'app:410:600',active:false,meetingMix:true};
    const other={...app,id:'app:411:700'};
    const output={kind:'output',id:'render:25:stable',label:'Studio',meetingMix:true};
    playbackDevices=[app,output];
    microphoneList=[{id:'input:58:usb',kind:'microphone',default:true,label:'USB',meetingMix:true}];
    const original=window.__TAURI_INTERNALS__.invoke;
    window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{
      const data=await original(cmd,args);
      return cmd==='streaming_models'?data.map(item=>({...item,devices:['metal']})):data;
    };
    const candidate=await buildEntry(false,'../../../macos/shared/ui/src/main.jsx');
    let live;
    try {
      await act(async()=>{live=Renderer.create(React.createElement(candidate.DesktopEntry));});
      const by=props=>live.root.findByProps(props);
      await act(async()=>by({'data-scene':'meeting'}).props.onClick());
      const inputs=()=>by({className:'live-input-checklist'}).findAllByType('input');
      assert.equal(inputs().length,3);
      assert(inputs().every(box=>!box.props.checked));
      for(const index of [2,0,1]) await act(async()=>inputs()[index].props.onChange());
      const summary=by({id:'live-meeting-save'}).children.join('');
      assert.match(by({id:'playback-scope'}).children.join(''),/所选应用所有窗口和标签页.*系统声音包含通知音/);
      assert.match(summary,/耳机/);
      assert.match(summary,/录制两次/);
      assert(!micSession && !recordingChecks.length);
      await stopDuringMeetingLoad(live,'input:58:usb');
      const record=()=>by({'data-live-action':'meeting'});
      assert(!record().props.disabled);
      await act(async()=>record().props.onClick());
      assert.equal(micSource,'input:58:usb');
      assert.equal(record().children.join(''),'停止');
      assert.equal(recordingChecks.at(-1).overlay.controls.close,'停止');
      assert.deepEqual(recordingChecks.at(-1).additionalInputs,[app.id,output.id]);
      assert(!globalThis.hotMic);
      const take=micSession;
      assert.equal(recordingChecks.at(-1).overlay.controls.finalizing,'正在定稿…');
      const state=()=>by({id:'opencc-live-status'}).children.join('');
      const emitPhase=(event,extra={})=>act(async()=>globalThis.liveMicListener({payload:{session:take,event,...extra}}));
      await emitPhase('stopping');
      assert.equal(state(),'正在停止…');
      await emitPhase('saving',{finalizing:true});
      await emitPhase('stop-failed');
      assert.equal(state(),'正在定稿…');
      assert(record().props.disabled);
      await act(async()=>{
        globalThis.liveMicListener({payload:{event:'saving',session:take}});
      });
      await emitPhase('saving',{finalizing:true});
      assert.equal(by({id:'opencc-live-status'}).children.join(''),'录音已停止，正在处理音频…');
      await act(async()=>{await new Promise(resolve=>setTimeout(resolve,1100));});
      assert(by({role:'timer'}).children.includes('本次操作耗时'));
      await act(async()=>{
        globalThis.liveMicListener({payload:{event:'final',session:take,recordingIssue:'',
          draft:true,hasTimedText:false,timingPending:true,retryTiming:false,destination:recording.directory,sampleRate:48000,
          frames:96000,recordingPath:recording.directory+'/meeting.mp3'}});
        micSession=null;
      });
      const message=()=>by({className:'live-recording-result'}).findByType('span').children.join('');
      const save=()=>act(async()=>live.root.findAllByType('button').find(n=>n.children.includes('保存')).props.onClick());
      const timing=(session,success)=>act(async()=>globalThis.liveMicListener({
        payload:{event:'timing-complete',session,hasTimedText:success}}));
      assert.equal(message(),'正在生成字幕，可先选择保存位置。');
      assert.equal(record().children.join(''),'开始');
      assert(!record().props.disabled);
      assert(!JSON.stringify(live.toJSON()).includes('未识别到语音，可仅保存录音。'));
      globalThis.liveSaveTarget=null;
      await save();
      assert.equal(globalThis.lastSaveSession,take);
      await timing('stale',true);
      assert.equal(message(),'正在生成字幕，可先选择保存位置。');
      const closing=()=>live.root.findAllByProps({'aria-labelledby':'live-close-title'})[0];
      const closeClick=name=>act(async()=>closing().findAllByType('button').find(b=>b.children.includes(name)).props.onClick());
      globalThis.liveCloseDecisions=[];
      await act(async()=>globalThis.liveCloseListener({}));
      assert(closing().findByProps({role:'status'}).children.includes('正在生成字幕，可先选择保存位置。'));
      globalThis.liveSaveFailure='timing';
      await closeClick('保存');
      globalThis.liveSaveFailure=false;
      assert(closing().findByProps({role:'alert'}).children.includes('字幕未生成，保存时将重试。'));
      assert.deepEqual(globalThis.liveCloseDecisions,[]);
      await closeClick('返回');
      assert(!closing());
      await timing(take,false);
      assert.equal(message(),'字幕未生成，保存时将重试。');
      globalThis.liveSaveTarget=null;
      await save();
      assert.equal(message(),'字幕未生成，保存时将重试。');
      const staleRequest=globalThis.lastSaveRequest;
      let saved;
      globalThis.liveSaveTarget=new Promise(done=>{saved=done;});
      await act(async()=>{live.root.findAllByType('button').find(n=>n.children.includes('保存')).props.onClick();});
      assert.equal(message(),'选择保存位置…');
      await act(async()=>{await new Promise(resolve=>setTimeout(resolve,1120));});
      assert.equal(live.root.findAllByProps({role:'timer'}).length,0,'Picking a folder is not processing time');
      assert.equal(by({className:'live-duration'}).children.join(''),'00:02');
      assert.equal(live.root.findAllByProps({className:'live-result-files'}).length,0);
      assert(record().props.disabled);
      const confirmPath=(session,request)=>act(async()=>globalThis.liveMicListener({
        payload:{event:'save-confirmed',session,request}}));
      const currentRequest=globalThis.lastSaveRequest;
      await confirmPath(take,staleRequest);
      await confirmPath('different',currentRequest);
      assert(record().props.disabled,'Only the matching picker can release Start');
      assert.equal(message(),'选择保存位置…');
      await confirmPath(take,currentRequest);
      assert.equal(message(),'正在生成字幕…');
      assert.equal(live.root.findAllByProps({role:'timer'}).length,0);
      await act(async()=>{await new Promise(resolve=>setTimeout(resolve,1120));});
      const elapsed=by({role:'timer'});
      assert.equal(elapsed.props['aria-live'],'off');
      assert(elapsed.children.includes('本次操作耗时'));
      assert(!record().props.disabled && !micSession,'Confirmation enables Start without starting it');
      assert(live.root.findAllByType('button').find(n=>n.children.includes('保存')).props.disabled);
      await act(async()=>globalThis.liveCloseListener({}));
      assert.equal(closing().findByProps({id:'live-close-title'}).children.join(''),'正在生成字幕…');
      assert.equal(closing().findAllByType('button').length,1);
      await closeClick('返回');
      await act(async()=>record().props.onClick());
      const secondTake=micSession;
      assert(secondTake && secondTake!==take);
      assert.equal(record().children.join(''),'停止');
      assert(!record().props.disabled);
      assert.equal(message(),'正在生成字幕…');
      await act(async()=>{saved({path:'/private/meeting.mp3',hasTimedText:true});});
      assert.equal(globalThis.lastSaveSession,take);
      await timing(take,false);
      assert.equal(message(),'录音和字幕已保存。');
      assert.equal(micSession,secondTake);
      assert.equal(record().children.join(''),'停止');
      assert(!record().props.disabled);
      assert.deepEqual(live.root.findAllByProps({role:'timer'}).map(n=>n.props.className),['live-duration'],
        'Only the second recording clock remains after save completion');
      const files=by({className:'live-result-files'}).findAllByType('bdi').map(n=>n.children.join(''));
      assert.deepEqual(files,['meeting.mp3','meeting.srt']);
      console.log('Timing recovery: one Save action, cancellation keeps original session, confirmed pair shown only after native success.');
      console.log('Next recording while saving: ignored stale replies, confirmed destination unlocked Start only, pending close protected, original pair confirmed during the second take and Stop remained available.');
      await act(async()=>{
        globalThis.liveMicListener({payload:{event:'final',session:secondTake,recordingIssue:'recognition',
          draft:true,hasTimedText:false,timingPending:false,retryTiming:true,destination:recording.directory,sampleRate:48000,
          frames:96000,recordingPath:recording.directory+'/second.mp3'}});
        micSession=null;
      });
      globalThis.liveSaveTarget={path:'/private/second.mp3',hasTimedText:false,subtitlePending:true};
      await act(async()=>globalThis.liveCloseListener({}));
      await closeClick('保存');
      assert(!closing());
      assert.deepEqual(globalThis.liveCloseDecisions,[]);
      assert.equal(globalThis.lastSaveSession,secondTake);
      const results=live.root.findAllByProps({className:'live-recording-result'});
      assert.equal(results.length,2);
      assert.equal(results[0].findByType('span').children.join(''),'录音已保存，字幕未保存。');
      assert.deepEqual(results[0].findByProps({className:'live-result-files'}).findAllByType('bdi').map(n=>n.children.join('')),['second.mp3']);
      assert.deepEqual(results[1].findByProps({className:'live-result-files'}).findAllByType('bdi').map(n=>n.children.join('')),['meeting.mp3','meeting.srt']);
      const retrySrt=()=>live.root.findAllByType('button').filter(b=>b.children.includes('重试保存 · SRT'));
      assert.equal(retrySrt().length,1,'Only a recoverable subtitle gets a retry');
      assert.equal(live.root.findAllByType('button').filter(b=>b.children.includes('另存为…')).length,1);
      assert.equal(live.root.findAllByProps({className:'live-result-length'}).length,2);
      const startCount=recordingChecks.length;
      globalThis.liveSaveFailure='timing';
      await act(async()=>retrySrt()[0].props.onClick());
      assert.equal(retrySrt().length,1);
      assert.equal(globalThis.lastSaveSession,secondTake);
      globalThis.liveSaveFailure=false;
      await act(async()=>globalThis.liveCloseListener({}));
      assert(closing().findByProps({id:'live-close-title'}).children.includes('录音已保存，字幕未保存。'));
      assert(!closing().findAllByType('button').some(b=>b.children.includes('放弃本段')));
      await closeClick('返回');
      globalThis.liveSaveTarget={path:'/private/second.mp3',hasTimedText:true};
      await act(async()=>retrySrt()[0].props.onClick());
      assert.equal(globalThis.lastSaveSession,secondTake);
      assert.equal(retrySrt().length,0);
      assert.equal(recordingChecks.length,startCount);
      assert.equal(micSession,null);
      const completed=live.root.findAllByProps({className:'live-result-files'}).map(r=>r.findAllByType('bdi').map(n=>n.children.join('')));
      assert.deepEqual(completed,[['second.mp3','second.srt'],['meeting.mp3','meeting.srt']]);
      console.log('Partial MP3: retry failure retained the original, exit guard identified the subtitle, retry restored only its pair without capture.');
      console.log('Exit: timing failure stays actionable, partial save is visible and does not quit.');
      playbackDevices=[other,output];
      await act(async()=>by({className:'live-meeting-inputs'}).props.onToggle({currentTarget:{open:true}}));
      assert(record().props.disabled,'Loss of one selected app requires reselection');
      assert(!live.root.findAllByType('button').some(btn=>btn.children.includes('重新选择')));
      const visibleRows=by({className:'live-input-checklist'}).findAllByType('label');
      assert(visibleRows[0].children.includes('声音来源已断开。') && inputs()[0].props.checked);
      assert(!inputs()[1].props.checked,'A same-name replacement is never selected');
      assert(by({id:'opencc-live-instruction'}).children.includes('请取消勾选已断开的音源。'));
      await act(async()=>inputs()[0].props.onChange());
      assert(!record().props.disabled && !micSession);
      assert(!inputs()[0].props.checked,'Removing a lost app does not select its replacement');
      console.log('Mac renderer: explicit inputs, microphone first, three sources, duplicate and echo notice, lost launch blocked.');
    } finally {if(live)await act(async()=>live.unmount());}
    return;
  }
  if(process.argv.includes('--live-mac-source-only') || process.argv.includes('--live-mac-file-only')){
    const fileCheck=process.argv.includes('--live-mac-file-only');
    const path='/Users/example/课程 & $1.mp4';
    let chosen=path;
    let players=fileCheck ? (process.env.OPENCC_TEST_MAC_PLAYERS
      ? JSON.parse(fs.readFileSync(process.env.OPENCC_TEST_MAC_PLAYERS,'utf8'))
      : ['iina','vlc'].map((name,i)=>({id:'file:'+name,label:i?'VLC':'IINA',kind:'player',
          route:'file:'+name+':0:'+String(i).repeat(64)}))) : [];
    liveRequested=true;
    microphoneList=[];
    const fixture=process.env.OPENCC_TEST_MAC_DISCOVERY
      ? JSON.parse(fs.readFileSync(process.env.OPENCC_TEST_MAC_DISCOVERY,'utf8'))
      : {initial:[{kind:'application',label:'Music',id:'app:30:300',active:true},
                  {kind:'application',label:'Music',id:'app:31:350',active:true}]};
    const [a,b]=fixture.initial;
    const output={kind:'output',id:'render:25:stable',label:'Studio'};
    playbackDevices=[a,b,output];
    streaming={...streaming,device:'metal'};
    storage.set('opencc.live.ui-language.v1','zh-Hans');
    const calls=[];
    const original=window.__TAURI_INTERNALS__.invoke;
    window.__TAURI_INTERNALS__.invoke=async (cmd,args)=>{
      calls.push(cmd);
      if(fileCheck && cmd==='choose_live_input_media')
        return chosen ? {status:'selected',path:chosen} : {status:'cancelled'};
      const data=await original(cmd,args);
      if(fileCheck && cmd==='list_live_inputs' && args?.mediaExtension){
        assert.equal(args.mediaExtension,'.mp4');
        return [...data,...players];
      }
      return cmd==='streaming_models'?data.map(item=>({...item,devices:['metal']})):data;
    };
    const candidate=await buildEntry(false,'../../../macos/shared/ui/src/main.jsx');
    let live;
    try {
      await act(async()=>{live=Renderer.create(React.createElement(candidate.DesktopEntry));});
      const source=()=>live.root.findByProps({id:'opencc-live-source'});
      const button=()=>live.root.findByProps({role:'switch'});
      const pick=async value=>act(async()=>source().props.onChange({target:{value}}));
      const scope=()=>live.root.findByProps({id:'playback-scope'}).children.join('');
      const options=()=>source().findAllByType('option');
      assert.equal(source().props.disabled,false);
      assert.deepEqual(options().map(row=>row.props.value),['auto',a.id,b.id,output.id,'file','url']);
      assert.equal(source().props.value,'auto');
      assert.equal(new Set(options().map(row=>row.children.join(''))).size,6);
      assert(!options().some(row=>row.children.join('').includes('播放中')));
      if (fileCheck) {
        const dialog=()=>live.root.findByProps({className:'app-settings-dialog live-change'});
        const chooser=()=>live.root.findByProps({className:'live-media-file'}).findByType('button');
        const file=()=>live.root.findByProps({className:'live-media-file'}).findByType('bdi');
        const target=()=>live.root.findAllByType('select').find(s=>s.findAllByType('option')
          .some(o=>o.props.value?.startsWith('file:')));
        const click=async element=>act(async()=>element.props.onClick());
        const selected=players.find(p=>p.id==='file:iina');
        assert(selected && players.some(p=>p.id==='file:vlc') && !players.some(p=>p.preferred));
        await pick('file');
        assert(button().props.disabled);
        await click(chooser());
        assert.equal(file().children.join(''),'课程 & $1.mp4');
        assert.equal(target().props.value,'');
        assert(button().props.disabled);
        await act(async()=>target().props.onChange({target:{value:selected.route}}));
        assert(!button().props.disabled);
        chosen=null;
        await click(chooser());
        assert.equal(file().props.title,path);
        assert.equal(target().props.value,selected.route);
        assert(!calls.some(cmd=>/^(prepare_|start_|request_|list_live_hosts|set_streaming_options)/.test(cmd)));
        await click(button());
        assert(button().props['aria-checked']);
        const first=micSession;
        const sent=recordingChecks.at(-1);
        assert(first && micSource===selected.route);
        assert.equal(sent.input,selected.route);
        assert.equal(sent.device,'metal');
        assert.equal(sent.localMedia,path);
        assert.equal(sent.overlay.waiting,'请在「IINA」中播放。');
        assert.deepEqual(sent.overlay.controls, {
          close:'关闭',lock:'锁定字幕窗',smaller:'缩小字号',larger:'放大字号',
          contrast:'背景对比度',expand:'切换行数',idle:'等待声音',
        });
        if(process.env.OPENCC_TEST_PANEL_LABELS)fs.writeFileSync(process.env.OPENCC_TEST_PANEL_LABELS,
          JSON.stringify(sent.overlay.controls));
        assert.equal(sent.recordingDirectory,null);
        const drop=async()=>act(async()=>globalThis.liveDrop({payload:{paths:['/Users/example/下一段.mp4']}}));
        await drop();
        assert(dialog().findByType('p').children.join('').includes('课程 & $1.mp4'));
        await click(dialog().findAllByType('button')[0]);
        assert.equal(micSession,first);
        assert.equal(file().props.title,path);
        await drop();
        await click(dialog().findAllByType('button')[1]);
        assert.equal(micSession,null);
        assert(!button().props['aria-checked']);
        assert.equal(file().children.join(''),'下一段.mp4');
        players=players.filter(p=>p!==selected);
        await act(async()=>target().props.onFocus());
        assert(button().props.disabled && !target().props.value);
        assert.equal(calls.filter(cmd=>cmd==='start_live_microphone').length,1);
        assert(!JSON.stringify([...storage]).includes(path));
        console.log('Mac local file renderer: no implicit player, picker cancellation keeps draft, Metal and exact path/instance route, recording off, drop cancel retains session, confirm stops without restart, no VLC fallback after IINA loss. Mock IPC only.');
        return;
      }
      await pick(output.id);
      assert.match(scope(),/Studio.*通知/);
      await pick(a.id);
      assert(scope().includes(a.label) && scope().includes('窗口和标签页'));
      assert.equal(button().props['aria-checked'],false);
      assert(!JSON.stringify([...storage]).includes(a.id));
      playbackDevices=[...(fixture.afterExit??[b]),output];
      await act(async()=>source().props.onFocus());
      assert.equal(source().props.value,a.id);
      assert(options().find(row=>row.props.value===a.id)?.props.disabled);
      assert.equal(button().props.disabled,true);
      const [other,c]=fixture.afterRelaunch??[b,{...a,id:'app:30:760'}];
      playbackDevices=[other,c,output];
      await act(async()=>source().props.onFocus());
      assert.equal(source().props.value,a.id);
      assert.equal(button().props['aria-checked'],false);
      await pick(c.id);
      assert.equal(source().props.value,c.id);
      assert.equal(button().props['aria-checked'],false);
      assert(calls.includes('list_live_inputs'));
      assert(!calls.some(cmd=>/^(prepare_|start_|request_|list_live_hosts|set_streaming_options)/.test(cmd)));
      assert.equal(button().props.disabled,false);
      await act(async()=>button().props.onClick());
      assert.equal(button().props['aria-checked'],true);
      assert.equal(recordingChecks.at(-1).input,c.id);
      assert.equal(recordingChecks.at(-1).device,'metal');
      assert.equal(recordingChecks.at(-1).recordingDirectory,null);
      assert.equal(micSource,c.id);
      assert.deepEqual(calls.filter(cmd=>/^(prepare_live_recording|start_live_microphone)$/.test(cmd)),
        ['prepare_live_recording','start_live_microphone']);
      await act(async()=>button().props.onClick());
      assert.equal(micSession,null);
      assert.equal(button().props['aria-checked'],false);
      await pick(output.id);
      assert.equal(button().props.disabled,false);
      assert.equal(button().props['aria-checked'],false);
      assert.match(scope(),/Studio.*通知/);
      assert.equal(calls.filter(x=>x==='start_live_microphone').length,1);
      await act(async()=>button().props.onClick());
      const outputSession=micSession;
      assert(outputSession && button().props['aria-checked']);
      assert.equal(recordingChecks.at(-1).input,output.id);
      assert.equal(recordingChecks.at(-1).recordingDirectory,null);
      assert.equal(micSource,output.id);
      const otherOutput={...output,id:'render:25:replacement'};
      playbackDevices=[other,c,otherOutput];
      await act(async()=>globalThis.liveMicListener({payload:{event:'final',session:outputSession,
        textOnly:true,recordingIssue:'source'}}));
      micSession=null;
      assert.equal(button().props['aria-checked'],false);
      assert.equal(source().props.value,output.id);
      assert.equal(button().props.disabled,true);
      assert(options().some(row=>row.props.value===output.id && row.props.disabled));
      await pick(otherOutput.id);
      assert.equal(button().props.disabled,false);
      playbackDevices=[other,c,{...otherOutput,unsupported:true}];
      await act(async()=>source().props.onFocus());
      assert.equal(button().props.disabled,true);
      assert.equal(calls.filter(x=>x==='start_live_microphone').length,2);
      console.log('Mac playback renderer: explicit app and output start only, selected device and notification scope, no fallback on loss or same label, unavailable format blocked.');
      const inputFixture=process.env.OPENCC_TEST_MAC_INPUTS ?
        JSON.parse(fs.readFileSync(process.env.OPENCC_TEST_MAC_INPUTS,'utf8')) :
        [{id:'input:18:internal',kind:'microphone',default:true,label:'Built-in'},
         {id:'input:28:usb',kind:'microphone',default:false,label:'USB'}];
      const builtIn=inputFixture.find(item=>item.default);
      const usb=inputFixture.find(item=>!item.default);
      microphoneList=[builtIn,usb];
      const refresh=async()=>act(async()=>source().props.onFocus());
      await refresh();
      await pick('default:'+builtIn.id);
      const text=()=>JSON.stringify(live.toJSON());
      assert(text().includes('实时听写') && text().includes('在此开启将同步录音'));
      assert(!button().props.disabled && !button().props['aria-checked']);
      microphoneList=[{...builtIn,default:false},{...usb,default:true}];
      await refresh();
      assert.equal(source().props.value,'default');
      assert(button().props.disabled);
      await pick('mic:'+builtIn.id);
      microphoneList=[builtIn,usb];
      await refresh();
      assert.equal(source().props.value,'mic:'+builtIn.id);
      assert(!button().props.disabled && !button().props['aria-checked']);
      assert.equal(calls.filter(x=>x==='start_live_microphone').length,2);
      await act(async()=>button().props.onClick());
      assert(button().props['aria-checked'] && micSession);
      assert.equal(micSource,builtIn.id);
      assert.equal(recordingChecks.at(-1).recordingDirectory,recording.directory);
      assert.equal(recordingChecks.at(-1).overlay,undefined);
      assert(!globalThis.hotMic && !text().includes('playback-scope'));
      await act(async()=>globalThis.liveMicListener({payload:{event:'text',session:micSession,tail:'internal words'}}));
      assert(!text().includes('internal words'));
      await act(async()=>button().props.onClick());
      assert(!button().props['aria-checked'] && text().includes('录音和字幕'));
      assert(!text().includes('The final text.'));
      const save=()=>act(async()=>live.root.findAllByType('button').find(b=>b.children.includes('保存')).props.onClick());
      globalThis.liveSaveTarget=null;
      await save();
      globalThis.liveSaveTarget='/recordings/Meeting.mp3';
      await save();
      assert(text().includes('Meeting.mp3') && text().includes('Meeting.srt'));
      const invoke=window.__TAURI_INTERNALS__.invoke;
      window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{
        if(cmd!=='start_live_microphone')return invoke(cmd,args);
        assert.equal(args.input,'default:'+builtIn.id);
        globalThis.liveMicListener({payload:{event:'final',session:args.session,recordingIssue:'microphone_access'}});
      };
      await pick('default:'+builtIn.id);
      await act(async()=>button().props.onClick());
      assert(!button().props['aria-checked']);
      assert(text().includes('请在系统设置中允许 OpenCC 使用麦克风。') && text().includes('Meeting.srt'));
      window.__TAURI_INTERNALS__.invoke=invoke;
      console.log('Mac input renderer: default invalidated, named input pinned, explicit start, no overlay or insertion, stop, cancel save and retry, MP3 + SRT, permission denied preserves prior result.');
    } finally {
      if(live)await act(async()=>live.unmount());
    }
    return;
  }

  if(process.argv.includes('--live-source-discovery-only')){
    liveRequested=true;deferHostLookup=true;
    playbackDevices=[
      {kind:'application',id:'app:35:4300',label:'Example Browser',active:1},
      {kind:'output',id:'render:test',label:'Headphones',preferred:1},
    ];
    storage.set('opencc.live.ui-language.v1','zh-Hans');
    const candidate=await buildEntry(false);
    let live;
    await act(async()=>{live=Renderer.create(React.createElement(candidate.DesktopEntry));});
    const source=()=>live.root.findByProps({id:'opencc-live-source'});
    const liveSwitch=()=>live.root.findByProps({role:'switch'});
    assert.equal(source().props.disabled,false,'Pending automatic discovery must not block manual choices.');
    assert.equal(liveSwitch().props.disabled,true,'Unconfirmed discovery must not enable capture.');
    await act(async()=>source().props.onChange({target:{value:'file'}}));
    assert.equal(source().props.value,'file');
    await act(async()=>source().props.onChange({target:{value:'url'}}));
    await act(async()=>live.root.findByProps({type:'url'}).props.onChange({target:{value:'https://example.com/lesson.mp4'}}));
    assert.equal(liveSwitch().props.disabled,true,'A URL without a confirmed destination must remain Off.');
    await act(async()=>completeHostLookup({launchingHost:null,hosts:[{id:hostId,title:''},{id:secondId,title:'In use'}]}));
    assert.equal(source().props.value,'url','Late discovery must preserve the explicit manual choice.');
    assert.equal(live.root.findByProps({type:'url'}).props.value,'https://example.com/lesson.mp4');
    const pick=async value=>act(async()=>source().props.onChange({target:{value}}));
    const mediaTarget=()=>live.root.findByProps({className:'live-media'}).findByType('select');
    const setTarget=async value=>act(async()=>mediaTarget().props.onChange({target:{value}}));
    const link=()=>live.root.findByProps({type:'url'});
    const enter=async value=>act(async()=>link().props.onChange({target:{value}}));
    assert.equal(mediaTarget().props.value,'');
    await setTarget(secondId);
    assert.equal(liveSwitch().props.disabled,true,'Do not replace existing playback.');
    await setTarget(hostId);
    assert.equal(liveSwitch().props.disabled,false,'A valid draft can be explicitly started on an idle target.');
    for(const invalid of ['bad-link','file:///C:/test','https://user:secret@example.org','https://example.org/\nmedia','https://example.org/'+'片'.repeat(1400)]){
      await enter(invalid);
      assert.equal(link().props['aria-invalid'],true);
      assert.equal(link().props.value,invalid);
      assert.equal(liveSwitch().props.disabled,true);
      await act(async()=>liveSwitch().props.onClick());
      assert.equal(live.root.findByProps({id:link().props['aria-describedby']}).props.role,'alert');
    }
    const url='https://example.org/lesson?chapter=first#p2';
    await enter(url);
    assert.equal(link().props['aria-invalid'],false);
    await pick('file');
    assert.equal(mediaTarget().props.value,'','File must not inherit a URL destination.');
    await setTarget(secondId);
    await pick('url');
    assert.equal(mediaTarget().props.value,hostId);
    assert.equal(link().props.value,url);
    await pick('auto');
    assert.equal(liveSwitch().props.disabled,true,'No launching player must not default to the available microphone.');
    const button=label=>live.root.findAllByType('button').find(b=>b.children.includes(label));
    await act(async()=>button('视频链接').props.onClick());
    assert.equal(link().props.value,url);
    const drop=async paths=>act(async()=>globalThis.liveDrop({payload:{paths}}));
    await drop(['D:/wrong.exe']);
    assert.equal(source().props.value,'url');
    assert.equal(link().props.value,url);
    await drop(['D:/音乐/课程 1.MP4']);
    assert.equal(source().props.value,'file');
    assert.equal(mediaTarget().props.value,secondId,'A drop must not borrow the URL destination.');
    assert.equal(liveSwitch().props.disabled,true);
    await drop(['D:/one.wav','D:/two.mp4']);
    assert(live.root.findAllByType('bdi').some(node=>node.children.includes('课程 1.MP4')));
    await pick('url');
    assert.equal(link().props.value,url);
    assert.equal(mediaTarget().props.value,hostId);
    const scope=()=>live.root.findByProps({id:'playback-scope'}).children.join('');
    assert.equal(source().findAllByType('option').filter(row=>row.props.value==='app:35:4300').length,1);
    await pick('render:test');
    assert.match(scope(),/Headphones.*通知/);
    await pick('app:35:4300');
    assert.match(scope(),/Example Browser.*窗口和标签页/);
    assert.equal(liveSwitch().props['aria-checked'],false);
    assert.equal(live.root.findByProps({id:'opencc-live-switch-label'}).children.join(''),'实时字幕');
    assert(!JSON.stringify([...storage]).includes('app:35:4300'));
    const focused={ownerDocument:{}};
    focused.ownerDocument.activeElement=focused;
    const newOption=()=>source().findAllByType('option').filter(row=>row.props.value==='app:50:7400');
    playbackDevices.push({kind:'application',id:'app:50:7400',label:'Spoken Lesson',active:1});
    assert.equal(newOption().length,0);
    await act(async()=>source().props.onPointerDown({button:0,currentTarget:focused}));
    assert.equal(newOption().length,1,'Opening an already focused source must discover a new app.');
    assert.equal(source().props.value,'app:35:4300');
    playbackDevices=[{...playbackDevices[0],id:'app:35:7800'},playbackDevices[1]];
    await act(async()=>source().props.onKeyDown({key:'ArrowDown',altKey:true,repeat:false}));
    assert.equal(newOption().length,0,'A keyboard reopen also refreshes the source list.');
    assert.equal(source().props.value,'auto');
    assert.equal(liveSwitch().props.disabled,true,'Restarting a process must not reactivate the previous selection');
    assert.equal(recordingChecks.length,0);
    await pick('mic:physical-mic');
    assert.equal(live.root.findByProps({id:'opencc-live-switch-label'}).children.join(''),'实时听写');
    assert.equal(liveSwitch().props.disabled,false,'Explicit microphone selection remains available.');
    console.log('App and output: scope shown before start. No automatic recording, no stale process binding, no implicit fallback.');
    assert.equal(liveSwitch().props['aria-checked'],false);
    assert.equal(lastLiveRequest,null);
    assert.equal(pendingMedia,undefined);
    assert.equal(pendingDownload,null);
    assert.equal(settingsWrites.length,0);
    assert.equal(micSession,null);
    assert(!JSON.stringify([...storage]).includes('example.org'));
    await act(async()=>live.unmount());
    assert(!JSON.stringify([...storage]).includes('课程 1.MP4'));
    storage.delete('opencc.live.source.v1');
    let empty;
    await act(async()=>{empty=Renderer.create(React.createElement(candidate.DesktopEntry));});
    await act(async()=>completeHostLookup({launchingHost:null,hosts:[]}));
    const entry=label=>empty.root.findAllByType('button').find(b=>b.children.includes(label));
    await act(async()=>entry('视频链接').props.onClick());
    const urlField=()=>empty.root.findByProps({type:'url'});
    await act(async()=>urlField().props.onChange({target:{value:url}}));
    const guidance=()=>empty.root.findByProps({id:'live-media-notice'});
    assert(guidance().children.includes('暂无可用的播放应用，已保留输入。'));
    assert.equal(guidance().findAllByType('button').length,0);
    assert.equal(urlField().props.value,url);
    assert.equal(empty.root.findByProps({role:'switch'}).props.disabled,true);
    await act(async()=>globalThis.liveDrop({payload:{paths:['D:/audio.wav']}}));
    assert.equal(empty.root.findByProps({id:'opencc-live-source'}).props.value,'file');
    assert.equal(empty.root.findByProps({role:'switch'}).props['aria-checked'],false);
    assert.equal(pendingMedia,undefined);
    assert.equal(micSession,null);
    assert.equal(pendingDownload,null);
    assert.equal(settingsWrites.length,0);
    await act(async()=>empty.unmount());
    console.log('File drop and link: direct entry without a player, separate retained drafts, invalid or multiple drops rejected, no automatic mic, launch, download, settings write or URL persistence.');
    return;
  }
  if(process.argv.includes('--live-panel-scopes-only')){
    liveRequested=true;
    const invoke=window.__TAURI_INTERNALS__.invoke;
    const app='app:35:4300';
    playbackDevices=[{kind:'application',id:app,label:'Lesson',active:0}];
    modelCache[qwen]=qwenWeights;
    for(const mac of [false,true]){
      const device=mac?'metal':'cpu', id=mac?'input:12:verified':'physical-mic';
      microphoneList=[{id,kind:'microphone',label:'USB',default:true}];
      streaming={version:1,modelId:qwen,weights:qwenWeights,language:'en',device,precision:'INT8'};
      storage.clear();
      storage.set('opencc.live.ui-language.v1','zh-Hans');
      storage.set('opencc.live.processing.v1',JSON.stringify({modelId:qwen,language:'en',device}));
      storage.set('opencc.live.dictation.shortcut.v1',JSON.stringify({key:89,modifiers:6,hold:false,record:true}));
      const requests=[];
      window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{
        if(cmd==='prepare_live_recording'){
          requests.push(args);
          throw 'live_overlay_unavailable'; // Stop at the native window boundary.
        }
        const result=await invoke(cmd,args);
        return mac && cmd==='streaming_models'?result.map(item=>({...item,devices:['metal']})):result;
      };
      const candidate=await buildEntry(false,mac?'../../../macos/shared/ui/src/main.jsx':undefined);
      let live;
      await act(async()=>{live=Renderer.create(React.createElement(candidate.DesktopEntry));});
      const by=props=>live.root.findByProps(props);
      const click=props=>act(async()=>by(props).props.onClick());
      const pick=value=>act(async()=>by({id:'opencc-live-source'}).props.onChange({target:{value}}));
      if(mac){
        const menu=()=>by({id:'opencc-live-source'});
        const values=()=>menu().findAllByType('option').map(x=>x.props.value);
        const original=values();
        playbackDevices=[{kind:'application',id:'app:34:4000',label:'New player',active:1},...playbackDevices];
        await act(async()=>menu().props.onFocus());
        assert.deepEqual(values(),original,'A refresh cannot shift an open popup');
        // WebKit can close a native menu without returning a change or blur.
        const css=globalThis.CSS;
        try {
          globalThis.CSS={supports:query=>query==='selector(:open)'};
          await act(async()=>menu().props.onFocus());
          assert(values().includes('app:34:4000'),'A dismissed menu cannot freeze future discoveries');
        } finally { globalThis.CSS=css; }
        await pick(app);
        assert.equal(menu().props.value,app);
        assert(values().includes('app:34:4000'),'Closed menu reflects current discovery');
        assert.equal(requests.length,0);
      }
      await pick(app);
      await act(async()=>by({id:'opencc-record-playback'}).props.onChange({target:{checked:true}}));
      await click({role:'switch'});
      await click({'data-scene':'meeting'});
      await pick(app);
      await click({'data-live-action':'meeting'});
      await click({'data-scene':'dictation'});
      await pick('mic:'+id);
      const session=crypto.randomUUID();
      await act(async()=>globalThis.hotHandler({payload:{event:'start',session}}));
      assert.deepEqual(requests.map(r=>r.input),[app,app,id]);
      assert(requests.every(r=>r.recordingDirectory===recording.directory));
      const [video,room]=requests.map(r=>mac?r.overlay.controls:r.overlay);
      assert(video.meeting && room.meeting,'Both media and meeting have recording clocks');
      assert.equal(video.layout,undefined);
      assert.equal(room.layout,'meeting');
      assert.equal(requests[2].operation,session);
      assert.equal(requests[2].overlay.layout,undefined);
      assert(!micSession && !pendingDownload);
      await act(async()=>live.unmount());
      console.log((mac?'Mac':'Windows')+' panel scope: same recorded source, independent video and meeting, shortcut dictation, no capture on unavailable panel.');
    }
    return;
  }
  if(process.argv.includes('--live-provider-recovery-only')){
    liveRequested=true;liveDownloadEnabled=true;
    const original=window.__TAURI_INTERNALS__.invoke;
    for(const mac of [false,true]){
      const device=mac?'metal':'cpu',input='app:35:4300';
      playbackDevices=[{kind:'application',id:input,label:'Lesson',active:0}];
      storage.clear();pendingDownload=null;modelCache={};downloadSource='modelscope';streaming=null;
      settingsWrites.length=0;recordingChecks.length=0;
      storage.set('opencc.live.ui-language.v1','zh-Hans');
      storage.set('opencc.live.scenes.v1',JSON.stringify({selected:'video',sources:{video:input}}));
      storage.set('opencc.live.processing.v1',JSON.stringify({modelId:nemotron,language:'en',device}));
      let checks=0,finishInspection,attempts=0,reads=0,holdSource=false,confirmSource;
      window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{
        if(cmd==='resource_sources'){
          if(args.mode==='read')reads++;
          else if(holdSource)await new Promise(resolve=>{confirmSource=resolve;});
        }
        if(cmd==='prepare_live_model')attempts++;
        if(cmd==='live_model_resources' && ++checks===1){
          const rows=await original(cmd,args);
          return new Promise(resolve=>{finishInspection=()=>resolve(rows);});
        }
        const value=await original(cmd,args);
        return mac && cmd==='streaming_models'?value.map(item=>({...item,devices:['metal']})):value;
      };
      const candidate=await buildEntry(false,mac?'../../../macos/shared/ui/src/main.jsx':undefined);
      let live;
      await act(async()=>{live=Renderer.create(React.createElement(candidate.DesktopEntry),
        {createNodeMock:element=>element.type==='dialog'?dialogMock:null});});
      const field=label=>live.root.findAllByType('label').find(node=>node.children[0]===label).findByType('select');
      const pick=value=>act(async()=>field('识别模型').props.onChange({target:{value}}));
      const toggle=()=>live.root.findByProps({role:'switch'});
      const button=label=>live.root.findAllByType('button').find(node=>node.children.includes(label));
      const hint=()=>button('在设置中选择 Hugging Face');
      const fail=async()=>{
        await act(async()=>{void toggle().props.onClick();});
        assert.equal(pendingDownload.modelId,field('识别模型').props.value);
        await act(async()=>pendingDownload.reject(Error('internal failure')));
        assert(!JSON.stringify(live.toJSON()).includes('internal failure'));
        assert(!micSession && toggle().props['aria-checked']===false);
      };
      await act(async()=>live.root.findByProps({id:'opencc-live-source'}).props.onChange({target:{value:input}}));
      await pick(nemotron);
      assert(!toggle().props.disabled && !hint() && !attempts && !checks,'Selection must not inspect or download');
      await fail();
      assert(!button('重试') && live.root.findByProps({id:'opencc-live-instruction'}).children.includes('正在检查来源…'));
      await pick(qwen);
      await act(async()=>finishInspection());
      assert(!hint(),'A stale provider reply cannot attach to a new model');
      await fail();
      assert(button('重试') && !hint(),'Transient transfer failure only');
      await pick(nemotron);
      await fail();
      assert(hint() && !button('重试') && !button('下载'));
      assert(live.root.findByProps({id:'opencc-live-instruction'}).children.includes('模型准备失败。'));
      assert.equal(field('识别模型').props['aria-describedby'],'live-model-guidance');
      assert(!toggle().props.disabled);
      await act(async()=>hint().props.onClick({currentTarget:{isConnected:false}}));
      const provider=()=>field('模型下载来源');
      assert.equal(provider().props.value,'modelscope');
      assert.equal(downloadSource,'modelscope');
      downloadSourceFailsOnce=true;
      const switchProvider=()=>act(async()=>provider().props.onChange({target:{value:'huggingface'}}));
      await switchProvider();
      assert.equal(downloadSource,'modelscope');
      assert(hint());
      holdSource=true;
      await switchProvider();
      assert.equal(provider().props.value,'huggingface');
      assert.equal(provider().props['aria-busy'],true);
      assert(provider().props.disabled && !hint() && !button('重试'));
      assert.equal(downloadSource,'modelscope');
      const closeSettings=()=>act(async()=>{
        live.root.findByProps({'aria-label':'关闭'}).props.onClick();
        live.root.findByProps({className:'app-settings-dialog'}).props.onClose();
      });
      await closeSettings();
      assert(toggle().props.disabled && !hint() && !button('重试'));
      assert(live.root.findByProps({id:'opencc-live-instruction'}).children.join('').includes('正在保存…'));
      await act(async()=>live.root.findByProps({'aria-label':'设置'}).props.onClick());
      assert.equal(reads,1,'Reopening during a write must not read stale settings');
      assert.equal(provider().props.value,'huggingface');
      await closeSettings();
      await act(async()=>confirmSource());
      assert.equal(downloadSource,'huggingface');
      assert(!hint() && !toggle().props.disabled);
      assert.equal(live.root.findAllByProps({id:'live-source-pending'}).length,0);
      console.log('Pending source visible through close/reopen, no retry flash, no stale read and Start unlocked only after confirmation.');
      assert.equal(field('识别模型').props.value,nemotron);
      assert(!micSession && toggle().props['aria-checked']===false);
      assert.equal(attempts,3);assert.equal(checks,3);
      assert.equal(settingsWrites.length,0);
      await act(async()=>live.unmount());
      console.log((mac?'Mac':'Windows')+' provider recovery: no eager inspection, stale result dropped, transient retry, explicit source change only, failed write kept hint, selection retained, no auto-start.');
    }
    return;
  }
  if(process.argv.includes('--live-download-only')){
    liveRequested=true;liveDownloadEnabled=true;
    downloadSource='modelscope';
    playbackDevices=[{kind:'application',id:'app:35:4300',label:'Lesson',active:0}];
    storage.set('opencc.live.ui-language.v1','zh-Hans');
    storage.set('opencc.live.scenes.v1',JSON.stringify({selected:'video',sources:{video:'app:35:4300'}}));
    const candidate=await buildEntry(false);
    let live;
    await act(async()=>{live=Renderer.create(React.createElement(candidate.DesktopEntry),
      {createNodeMock:element=>element.type==='dialog'?dialogMock:null});});
    const field=label=>live.root.findAllByType('label').find(node=>node.children[0]===label).findByType('select');
    const button=label=>live.root.findAllByType('button').find(node=>node.children.includes(label));
    const toggle=()=>live.root.findByProps({role:'switch'});
    const begin=async()=>act(async()=>{void toggle().props.onClick();});
    const chooseApp=()=>act(async()=>live.root.findByProps({id:'opencc-live-source'}).props.onChange({target:{value:'app:35:4300'}}));
    const assertSinglePicker=()=>{
      const controls=live.root.findAllByType('label').filter(n=>n.children[0]==='识别模型');
      assert.equal(controls.length,1);
      const options=field('识别模型').findAllByType('option').filter(item=>item.props.value);
      assert.equal(options.length,5);
      assert(options.every(item=>!item.props.disabled));
      assert(!button('选择模型') && !button('使用') && !button('下载'));
      assert.doesNotMatch(JSON.stringify(live.toJSON()),/此来源没有该模型|当前无法下载此模型|在设置中选择 Hugging Face/);
    };
    const chooseModel=value=>act(async()=>field('识别模型').props.onChange({target:{value}}));
    for(const scene of ['meeting','dictation','video']){
      await act(async()=>live.root.findByProps({'data-scene':scene}).props.onClick());
      assertSinglePicker();
    }
    await chooseApp();
    await chooseModel('rumble-2-flash');
    assert.equal(field('识别模型').props.value,'rumble-2-flash');
    assert(toggle().props.disabled,'No installed backend must block starting only');
    await chooseModel(qwen);
    assert.equal(pendingDownload,null);
    assert.equal(button('下载'),undefined);
    assert.equal(button('使用'),undefined);
    assert.equal(field('设备').props.value,'cpu');
    assert.equal(settingsWrites.length,0);
    await act(async()=>live.root.findByProps({'aria-label':'设置'}).props.onClick());
    const source=()=>field('模型下载来源');
    assert.equal(source().props.value,'modelscope');
    const modelAction=label=>live.root.findAllByType('button').find(b=>
      b.props['aria-describedby']==='folder-models' && b.children.includes(label));
    nextFolder='D:/Live Models';
    await act(async()=>modelAction('选择文件夹…').props.onClick());
    assert.equal(source().props.disabled,true);
    const help=live.root.findByProps({id:source().props['aria-describedby']});
    assert(help.children.includes('重新打开 OpenCC 后，再为新模型文件夹选择下载来源。'));
    await act(async()=>source().props.onChange({target:{value:'huggingface'}}));
    assert.equal(downloadSource,'modelscope');
    await act(async()=>modelAction('恢复默认').props.onClick());
    assert(!source().props.disabled && !source().props['aria-describedby']);
    assert.equal(pendingDownload,null);
    assert.equal(toggle().props['aria-checked'],false);
    legacyLiveSource=true;
    await act(async()=>source().props.onChange({target:{value:'modelscope'}}));
    assert.equal(source().props.value,'modelscope');
    assert.equal(source().props.disabled,true);
    assert.equal(live.root.findByProps({role:'alert'}).children[0],'请更新 OpenCC 后再更改下载来源。');
    assert.equal(button('重试'),undefined);
    assert.equal(pendingDownload,null);
    assert.equal(toggle().props['aria-checked'],false);
    legacyLiveSource=false;
    await act(async()=>{
      live.root.findByProps({'aria-label':'关闭'}).props.onClick();
      live.root.findByType('dialog').props.onClose();
    });
    await begin();
    const cancelled=pendingDownload;
    assert.equal(cancelled.modelId,qwen);
    assert.equal(recordingChecks.at(-1).pendingModel,true);
    assert.equal(recordingChecks.at(-1).overlay.stop,'停止');
    assert.equal(recordingChecks.at(-1).overlay.preparing,'正在准备模型…');
    const meter=()=>live.root.findByType('progress').props;
    assert.equal(meter().value,undefined,'A pending transfer has no percentage');
    const progress=(stage,bytesDone,bytesTotal,activity={})=>act(async()=>globalThis.liveModelProgress({
      payload:{stage,bytesDone,bytesTotal,modelId:qwen,operation:cancelled.operation,...activity}}));
    await progress('timing',1,2);
    assert.equal(meter().value,undefined,'Ignore late progress for a previous resource');
    await progress('model',null,null,{phase:'checking'});
    assert.equal(meter().value,undefined);
    await progress('model',0,4194304,{phase:'download',status:'active',download:{state:'opening',provider:'modelscope'}});
    assert.equal(meter().value,undefined);
    await progress('model',4194304,4194304,{phase:'download',status:'complete'});
    assert.equal(meter().value,undefined,'Cache hits are not downloads');
    await progress('model',1048576,4194304,{phase:'download',fileIndex:2,fileCount:3,
      download:{state:'receiving',provider:'modelscope',rateBytesPerSecond:524288}});
    assert.equal(meter().value,1048576);
    assert.equal(meter().max,4194304);
    await act(async()=>new Promise(resolve=>setTimeout(resolve,510)));
    const caption=captionPhases.at(-1).progressText;
    for(const piece of ['下载资源','Qwen3-ASR 0.6B INT8','当前文件 2/3 · 25%','1.0 MB / 4.0 MB']){
      assert(caption.includes(piece),caption);
      assert(live.root.findAllByType('progress').length===1);
    }
    const details=live.root.findByProps({className:'live-preparation-detail'}).findAllByType('bdi');
    assert(details.some(node=>node.children.join('')==='下载资源'));
    for (const piece of ['ModelScope','512.0 KB/s','当前文件 2/3','1.0 MB / 4.0 MB'])
      assert(details.some(node=>node.children.join('').includes(piece)),piece);
    assert(live.root.findByType('output').children.includes('下载资源'));
    assert.equal(meter()['aria-label'],'下载资源');
    // Replay the previously captured native Qwen 0.6B INT8 download counter.
    await progress('model',421084000,1166916256,{phase:'download',status:'active',download:{state:'receiving',provider:'modelscope'}});
    await act(async()=>new Promise(resolve=>setTimeout(resolve,460)));
    assert.equal(meter().value,421084000);
    assert.match(captionPhases.at(-1).progressText,/36% · 401.6 MB \/ 1112.9 MB/);
    console.log('Saved download byte sample, replayed: '+captionPhases.at(-1).progressText);
    await progress('model',null,null,{phase:'verify'});
    assert.equal(meter().value,undefined);
    assert(live.root.findByType('output').children.includes('校验资源'));
    console.log('Matched transfer and overlay: '+caption);
    assert.equal(captionPhases.at(-1).session,cancelled.operation);
    assert.equal(liveRequests.length,0);
    assert.equal(toggle().props['aria-checked'],false);
    await act(async()=>button('取消').props.onClick());
    assert.deepEqual(cancelledDownloads,[cancelled.operation]);
    await act(async()=>cancelled.resolve());
    assert.equal(liveRequests.length,0,'Cancelled late success cannot enable capture');
    assert.equal(streaming.modelId,nemotron);
    await begin();
    await act(async()=>pendingDownload.reject(Error('private transfer detail')));
    assert(button('重试'));
    assert(!JSON.stringify(live.toJSON()).includes('private transfer detail'));
    assert.equal(liveRequests.length,0);
    await act(async()=>{button('重试').props.onClick();});
    assert.equal(pendingDownload.modelId,qwen);
    modelCache[qwen]=qwenWeights;
    await act(async()=>pendingDownload.resolve());
    assert.deepEqual(settingsWrites,[{modelId:qwen,device:'cpu',language:'en'}]);
    assert.equal(micSource,'app:35:4300');
    assert(micSession);
    assert.equal(liveRequests.length,0);
    const finished=pendingDownload.operation;
    await act(async()=>toggle().props.onClick());
    await act(async()=>toggle().props.onClick());
    assert.equal(pendingDownload.operation,finished,'Cache hit must skip preparation');
    await act(async()=>toggle().props.onClick());
    await act(async()=>live.unmount());
    console.log('Managed model prepared only on Start. Cancellation, retry, exact target and cache hit passed with simulated replies.');
    pendingDownload=null;
    downloadSource='modelscope';
    const writes=settingsWrites.length, starts=liveRequests.length;
    delete modelCache[nemotron];
    await act(async()=>{live=Renderer.create(React.createElement(candidate.DesktopEntry),
      {createNodeMock:element=>element.type==='dialog'?dialogMock:null});});
    await chooseApp();
    await chooseModel(nemotron);
    assertSinglePicker();
    assert.equal(field('识别模型').props.value,nemotron);
    assert(!toggle().props.disabled);
    assert.equal(toggle().props['aria-checked'],false);
    assert.equal(downloadSource,'modelscope');
    assert.equal(settingsWrites.length,writes);
    assert.equal(liveRequests.length,starts);
    assert.equal(pendingDownload,null);
    await act(async()=>live.unmount());
    console.log('Five choices in one picker across all three scenes, including cold cache and missing runtime. No provider detour or implicit start.');
    return;
  }
  if(process.argv.includes('--live-entry-only')){
    liveRequested=true;
    const candidate=await buildEntry(false);
    for(const locale of ['zh-Hans','en']){
      storage.set('opencc.ui-language.v1',locale);
      let live;
      await act(async()=>{
        live=Renderer.create(React.createElement(candidate.DesktopEntry),{
          createNodeMock:element=>element.type==='dialog'?dialogMock:null,
        });
        await new Promise(resolve=>setTimeout(resolve,25));
      });
      assert(live.root.findByProps({id:'opencc-live-source'}));
      assert.equal(live.root.findAllByProps({role:'switch'}).length,1);
      assert.equal(live.root.findByProps({role:'switch'}).props.disabled,false,
        'An idle connected host can wait for playback when a model is ready.');
      assert(live.root.findAllByType('p').some(node=>node.children.join('')===
        (locale==='en'?'No media is open in VLC':'VLC 尚未打开媒体')));
      const options=live.root.findByProps({id:'opencc-live-source'}).findAllByType('option');
      assert(options.some(option=>option.props.value==='file'));
      assert(options.some(option=>option.props.value==='url'));
      assert(options.some(option=>option.props.value==='mic:physical-mic'),
        'Entering from VLC must not remove microphones from the single source list.');
      assert.equal(lastLiveRequest,null,'Idle entry must not start recognition.');
      assert.equal(live.root.findAllByType('table').length,1,'Incomplete metrics must not remove model selection.');
      assert.equal(live.root.findAllByProps({'data-field':'shown'}).length,0,'Missing host-visible timing must not be invented.');
      assert(!live.root.findAllByType('option').some(option=>option.children.join('')==='实时优先'),
        'A real-time sort must not be advertised without comparable timing.');
      assert(!/官方流式参考|Official streaming reference/.test(JSON.stringify(live.toJSON())));
      assert.equal(live.root.findAllByType('tr').filter(row=>row.props['data-model-id']?.startsWith('qwen3-asr-')).length,2);
      await act(async()=>live.unmount());
    }
    storage.set('opencc.ui-language.v1','zh-Hans');
    const ready=await buildEntry(true);
    let live;
    await act(async()=>{
      live=Renderer.create(React.createElement(ready.DesktopEntry));
      await new Promise(resolve=>setTimeout(resolve,25));
    });
    const text=node=>node.children.filter(child=>typeof child==='string').join('');
    const button=label=>live.root.findAllByType('button').find(node=>text(node)===label);
    const liveSwitch=()=>live.root.findByProps({role:'switch'});
    const status=()=>live.root.findByType('output').children.join('');
    await act(async()=>liveSwitch().props.onClick());
    assert.equal(status(),'等待播放');
    liveState={...liveState,playback:'playing',audioActive:true};
    await act(async()=>{await new Promise(resolve=>setTimeout(resolve,650));});
    assert.equal(status(),'识别中');
    assert.equal(live.root.findByProps({className:'live-recognition'}).props['data-active'],true);
    liveState={...liveState,error:'private worker detail',errorKind:'model'};
    await act(async()=>{await new Promise(resolve=>setTimeout(resolve,650));});
    assert.equal(status(),'无法继续生成字幕。');
    assert.equal(live.root.findByProps({className:'live-recognition'}).props['data-active'],false,
      'An error must never retain the recognizing indicator.');
    assert(button('停止'));
    assert(!JSON.stringify(live.toJSON()).includes('private worker detail'));
    liveState={...liveState,error:'',errorKind:''};
    await act(async()=>{await new Promise(resolve=>setTimeout(resolve,650));});
    const beforeChange=liveRequests.length;
    const language=()=>live.root.findAllByType('label').find(node=>node.children[0]==='源语言').findByType('select');
    await act(async()=>language().props.onChange({target:{value:'zh-CN'}}));
    assert(live.root.findByProps({'aria-labelledby':'live-change-title'}));
    await act(async()=>button('取消').props.onClick());
    assert.equal(language().props.value,'en');
    assert.equal(liveRequests.length,beforeChange,'Cancelling a setting change must leave recognition untouched.');
    await act(async()=>language().props.onChange({target:{value:'zh-CN'}}));
    await act(async()=>button('停止').props.onClick());
    assert.equal(liveState.enabled,false);
    assert.equal(language().props.value,'zh-CN');
    assert.equal(liveRequests.length,beforeChange+1);
    assert.equal(liveRequests.at(-1).enabled,false,'Applying a setting must not automatically restart.');
    await act(async()=>language().props.onChange({target:{value:'en'}}));
    liveState={...liveState,enabled:false,playback:'ended'};
    await act(async()=>{await new Promise(resolve=>setTimeout(resolve,650));});
    assert.equal(status(),'播放结束','EOF remains visible after the host confirms Off.');
    assert.equal(live.root.findByProps({className:'live-recognition'}).props['data-active'],false);
    liveState={...liveState,playback:'waiting'};
    await act(async()=>{await new Promise(resolve=>setTimeout(resolve,650));});
    liveRequests.length=0;lastLiveRequest=null;
    await act(async()=>{button('选择文件…').props.onClick();await new Promise(resolve=>setTimeout(resolve,20));});
    assert.equal(live.root.findByProps({id:'opencc-live-source'}).props.value,'file');
    assert.equal(button('播放并显示实时字幕'),undefined,'Media uses the same Live switch, not a second start button.');
    await act(async()=>{live.root.findByProps({role:'switch'}).props.onClick();await Promise.resolve();});
    assert(pendingMedia);
    await act(async()=>{await button('取消开启').props.onClick();await new Promise(resolve=>setTimeout(resolve,20));});
    assert.equal(cancelledMedia.requestId,pendingMedia.requestId);
    assert.equal(cancelledMedia.hostId,hostId);
    await act(async()=>{finishMediaRequest();await new Promise(resolve=>setTimeout(resolve,20));});
    assert.equal(lastLiveRequest,null,'A late open acknowledgement must not start recognition after cancel.');
    rejectMedia=true;
    await act(async()=>{
      live.root.findByProps({id:'opencc-live-source'}).props.onChange({target:{value:'url'}});
      await new Promise(resolve=>setTimeout(resolve,20));
    });
    await act(async()=>live.root.findByProps({type:'url'}).props.onChange({target:{value:'bad-link'}}));
    await act(async()=>{
      live.root.findByProps({role:'switch'}).props.onClick();
      await new Promise(resolve=>setTimeout(resolve,30));
    });
    assert.equal(live.root.findByProps({id:'opencc-live-source'}).props.disabled,false,
      'Rejected input must release controls after its own cancellation receipt.');
    assert.equal(live.root.findByProps({type:'url'}).props.value,'bad-link');
    assert(live.root.findAllByProps({role:'alert'}).some(node=>text(node)==='请输入有效的 HTTP 或 HTTPS 视频 URL。'));
    assert.equal(live.root.findByProps({role:'switch'}).props.disabled,true);
    assert(liveRequests.every(request=>request.enabled===false),'Rejected media must never issue On.');
    await act(async()=>{
      live.root.findByProps({id:'opencc-live-source'}).props.onChange({target:{value:'mic:physical-mic'}});
      await new Promise(resolve=>setTimeout(resolve,20));
    });
    assert.equal(live.root.findByProps({id:'opencc-live-switch-label'}).children.join(''),'实时听写',
      'An explicit microphone choice must leave the VLC workflow even when launched by VLC.');
    const beforeMicRequests=liveRequests.length;
    await act(async()=>live.root.findByProps({role:'switch'}).props.onClick());
    assert.equal(micSource,'physical-mic');
    assert.equal(liveRequests.length,beforeMicRequests,'Microphone On must not start a VLC session.');
    await act(async()=>live.root.findByProps({role:'switch'}).props.onClick());
    assert.equal(live.root.findAllByType('textarea').length,0);
    await act(async()=>live.unmount());
    hostLookupFails=true;
    runtimeAbsent=true;setupPresent=true;
    storage.set('opencc.live.source.v1','auto');
    await act(async()=>{live=Renderer.create(React.createElement(candidate.DesktopEntry));await new Promise(resolve=>setTimeout(resolve,25));});
    assert.equal(live.root.findByProps({id:'opencc-live-source'}).props.disabled,false,
      'A failed host read must not lock file and URL choices.');
    assert.equal(live.root.findByProps({id:'opencc-live-switch-label'}).children.join(''),'实时字幕',
      'An unknown launching host must never silently resolve to a microphone.');
    await act(async()=>live.root.findByProps({id:'opencc-live-source'}).props.onChange({target:{value:'url'}}));
    assert(live.root.findByProps({type:'url'}));
    await act(async()=>live.root.findByProps({type:'url'}).props.onChange({target:{value:'https://example.com/video.mp4'}}));
    assert(!JSON.stringify(live.toJSON()).includes('开启实时字幕后，将在所选播放器打开链接。'));
    assert(!JSON.stringify(live.toJSON()).includes('请先打开兼容播放器'));
    assert.equal(micSession,null);
    assert(live.root.findAllByType('p').some(node=>text(node).includes('实时字幕组件不可用。')));
    assert(!live.root.findAllByType('small').some(node=>text(node)==='此设备缺少实时字幕组件。'),
      'One missing installation must not be repeated as a per-model hardware limitation.');
    await act(async()=>button('修复安装…').props.onClick());
    assert.equal(setupOpened,1,'Recovery opens only the existing maintenance UI.');
    assert.equal(micSession,null);
    await act(async()=>live.unmount());
    console.log('Live source, idle entry, single-action media, cancellation and microphone-isolation regressions passed (simulated native messages).');
    return;
  }
  let tree;await act(async()=>{
    tree=Renderer.create(React.createElement(entry.App),{createNodeMock:element=>element.type==='dialog'?dialogMock:null});
    await new Promise(r=>setTimeout(r,30));
  });
  const select=label=>tree.root.findAllByType('label').find(x=>x.children[0]===label).findByType('select');
  async function set(label,value){await act(async()=>{select(label).props.onChange({target:{value}});await Promise.resolve()});}
  await act(async()=>{tree.root.findByProps({'aria-label':'设置'}).props.onClick();});
  assert.equal(dialogMock.open,true);
  assert.equal(tree.root.findByProps({className:'app-settings-version'}).children.join(''),'OpenCC ' + require('./src-tauri/tauri.conf.json').version);
  assert.equal(tree.root.findAllByProps({id:'opencc-streaming-settings'}).length,0);
  assert.equal(tree.root.findAllByProps({'aria-labelledby':'opencc-live-title'}).length,0);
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
  assert.equal(select('模型下载来源').props.value,'auto');
  await set('模型下载来源','modelscope');
  assert.equal(select('模型下载来源').props.value,'modelscope');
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
  await act(async()=>tree.unmount());
  liveRequested=true;
  storage.set('opencc.ui-language.v1','zh-Hans');
  const large='qwen3-asr-1.7b';
  streaming=null;
  modelCache={ [large]:qwenWeights };
  await act(async()=>{
    tree=Renderer.create(React.createElement(entry.DesktopEntry),{createNodeMock:element=>element.type==='dialog'?dialogMock:null});
  });
  const liveSwitch=()=>tree.root.findByProps({className:'live-main-action'});
  const liveStatus=()=>tree.root.findByType('output').children.join('');
  const confirmButton=text=>tree.root.findAllByType('button').find(button=>button.children.includes(text));
  const modelRow=id=>tree.root.findByProps({'data-model-id':id});
  const useModel=async id=>set('识别模型',id);
  assert.equal(tree.root.findByType('h1').children[0],'OpenCC Live');
  assert.equal(tree.root.findByType('h1').parent.findAllByType('p').length,0);
  assert.equal(tree.root.findByProps({id:'opencc-live-source'}).findAllByType('option')[0].children.join(''),'自动 · 当前播放器');
  assert.equal(dialogMock.open,false,'Live opens directly with settings closed.');
  await act(async()=>tree.root.findByProps({'aria-label':'设置'}).props.onClick());
  assert.equal(dialogMock.open,true);
  assert.equal(tree.root.findAllByProps({'aria-labelledby':'folder-models'}).length,1);
  assert.equal(tree.root.findAllByProps({'aria-labelledby':'folder-subtitles'}).length,0,
    'Live must not change the offline subtitle directory.');
  assert.equal(tree.root.findAllByProps({'aria-labelledby':'folder-downloads'}).length,0,
    'Live must not change the offline download directory.');
  assert.equal(tree.root.findAllByProps({'aria-labelledby':'host-integrations-title'}).length,0);
  assert.deepEqual(select('模型下载来源').findAllByType('option').map(option=>option.props.value),['auto','modelscope','huggingface']);
  await set('模型下载来源','huggingface');
  assert.equal(select('模型下载来源').props.value,'huggingface');
  downloadSourceFailsOnce=true;
  await set('模型下载来源','modelscope');
  assert.equal(select('模型下载来源').props.value,'huggingface');
  assert.equal(downloadSource,'huggingface');
  assert.equal(tree.root.findByProps({role:'alert'}).children[0],'下载来源未更改。');
  await act(async()=>{
    tree.root.findByProps({'aria-label':'关闭'}).props.onClick();
    tree.root.findByType('dialog').props.onClose();
  });
  assert.equal(tree.root.findByProps({className:'fields live-controls'}).findAllByType('select').length,3);
  const qwenRows=()=>tree.root.findAllByType('tr').filter(row=>row.props['data-model-id']?.startsWith('qwen3-asr-'));
  assert.equal(qwenRows().length,2);
  assert.equal(liveSwitch().props.disabled,true);
  for(const removed of ['选择模型文件','参考测试设备','测试详情与四档速度排名','待测','LibriSpeech','推理占用']){
    assert(!JSON.stringify(tree.toJSON()).includes(removed),removed);
  }
  await set('设备','cpu');
  await useModel(qwen);
  assert.equal(streaming,null);
  await act(async()=>liveSwitch().props.onClick());
  assert(confirmButton('重试'));
  assert.equal(liveRequests.length,0);
  await useModel(large);
  assert.equal(liveSwitch().props.disabled,false);
  await act(async()=>liveSwitch().props.onClick());
  assert.equal(streaming.modelId,large);
  assert.equal(streaming.weights,qwenWeights);
  assert.equal(liveSwitch().props.role,'switch');
  assert.equal(liveSwitch().props['aria-checked'],true);
  assert.equal(liveSwitch().props['aria-labelledby'],'opencc-live-switch-label');
  assert.equal(liveStatus(),'等待播放');
  liveState={...liveState,playback:'playing'};
  await act(async()=>{await new Promise(resolve=>setTimeout(resolve,650))});
  assert.equal(liveStatus(),'等待音频');
  const indicator=()=>tree.root.findByProps({className:'live-recognition'}).props['data-active'];
  assert.equal(indicator(),false);
  liveState={...liveState,hasAudio:true,audioActive:true};
  await act(async()=>{await new Promise(resolve=>setTimeout(resolve,650))});
  assert.equal(liveStatus(),'识别中');
  assert.equal(indicator(),true);
  liveState={...liveState,captionsPublished:true};
  await act(async()=>{await new Promise(resolve=>setTimeout(resolve,650))});
  assert.equal(liveStatus(),'识别中');
  assert.equal(indicator(),true);
  liveState={...liveState,playback:'paused'};
  await act(async()=>{await new Promise(resolve=>setTimeout(resolve,650))});
  assert.equal(liveStatus(),'已暂停');
  assert.equal(indicator(),false);
  liveState={...liveState,playback:'ending'};
  await act(async()=>{await new Promise(resolve=>setTimeout(resolve,650))});
  assert.equal(liveStatus(),'正在定稿…');
  liveState={...liveState,playback:'ended'};
  await act(async()=>{await new Promise(resolve=>setTimeout(resolve,650))});
  assert.equal(liveStatus(),'播放结束');
  liveState={...liveState,playback:'playing',audioActive:true};
  rejectLiveStop=true;
  await act(async()=>liveSwitch().props.onClick());
  const originalStop=lastLiveRequest;
  assert.equal(originalStop.enabled,false);
  assert.equal(liveStatus(),'识别中','An unconfirmed stop preserves an authoritative active state.');
  assert.equal(indicator(),true);
  await act(async()=>confirmButton('再次关闭').props.onClick());
  assert.equal(lastLiveRequest.enabled,false);
  assert.equal(lastLiveRequest.hostId,originalStop.hostId);
  assert.notEqual(lastLiveRequest.requestId,originalStop.requestId);
  liveState={...liveState,enabled:false,ready:false,requestId:originalStop.requestId};
  rejectLiveStop=false;
  await act(async()=>{await new Promise(resolve=>setTimeout(resolve,650))});
  assert.equal(confirmButton('再次关闭'),undefined,'The original stop can still be acknowledged.');
  assert.equal(liveStatus(),'已关闭');
  const activeQwen=[qwen,large];
  const metric=(id,field)=>modelRow(id).findByProps({'data-field':field});
  const qualityText=id=>metric(id,'quality').findByType('strong').children.join('');
  const englishQuality=activeQwen.map(qualityText);
  assert.deepEqual(englishQuality, ['2.54%', '1.95%']);
  for (const id of activeQwen) for (const field of ['first','commit','speed','quality']) {
    assert(metric(id,field).findByType('dd').children.length > 0, field);
  }
  for(const id of activeQwen) assert.equal(modelRow(id).props['data-rank'],undefined);
  const languageOptions=select('源语言').findAllByType('option').map(option=>option.props.value);
  assert.deepEqual(languageOptions,[...new Set(['en','zh-CN',...qwenLanguages])],
    'Regional English choices must remain distinct from Qwen English.');
  assert.equal(qwenLanguages.length,30);
  assert.equal(metric(qwen,'speed').findByType('dd').children.join(''),'2×');
  await set('设备','gpu');
  assert.equal(metric(qwen,'speed').findByType('dd').children.join(''),'9.12×');
  assert.equal(qwenRows().length,2);
  assert.deepEqual(activeQwen.map(qualityText),englishQuality);
  for(const id of activeQwen) assert.equal(modelRow(id).props['data-rank'],undefined);
  await set('设备','cpu');
  await set('源语言','ja');
  assert.equal(streaming.language,'en','Changing language keeps the applied profile intact until Start.');
  await useModel(large);
  assert.equal(streaming.language,'en');
  await set('源语言','zh-CN');
  assert.equal(qwenRows().length,2);
  assert.equal(modelRow(large).props['data-rank'],undefined);
  assert.equal(qualityText(large),'2.84%');
  assert.equal(qualityText(qwen),'3.4%');
  assert.equal(metric(large,'quality').findByType('dt').children.join(''),'官方字错率');
  assert.equal(streaming.language,'en');
  await useModel(large);
  assert.equal(liveSwitch().props.disabled,false);
  await act(async()=>liveSwitch().props.onClick());
  assert.equal(streaming.language,'zh-CN');
  const source=()=>tree.root.findByProps({id:'opencc-live-source'});
  await act(async()=>source().props.onChange({target:{value:'host:'+secondId}}));
  assert.equal(liveState.enabled,true,'Changing an active setting requires confirmation.');
  assert.equal(tree.root.findByProps({id:'live-change-title'}).children.join(''),'从当前播放器换成Second？实时字幕会停止。');
  await act(async()=>confirmButton('取消').props.onClick());
  assert.equal(source().props.value,'auto');
  await act(async()=>source().props.onChange({target:{value:'host:'+secondId}}));
  await act(async()=>confirmButton('停止').props.onClick());
  assert.equal(liveState.enabled,false,'Switching the source stops the old host.');
  assert.equal(source().props.value,'host:'+secondId);
  assert.equal(tree.root.findAllByType('textarea').length,0);
  assert.equal(liveSwitch().props['aria-checked'],false,'Switching sources does not activate the new host.');
  await act(async()=>tree.unmount());
  const blocked=await buildEntry(false);
  for (const [locale,message] of [
    ['zh-Hans','VLC 尚未打开媒体'],
    ['en','No media is open in VLC'],
  ]) {
    storage.set('opencc.ui-language.v1',locale);
    await act(async()=>{tree=Renderer.create(React.createElement(blocked.DesktopEntry));});
    assert(tree.root.findAllByType('p').some(node=>node.children.join('')===message));
    assert.equal(tree.root.findAllByType('table').length,1,'Model inventory remains visible without complete comparisons.');
    assert.equal(tree.root.findAllByProps({role:'switch'}).length,1);
    assert.equal(tree.root.findByProps({role:'switch'}).props.disabled,false);
    await act(async()=>tree.unmount());
  }
  console.log('OpenCC selection and OpenCC Live language, benchmark, settings and host switch contracts passed.');
}
main().catch(error=>{console.error(error);process.exit(1)});
