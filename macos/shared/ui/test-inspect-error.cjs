const assert=require('node:assert/strict'),path=require('node:path'),Module=require('node:module'),esbuild=require('esbuild');
const React=require('react'),Renderer=require('../../vendor/react-test-renderer'),{act}=Renderer;
async function main(){
  const virtual={name:'fixture-event',setup(b){b.onResolve({filter:/^@tauri-apps\/api\/event$/},()=>({path:'event',namespace:'fixture'}));b.onLoad({filter:/.*/,namespace:'fixture'},()=>({contents:'export const listen=async()=>()=>{};',loader:'js'}));}};
  const out=await esbuild.build({entryPoints:[path.join(__dirname,'src/main.jsx')],bundle:true,platform:'node',format:'cjs',write:false,external:['react','react-dom/client'],loader:{'.css':'empty'},plugins:[virtual]});
  const mod=new Module(path.join(__dirname,'fixture-bundle.cjs'),module);mod.filename=path.join(__dirname,'fixture-bundle.cjs');mod.paths=Module._nodeModulePaths(__dirname);mod._compile(out.outputFiles[0].text,mod.filename);
  global.localStorage={getItem:()=>null,setItem:()=>{}};global.window={__TAURI_INTERNALS__:{invoke:async(cmd)=>{if(cmd==='get_runtime_status')throw Error('captured failure');if(cmd==='get_source_context')return null;throw Error('unavailable');}}};
  let tree;await act(async()=>{tree=Renderer.create(React.createElement(mod.exports.App));await new Promise(r=>setTimeout(r,15));});
  const text=JSON.stringify(tree.toJSON());assert(text.includes('模型目录读取失败'));assert(!text.includes('正在读取模型目录'));assert(text.includes('captured failure'));
  tree.unmount();console.log('Inspection failure stops loading and shows its error.');
}
main().catch(e=>{console.error(e);process.exitCode=1});
