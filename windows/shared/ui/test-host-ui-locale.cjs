const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),Module=require('node:module'),esbuild=require('esbuild');
const React=require('react'),Renderer=require('react-test-renderer');
async function main(){
 const fixturePlugin={name:'fixture-event',setup(b){b.onResolve({filter:/^@tauri-apps\/api\/event$/},()=>({path:'event',namespace:'fixture'}));b.onLoad({filter:/.*/,namespace:'fixture'},()=>({contents:'export const listen=async()=>()=>{};',loader:'js'}));}};
 const result=await esbuild.build({entryPoints:[path.join(__dirname,'src/main.jsx')],bundle:true,platform:'node',format:'cjs',write:false,external:['react','react-dom/client'],loader:{'.css':'empty'},plugins:[fixturePlugin]});
 const mod=new Module(path.join(__dirname,'locale-fixture.cjs'),module);mod.filename=path.join(__dirname,'locale-fixture.cjs');mod.paths=Module._nodeModulePaths(__dirname);mod._compile(result.outputFiles[0].text,mod.filename);
 const presentation={uiLocale:'de-DE',configuredLanguage:'German',source:'subtitle-edit',resolution:'native-culture'};
 const userText='取消处理 — do not translate user subtitles',media={mode:'file',filePath:'D:/取消处理.wav'},subtitles=[{start:0,end:1,text:userText}];
 const context={source:'Subtitle Edit',sessionId:'s',filename:'取消处理.srt',subtitles,speakers:[],media,presentation};
 const snap={documentId:'doc',documentRevision:'kept',presentation,visible:{filename:context.filename,subtitles,media},capabilities:{createNew:true}};
 const writes=[],calls=[];global.localStorage={getItem:()=>null,setItem:(...args)=>writes.push(args)};global.document={documentElement:{},getElementById:()=>null};
 global.window={__TAURI_INTERNALS__:{invoke:async(cmd,args)=>{calls.push({cmd,args});if(cmd==='get_runtime_status')return {status:JSON.parse(fs.readFileSync(path.join(__dirname,'test-runtime-status.fixture.json'),'utf8'))};if(cmd==='get_source_context')return context;if(cmd==='host_request')return {status:'ok',payload:snap};if(cmd==='record_start'||cmd==='release_media')return;throw Error('Unexpected '+cmd);}}};
 let tree;await Renderer.act(async()=>{tree=Renderer.create(React.createElement(mod.exports.App));await new Promise(r=>setTimeout(r,25));});
 assert.equal(tree.root.findByType('main').props.lang,'de-DE');
 assert.equal(global.document.documentElement.lang,'de-DE');
 const text=JSON.stringify(tree.toJSON());assert.ok(/Quelle|Quellsprache|Ausgangssprache/.test(text));assert.ok(text.includes(userText));assert.ok(text.includes('D:/取消处理.wav'));assert.ok(text.includes('取消处理.srt'));
 const scorePattern=/\b(?:[0-4]\.\d{2}|5\.00)\b(?!\/5)/g;
 for(const option of tree.root.findAllByType('option').filter(option=>option.props.title)){
   const visible=option.children.join('').match(scorePattern)??[];
   assert.deepEqual(option.props.title.match(scorePattern)??[],visible);
   assert.deepEqual(option.props['aria-label'].match(scorePattern)??[],visible);
 }
 assert.doesNotMatch(text,/[★☆]|\b[0-5]\.\d{2}\/5\b/u);
 assert.equal(calls.filter(x=>/generation|translate|media_prepare/.test(x.cmd)).length,0);
 const {createUiTranslator,resolveUiLocale}=await import('./src/ui-locale.mjs');
 for(const locale of ['en-US','zh-Hans','zh-Hant','pt-BR','pt-PT','ja-JP','ar','ckb-IQ'])assert.equal(resolveUiLocale({...presentation,uiLocale:locale}),locale);
 assert.equal(resolveUiLocale({...presentation,uiLocale:'de-DE',resolution:'unresolved'}),null);
 const ar=createUiTranslator({...presentation,uiLocale:'ar'});assert.equal(ar.dir,'rtl');assert.equal(ar.complete,true);assert.equal(ar.t(userText),userText);
 const en=createUiTranslator({...presentation,uiLocale:'en-US'});assert.equal(en.complete,true);assert.equal(en.t('已翻译 12/20 条字幕'),'Translated 12/20 subtitles');
 const {storageFullUiMessage,translateUiMessage}=await import('./src/ui-message.mjs');
 const localeResources=JSON.parse(fs.readFileSync(path.join(__dirname,'src/ui-resources.json'),'utf8'));
 const diskKey='目标路径 {0} 所在卷空间不足。请释放该卷空间后重试。';
 const diagnostic='Insufficient disk space on the volume containing D:\\Storage\\{0}. Free space on that volume, then retry.: 磁盘空间不足 (os error 112)';
 const disk=storageFullUiMessage(diagnostic,'原文已保留，翻译或处理未完成。');
 assert.equal(disk.diagnostic,diagnostic);
 assert.equal(storageFullUiMessage('磁盘空间不足 (os error 112)'),null);
 for(const [language,dictionary] of Object.entries(localeResources)) {
   const locale=createUiTranslator({...presentation,uiLocale:language});
   assert.equal(locale.complete,true,language);
   assert.equal(locale.t('错误详情'),dictionary['错误详情'],language);
   assert.equal(translateUiMessage(disk,locale.t),locale.t('原文已保留，翻译或处理未完成。')+' '+dictionary[diskKey].replace('{0}','D:\\Storage\\{0}'),language);
 }
 const before=JSON.stringify(context);for(const locale of ['de-DE','ja-JP','zh-Hans','pt-BR'])createUiTranslator({...presentation,uiLocale:locale}).t('识别模型');assert.equal(JSON.stringify(context),before);
 tree.unmount();console.log('Real React shared UI: host locale, original user text/path preservation, regional/script locales and explicit fallback coverage passed; App/model runs=0.');
}
main().catch(error=>{console.error(error);process.exitCode=1});

