const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),Module=require('node:module'),esbuild=require('esbuild');
const React=require('react'),Renderer=require('../../../candidate/vendor/react-test-renderer'),{act}=Renderer;
async function main(){
 const runtime=JSON.parse(fs.readFileSync(process.argv[2],'utf8'));
 const virtual={name:'fixture-event',setup(b){b.onResolve({filter:/^@tauri-apps\/api\/event$/},()=>({path:'event',namespace:'fixture'}));b.onLoad({filter:/.*/,namespace:'fixture'},()=>({contents:'export const listen=async(_,cb)=>{globalThis.__listener=cb;return ()=>{}};',loader:'js'}));}};
 const result=await esbuild.build({entryPoints:[path.join(__dirname,'src/main.jsx')],bundle:true,platform:'node',format:'cjs',write:false,external:['react','react-dom/client'],loader:{'.css':'empty'},plugins:[virtual]});
 const mod=new Module(path.join(__dirname,'fixture-bundle.cjs'),module);mod.filename=path.join(__dirname,'fixture-bundle.cjs');mod.paths=Module._nodeModulePaths(__dirname);mod._compile(result.outputFiles[0].text,mod.filename);
 global.crypto=require('node:crypto').webcrypto;global.localStorage={getItem:()=>null,setItem:()=>{}};
 const media={mode:'file',filePath:'D:/fixture.wav'},context={source:'AutoSubs',sessionId:'s',filename:null,subtitles:[],speakers:[],media};
 const before={documentId:'empty:s',documentRevision:'before',visible:{filename:null,subtitles:[],speakers:[],media},capabilities:{createNew:true,diarization:true}};
 const cues=Array.from({length:25},(_,i)=>({start:i,end:i+0.5,text:`字幕${i}`}));
 const after={documentId:'generated.json',documentRevision:'after',visible:{filename:'generated.json',subtitles:cues,speakers:[],media},capabilities:{translate:true,translationScopes:['all']}};
 let state=before,request,snapshotCalls=0;
 global.window={__TAURI_INTERNALS__:{invoke:async(cmd,args)=>{
  if(cmd==='get_source_context')return context;if(cmd==='get_runtime_status')return {status:runtime};
  if(cmd==='host_request'&&args.action==='snapshot'){snapshotCalls++;return {status:'ok',payload:snapshotCalls===1?{...before,capabilities:{createNew:true,diarization:false}}:state};}
  if(cmd==='start_generation'){request=args.requestId;return;}
  if(cmd==='host_request'&&args.action==='apply'){state=after;return {status:'ok',payload:{operationId:args.operationId,displayed:true,persisted:true,undoAvailable:true,afterRevision:'after',afterDocumentId:'generated.json'}};}
  if(cmd==='record_apply'||cmd==='record_state_probe')return;throw Error('unexpected '+cmd);
 }}};
 let tree;await act(async()=>{tree=Renderer.create(React.createElement(mod.exports.App));await new Promise(r=>setTimeout(r,15))});
 const diar=tree.root.findAllByType('label').find(x=>x.children.some(c=>typeof c==='string'&&c.startsWith('说话人分离'))).findByType('input');assert.equal(diar.props.disabled,false);
 const select=label=>tree.root.findAllByType('label').find(x=>x.children[0]===label).findByType('select');
 for(const [label,value] of [['设备','cpu'],['源语言','zh'],['识别模型','qwen17']])await act(async()=>{select(label).props.onChange({target:{value}});await Promise.resolve()});
 let button=tree.root.findAllByType('button').find(x=>x.children.includes('生成字幕'));await act(async()=>{button.props.onClick();await Promise.resolve()});
 await act(async()=>{global.__listener({payload:{kind:'terminal',requestId:request,result:{status:'succeeded',transcript:{segments:cues}}}});await new Promise(r=>setTimeout(r,20))});
 const rendered=JSON.stringify(tree.toJSON());assert(rendered.includes('generated.json'));assert(tree.root.findAllByType('p').some(p=>p.children.join('').includes('字幕 25 条')));assert(tree.root.findAllByType('button').some(x=>x.children.includes('撤销回填')));
 assert.equal(select('处理方式').findAllByType('option').find(x=>x.props.value==='existing').props.disabled,false);
 tree.unmount();console.log('Confirmed host snapshot refresh updates document, 25 cues, capability and preserves undo.');
}
main().catch(e=>{console.error(e);process.exitCode=1});
