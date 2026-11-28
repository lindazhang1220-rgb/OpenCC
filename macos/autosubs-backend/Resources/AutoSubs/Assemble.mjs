import fs from 'node:fs';
import path from 'node:path';
import {execFileSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
import {fileHash,relativeFile,requireHash,inventory} from './BundleFiles.mjs';
import {targetPayload} from './Payload.mjs';
const root=path.dirname(fileURLToPath(import.meta.url));
const [version,originalArgument,engineArgument,sharedArgument,outputArgument]=process.argv.slice(2);
if(process.platform!=='darwin'||![version,originalArgument,engineArgument,sharedArgument,outputArgument].every(Boolean))throw Error('AutoSubs assembly requires a selected supported host and verified package inputs');
const original=fs.realpathSync(originalArgument),engine=fs.realpathSync(engineArgument),app=path.resolve(outputArgument),sharedManifest=fs.realpathSync(sharedArgument);
if(!app.endsWith('.app')||fs.existsSync(app)||!fs.existsSync(path.dirname(app)))throw Error('Fresh AutoSubs assembly path required');
const hosts=JSON.parse(fs.readFileSync(path.join(root,'HOSTS.json'))),host=hosts.hosts[version];if(!host)throw Error('Unsupported AutoSubs release');
requireHash(relativeFile(original,'Contents/MacOS/autosubs'),host.officialHostSha256);
const payload=targetPayload(version),shared=JSON.parse(fs.readFileSync(sharedManifest));
if(shared.schema!=='OpenCC.SE.MacSharedInput/1'||!path.isAbsolute(shared.root)||!Array.isArray(shared.files))throw Error('Invalid common shared payload');
const names=new Set();
for(const file of shared.files){if(names.has(file.path)||!(file.path==='OpenCC'||file.path==='runtime-layout.json'||file.path.startsWith('TaskHost/')))throw Error('Invalid shared payload member');names.add(file.path);requireHash(relativeFile(shared.root,file.path),file.sha256,file.bytes);}
for(const required of ['OpenCC','runtime-layout.json','TaskHost/TaskHostRunner'])if(!names.has(required))throw Error('Incomplete common shared payload');
const engineManifest=JSON.parse(fs.readFileSync(path.join(root,'engine-input.json')));if(engineManifest.schema!=='OpenCC.SE.EngineAssets/1')throw Error('Invalid engine manifest');
for(const file of engineManifest.files)requireHash(relativeFile(engine,file.path),file.sha256,file.bytes);
const run=(command,args)=>execFileSync(command,args,{encoding:'utf8',maxBuffer:1024*1024,timeout:120000});
run('/usr/bin/codesign',['--verify','--deep','--strict',original]);
if(fs.existsSync(path.join(original,'Contents/Resources/OpenCC'))||fs.existsSync(path.join(original,'Contents/Frameworks/libOpenCCLoader.dylib')))throw Error('Unrecorded OpenCC files already exist in this host');
run('/usr/bin/ditto',[original,app]);
const contents=path.join(app,'Contents'),plugin=path.join(contents,'Resources/OpenCC'),native=path.join(contents,'MacOS/autosubs');
fs.mkdirSync(plugin,{recursive:true});fs.mkdirSync(path.join(contents,'Frameworks'),{recursive:true});
const patched=native+'.opencc-staged';
run(process.execPath,[path.join(root,'patch-macho.mjs'),native,patched,host.officialHostSha256,'@executable_path/../Frameworks/libOpenCCLoader.dylib']);fs.renameSync(patched,native);
fs.copyFileSync(payload.library,path.join(contents,'Frameworks/libOpenCCLoader.dylib'),fs.constants.COPYFILE_EXCL);
fs.copyFileSync(payload.bootstrap,path.join(plugin,'bootstrap.macos.js'),fs.constants.COPYFILE_EXCL);
for(const file of shared.files){const target=path.join(plugin,file.path);fs.mkdirSync(path.dirname(target),{recursive:true});fs.copyFileSync(relativeFile(shared.root,file.path),target,fs.constants.COPYFILE_EXCL);}
const destinations={
 'Contents/MacOS/opencc-se-worker':'Engine/opencc-se-worker',
 'Contents/Resources/OpenCC/resources.zip':'ResourceBundle/OpenCC/resources.zip',
 'Contents/Resources/OpenCC/resources-package.json':'ResourceBundle/OpenCC/resources-package.json'
};
for(const file of engineManifest.files){const relative=destinations[file.path];if(!relative)throw Error('Unknown common engine asset');const target=path.join(plugin,relative);fs.mkdirSync(path.dirname(target),{recursive:true});fs.copyFileSync(relativeFile(engine,file.path),target,fs.constants.COPYFILE_EXCL);}
for(const file of [native,path.join(plugin,'OpenCC'),path.join(plugin,'TaskHost/TaskHostRunner'),path.join(plugin,'Engine/opencc-se-worker')])fs.chmodSync(file,0o755);
const layoutFile=path.join(plugin,'runtime-layout.json'),layout=JSON.parse(fs.readFileSync(layoutFile));
if(layout.schema!=='OpenCC.MacRuntimeLayout/1'||layout.anchor!=='bundle-contents'||!Array.isArray(layout.taskHostFiles))throw Error('Invalid common runtime layout');
const taskFiles=shared.files.filter(file=>file.path.startsWith('TaskHost/')).map(file=>({name:file.path.slice(9),sha256:file.sha256}));
const normalized=list=>list.map(file=>({name:file.name,sha256:file.sha256})).sort((a,b)=>a.name.localeCompare(b.name));
if(taskFiles.some(file=>path.basename(file.name)!==file.name)||JSON.stringify(normalized(taskFiles))!==JSON.stringify(normalized(layout.taskHostFiles)))throw Error('TaskHost signed identities differ');
Object.assign(layout,{workerExecutable:'Resources/OpenCC/Engine/opencc-se-worker',taskHostExecutable:'Resources/OpenCC/TaskHost/TaskHostRunner',resourceBundleApplicationDirectory:'Resources/OpenCC/ResourceBundle'});
fs.writeFileSync(layoutFile,JSON.stringify(layout,null,2)+'\n');
for(const file of [path.join(contents,'Frameworks/libOpenCCLoader.dylib'),path.join(plugin,'OpenCC'),path.join(plugin,'TaskHost/TaskHostRunner'),path.join(plugin,'Engine/opencc-se-worker')])run('/usr/bin/codesign',['--verify','--strict',file]);
run('/usr/bin/codesign',['--force','--sign','-',app]);run('/usr/bin/codesign',['--verify','--deep','--strict',app]);
const image=fs.readFileSync(native);if(image.readUInt32LE(0)!==0xfeedfacf||image.readUInt32LE(4)!==0x0100000c)throw Error('Assembled AutoSubs host is not arm64 Mach-O');
let cursor=32,injected=0;for(let i=0;i<image.readUInt32LE(16);i++){const command=image.readUInt32LE(cursor),size=image.readUInt32LE(cursor+4);if(size<8||cursor+size>32+image.readUInt32LE(20))throw Error('Invalid assembled load command');if(command===0xc){const nameOffset=image.readUInt32LE(cursor+8),end=image.indexOf(0,cursor+nameOffset);if(nameOffset>=size||end<0||end>=cursor+size)throw Error('Invalid load library name');if(image.toString('utf8',cursor+nameOffset,end)==='@executable_path/../Frameworks/libOpenCCLoader.dylib')injected++;}cursor+=size;}
if(injected!==1)throw Error('Expected exactly one owned loader command');
for(const file of shared.files.filter(file=>file.path!=='runtime-layout.json'))requireHash(path.join(plugin,file.path),file.sha256,file.bytes);
requireHash(path.join(contents,'Frameworks/libOpenCCLoader.dylib'),payload.loaderIdentity.sha256,payload.loaderIdentity.bytes);
const manifest={schema:'OpenCC.AutoSubs.MacAssembledBundle/1',version,files:inventory(app),originalHostSha256:host.officialHostSha256,hostSha256:fileHash(native),loaderSha256:payload.loaderIdentity.sha256,bootstrapSha256:payload.bootstrapIdentity.sha256,sharedManifestSha256:fileHash(sharedManifest),hostExecuted:false,modelRuns:0,installed:false};
const manifestPath=app+'.PAYLOAD.json';fs.writeFileSync(manifestPath,JSON.stringify(manifest,null,2)+'\n',{flag:'wx'});
console.log(JSON.stringify({app,manifest:manifestPath,hostSha256:manifest.hostSha256,files:manifest.files.length,hostAppRuns:0,modelRuns:0}));
