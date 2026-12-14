const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),Module=require('node:module'),esbuild=require('esbuild');
const React=require('react'),Renderer=require('react-test-renderer'),{act}=Renderer;
const wait=ms=>new Promise(r=>setTimeout(r,ms));
async function main(){
 const originalPerformance=global.performance;let displayOffset=0;global.performance={now:()=>originalPerformance.now()+displayOffset};
 const virtual={name:'ordinary-worker-event-fixture',setup(b){b.onResolve({filter:/^@tauri-apps\/api\/event$/},()=>({path:'event',namespace:'fixture'}));b.onLoad({filter:/.*/,namespace:'fixture'},()=>({contents:'export const listen=async(name,cb)=>{if(name!=="opencc-worker")return ()=>{};globalThis.__activeProgressEvent=cb;return ()=>{delete globalThis.__activeProgressEvent;};}',loader:'js'}));}};
 const bundle=await esbuild.build({nodePaths:process.env.NODE_PATH?.split(path.delimiter)??[],entryPoints:[path.join(__dirname,'src/main.jsx')],bundle:true,platform:'node',format:'cjs',write:false,external:['react','react-dom/client'],loader:{'.css':'empty'},plugins:[virtual]});
 const mod=new Module(path.join(__dirname,'progress-component-fixture.cjs'),module);mod.filename=path.join(__dirname,'progress-component-fixture.cjs');mod.paths=Module._nodeModulePaths(__dirname);mod._compile(bundle.outputFiles[0].text,mod.filename);
 global.crypto=require('node:crypto').webcrypto;global.localStorage={getItem:()=>null,setItem:()=>{}};global.document={documentElement:{},getElementById:()=>null};
 const applyFailure=process.argv[4]==='failure',nativeError='The selected processing audio could not be confirmed in the native player. 取消处理 C:/用户/{0}.wav';
 const sourceApp=process.argv[3]??'AutoSubs',isSe=sourceApp==='Subtitle Edit';
 const storageFull=process.argv[4]==='storage-full';
 const hostLocale=storageFull&&!isSe?{source:'autosubs',resolution:'host-i18next'}:{source:'subtitle-edit',resolution:'native-culture'};
 const {createUiTranslator}=await import('./src/ui-locale.mjs'); const presentation={uiLocale:process.argv[2]??'zh-Hans',configuredLanguage:'fixture',...hostLocale},ui=createUiTranslator(presentation).t,media={mode:'file',filePath:'D:/component-only.wav'},ctx={source:sourceApp,sessionId:'s',filename:null,subtitles:[],speakers:[],media,presentation};
 const source={documentId:'doc',documentRevision:'r',presentation,visible:{filename:null,subtitles:[],media},capabilities:isSe?{createNewWindow:true,safeAutoApply:false}:{createNew:true,safeAutoApply:true}};
 const runtime=JSON.parse(fs.readFileSync(path.join(__dirname,'test-runtime-status.fixture.json'))),sent=[];let applyResolve,applyPending=false;
 global.window={__TAURI_INTERNALS__:{invoke:async(cmd,args)=>{if(cmd==='get_source_context')return ctx;if(cmd==='get_runtime_status')return{status:runtime};if(cmd==='host_request'&&args.action==='media-tool-probe')return{status:'ok',payload:{usable:true,path:'D:/component-only-ffmpeg.exe',sha256:'c'.repeat(64)}};if(cmd==='host_request'&&args.action==='snapshot')return{status:'ok',payload:source};if(cmd==='start_generation'){sent.push(args);return;}if(cmd==='host_request'&&args.action==='apply'){applyPending=true;return new Promise(resolve=>{applyResolve=()=>resolve(applyFailure?{status:'unknown',payload:{operationId:args.operationId,status:'failed',displayed:false,persisted:false,error:nativeError}}:{status:'ok',payload:{operationId:args.operationId,displayed:true,persisted:true}});});}if(['release_media','record_start','record_cancel','cancel_generation','verify_prepared','record_apply','record_state_probe'].includes(cmd))return;throw Error('Unexpected '+cmd);}}};
 let tree;await act(async()=>{tree=Renderer.create(React.createElement(mod.exports.App));await wait(25);});
 if(presentation.uiLocale==='en-US'){assert.ok(tree.root.findByType('header').findAllByType('p').some(p=>p.children.join('')===sourceApp+' · Source context'));assert.ok(tree.root.findAllByType('p').some(p=>p.children.join('')==='Subtitles: 0 · Speakers: 0'));}
 const panel=()=>tree.root.findAllByProps({className:'processing-progress'}),text=()=>JSON.stringify(panel()[0].toJSON?.()??panel()[0].findByProps({className:'processing-stage'}).children);
 const fields=(label,type)=>tree.root.findAllByType('label').find(x=>x.children[0]===ui(label)).findByType(type);
 for(const[label,value]of[['设备','cpu'],['源语言','zh'],['识别模型','qwen17']])await act(async()=>{fields(label,'select').props.onChange({target:{value}});});
 assert.equal(fields('音轨（混合声道）','input').props.value,'0');
 const start=()=>tree.root.findAllByType('button').find(x=>x.children.includes(ui('生成字幕')));
 await act(async()=>{start().props.onClick();await wait(10);});assert.equal(sent.length,1);assert.equal(panel().length,1);assert.equal(panel()[0].props['aria-busy'],true);assert.equal(panel()[0].findByType('progress').props.value,undefined,'Progress is indeterminate before measured feedback');
 const event=async payload=>act(async()=>{global.__activeProgressEvent({payload});await wait(270);});
 const id=sent[0].requestId;
 if(process.argv[4]==='language-error'){
   const raw='Source checkpoint has an invalid language value';
   await event({kind:'terminal',requestId:id,result:{status:'failed',stage:'transcribe',error:raw}});
   assert.equal(panel()[0].props['aria-busy'],false);
   assert.equal(panel()[0].findByProps({className:'processing-stage'}).children.join(''),ui('无法确定源语言。请手动选择源语言后重试。'));
   assert.ok(!text().includes(raw));
   assert.equal(applyPending,false);
   tree.unmount();global.performance=originalPerformance;
   console.log('PASS: localized source-language recovery, no raw worker error.');
   return;
 }
 if(storageFull) {
   const target='Z:\\OpenCC\\cache.1\\归档\\opencc';
   const diagnostic='Insufficient disk space on the volume containing \\\\?\\'+target+'. Free space on that volume, then retry.';
   await event({kind:'terminal',requestId:id,result:{status:'failed',stage:'prepare',error:diagnostic}});
   assert.equal(panel()[0].props['aria-busy'],false);
   assert.equal(tree.root.findByType('main').props.lang,presentation.uiLocale);
   const stage=panel()[0].findByProps({className:'processing-stage'}).children.join('');
   assert.equal(stage,ui('目标路径 {0} 所在卷空间不足。请释放该卷空间后重试。').replace('{0}',target));
   assert.ok(stage.includes(target)&&!stage.includes(diagnostic));
   assert.equal(panel()[0].findAllByType('details').length,0);
   assert.ok(!text().includes(diagnostic));
   assert.equal(applyPending,false);
   tree.unmount();global.performance=originalPerformance;
   console.log('PASS: localized disk guidance retains the target path, without raw worker diagnostics.');
   return;
 }
 await event({kind:'event',requestId:id,frame:{kind:'resource',activity:{modelId:'qwen3-forced-aligner-0.6b',role:'align',phase:'loading',status:'active',unitsDone:3,unitsTotal:9,unit:'region',bytesDone:4096,bytesTotal:8192,fileIndex:1,fileCount:2}}});
 if(presentation.uiLocale==='en-US'){assert.ok(text().includes('Loading model · Alignment model…'));const visible=panel()[0].findAll(x=>['processing-stage','processing-detail','processing-counts'].includes(x.props.className)).flatMap(x=>x.children).join(' ');assert.ok(!/\p{Script=Han}/u.test(visible),visible);assert.ok(visible.includes('Completed 3/9 speech segments'));assert.ok(visible.includes('Current file 1/2'));}
 for(const[phase,message]of[['prepare','progressSteps.loading'],['transcribe','progressSteps.transcribe'],['refine','progressSteps.align'],['refine','progressSteps.translate']]){await event({kind:'event',requestId:id,frame:{kind:'progress',phase,percent:25,message}});assert.equal(panel().length,1);assert.equal(panel()[0].props['aria-busy'],true);}
 assert.equal(panel()[0].findByType('progress').props.value,25,'Shows measured translation stage progress');
 assert.ok(panel()[0].findByProps({className:'elapsed'}).children.join('').match(/0:0[1-9]/),'Elapsed time continues without fine-grained events');
 await act(async()=>{tree.root.findAllByType('button').find(x=>x.children.includes(ui('取消处理'))).props.onClick();await wait(5);});assert.equal(panel()[0].props['aria-busy'],true);assert.ok(text().includes(ui('正在取消，等待当前步骤安全结束…')));
 await event({kind:'terminal',requestId:'old-operation',result:{status:'cancelled'}});assert.equal(panel()[0].props['aria-busy'],true);
 await event({kind:'event',requestId:id,frame:{kind:'progress',phase:'refine',message:'progressSteps.translate',percent:99}});assert.ok(text().includes(ui('正在取消，等待当前步骤安全结束…')),'Late progress must not overwrite cancellation waiting');
 await event({kind:'terminal',requestId:id,result:{status:'cancelled',sourceRetained:false}});assert.equal(panel()[0].props['aria-busy'],false);
 if(!isSe)await act(async()=>{tree.root.findAllByType('input').find(x=>x.props.type==='checkbox'&&x.props.checked===true&&x.parent.children.includes(ui('安全时自动送回'))).props.onChange({target:{checked:false}});});
 await act(async()=>{start().props.onClick();await wait(10);});assert.equal(sent.length,2);const next=sent[1].requestId;
 await event({kind:'terminal',requestId:id,result:{status:'failed',error:'stale'}});assert.equal(panel()[0].props['aria-busy'],true);
 const audio={sourcePath:media.filePath,sourceSha256:'b'.repeat(64),normalizedWavPath:'D:/component-normalized.wav',normalizedSha256:'a'.repeat(64),audioTrack:0,clipStartMs:0,clipEndMs:1000};
 await event({kind:'prepared',requestId:next,audio});assert.equal(panel()[0].props['aria-busy'],true);
 displayOffset+=24000;await act(async()=>{await wait(1050);});
 const elapsed=()=>{const value=panel()[0].findByProps({className:'elapsed'}).children.join('').match(/(\d+):(\d\d)$/);assert.ok(value);return Number(value[1])*60+Number(value[2]);};
 const row={start:0.1,end:0.4,text:'原文不可被界面翻译',words:[]},inputIdentity={normalizedWavPath:audio.normalizedWavPath,normalizedSha256:audio.normalizedSha256,sourceSessionId:'s',audioTrack:0,clipStartMs:0,clipEndMs:1000};
 await event({kind:'terminal',requestId:next,result:{status:'succeeded',transcript:{segments:[row],originalSegments:[row],speakers:[],language:'zh',timeBase:'normalized-input-relative',inputIdentity}}});assert.equal(panel()[0].props['aria-busy'],false);assert.equal(applyPending,false);const generationSeconds=elapsed();assert.ok(generationSeconds>=24);
 displayOffset+=30000;await act(async()=>{await wait(1050);});assert.equal(elapsed(),generationSeconds,'Human preview wait must stay paused');
 await act(async()=>{tree.root.findAllByType('button').find(x=>x.children.includes(ui('送回字幕'))).props.onClick();await wait(15);});assert.ok(applyPending);assert.equal(panel()[0].props['aria-busy'],true);assert.ok(elapsed()>=generationSeconds,'Apply cannot erase generation total');assert.ok(text().includes(ui('正在送回字幕，确认显示与保存…')));
 displayOffset+=2000;await act(async()=>{await wait(1050);});await act(async()=>{applyResolve();await wait(15);});assert.equal(panel()[0].props['aria-busy'],false);assert.ok(elapsed()>=generationSeconds+2);assert.ok(elapsed()<=generationSeconds+6,'Preview wait must not enter processing total');if(applyFailure){const actual=panel()[0].findByProps({className:'processing-stage'}).children.join('');assert.equal(actual,ui('结果已生成，送回状态需要核实。')+ui(' 原因：{0}').replace('{0}',nativeError));assert.ok(JSON.stringify(tree.toJSON()).includes(row.text),'Generated result must remain after failed apply');assert.ok(tree.root.findAllByType('button').some(b=>b.children.includes(ui('保存为新字幕文件'))&&!b.props.disabled),'Retained result remains saveable');}tree.unmount();global.performance=originalPerformance;
 console.log('PASS: actual React App event sequence retains visible localized progress from submit through all stages, cancel drain and manual preview/apply; 24s generation retained plus apply, 30s preview paused; stale events ignored. Native host/model runs=0; installed GUI acceptance unverified.');
}
main().catch(error=>{console.error(error);process.exit(1);});
