const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),Module=require('node:module'),esbuild=require('esbuild');
const React=require('react'),Renderer=require('react-test-renderer'),{act}=Renderer;
async function main(){
  const runtime=JSON.parse(fs.readFileSync(process.argv[2],'utf8'));
  const virtual={name:'event-fixture',setup(b){b.onResolve({filter:/^@tauri-apps\/api\/event$/},()=>({path:'event',namespace:'fixture'}));b.onLoad({filter:/.*/,namespace:'fixture'},()=>({contents:'export const listen=async(topic,cb)=>{if(topic!=="opencc-worker")return ()=>{};globalThis.__mediaListener=cb;return ()=>{delete globalThis.__mediaListener;};}',loader:'js'}));}};
  const bundle=await esbuild.build({entryPoints:[path.join(__dirname,'src/main.jsx')],bundle:true,platform:'node',format:'cjs',write:false,external:['react','react-dom/client'],loader:{'.css':'empty'},plugins:[virtual]});
  const mod=new Module(path.join(__dirname,'fixture-bundle.cjs'),module);mod.filename=path.join(__dirname,'fixture-bundle.cjs');mod.paths=Module._nodeModulePaths(__dirname);mod._compile(bundle.outputFiles[0].text,mod.filename);
  global.crypto=require('node:crypto').webcrypto;global.localStorage={getItem:()=>null,setItem:()=>{}};
  const media={mode:'file',filePath:'D:/fixture.mkv'},ctx={source:'AutoSubs',sessionId:'s',filename:null,subtitles:[],speakers:[],media};let sent=null,applied=null,verified=0,exported=null,releases=0;
  global.window={__TAURI_INTERNALS__:{invoke:async(cmd,args)=>{
    if(cmd==='release_media'){releases++;return;} if(cmd==='get_runtime_status')return {status:runtime};if(cmd==='get_source_context')return ctx;
    if(cmd==='host_request'&&args.action==='snapshot')return {status:'ok',payload:{documentId:'doc',documentRevision:'r',visible:{filename:null,subtitles:[],media},capabilities:{createNew:true,safeAutoApply:true}}};
    if(cmd==='start_generation'){sent=args;return;}if(cmd==='verify_prepared'){verified++;return;}
    if(cmd==='save_result_srt'){exported=args.transcript;return {status:'saved',path:'D:/new.srt'};}
    if(cmd==='host_request'&&args.action==='apply'){applied=args.payload;return {status:'ok',payload:{operationId:args.operationId,displayed:true,persisted:true}};}
    if(cmd==='record_apply'||cmd==='record_state_probe')return;throw Error('unexpected '+cmd);
  }}};
  let tree;await act(async()=>{tree=Renderer.create(React.createElement(mod.exports.App));await new Promise(r=>setTimeout(r,30))});
  const field=(label,type)=>tree.root.findAllByType('label').find(x=>x.children[0]===label).findByType(type);
  async function change(label,type,value){await act(async()=>{field(label,type).props.onChange({target:{value}});await Promise.resolve()});}
  await change('设备','select','cpu');await change('源语言','select','zh');await change('识别模型','select','qwen17');
  await change('音轨（混合声道）','input','2');await change('开始时间（秒）','input','0.250');await change('结束时间（秒，可留空）','input','0.750');
  const button=tree.root.findAllByType('button').find(x=>x.children.includes('生成字幕'));assert(button&&!button.props.disabled);
  await act(async()=>{button.props.onClick();await new Promise(r=>setTimeout(r,10))});assert(sent);
  const audio={sourcePath:media.filePath,sourceSha256:'b'.repeat(64),normalizedWavPath:'D:/work/normalized.wav',normalizedSha256:'a'.repeat(64),audioTrack:1,clipStartMs:250,clipEndMs:750};
  const inputIdentity={normalizedWavPath:audio.normalizedWavPath,normalizedSha256:audio.normalizedSha256,sourceSessionId:'s',audioTrack:1,clipStartMs:250,clipEndMs:750};
  const row={start:0.1,end:0.4,text:'hello',words:[{word:'hello',start:0.1,end:0.3}]};
  await act(async()=>{global.__mediaListener({payload:{kind:'prepared',requestId:sent.requestId,audio}});global.__mediaListener({payload:{kind:'terminal',requestId:sent.requestId,result:{status:'succeeded',transcript:{segments:[row],originalSegments:[row],speakers:[],language:'en',timeBase:'normalized-input-relative',inputIdentity}}}});await new Promise(r=>setTimeout(r,20))});
  assert.equal(verified,1);assert(applied);assert.equal(applied.preparedAudio.audioTrack,1);assert.equal(applied.transcript.segments[0].start,0.35);assert.equal(releases,2);
  const save=tree.root.findAllByType('button').find(x=>x.children.includes('保存为新字幕文件'));assert(save);
  await act(async()=>{save.props.onClick();await new Promise(r=>setTimeout(r,10))});
  assert.equal(exported.timeBase,'source-media-absolute');assert.equal(exported.segments[0].start,0.35);assert.equal(exported.segments[0].words[0].end,0.55);
  tree.unmount();console.log('PASS: AutoSubs guarded prepared input reaches safe host apply and one-offset export; mocked host, no model.');
}
main().catch(error=>{console.error(error);process.exitCode=1});
