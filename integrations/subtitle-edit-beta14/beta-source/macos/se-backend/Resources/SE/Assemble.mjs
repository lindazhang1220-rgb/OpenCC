import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import {fileURLToPath} from 'node:url';
import {execFileSync} from 'node:child_process';
import targetStatusText from './target-status-text.json' with {type:'json'};
import {hash,fileHash,relativeFile,requireHash,inventory,managedBundle} from './BundleFiles.mjs';
const packageRoot=path.dirname(fileURLToPath(import.meta.url));
const [version,originalArgument,r86Argument,sharedManifestArgument,destinationArgument]=process.argv.slice(2);
if(process.platform!=='darwin'||![version,originalArgument,r86Argument,sharedManifestArgument,destinationArgument].every(Boolean))throw Error('Usage: node Assemble.mjs 5.1|5.2|5.3|5.4|5.5 <official.app> <R86.app> <shared-input.json> <fresh-output.app>');
const hosts=JSON.parse(fs.readFileSync(path.join(packageRoot,'HOSTS.json'))),expected=hosts.hosts[version];
if(hosts.schema!=='OpenCC.SE.MacInstallHosts/1'||!expected)throw Error('Unsupported SE version');
const original=fs.realpathSync(originalArgument),r86=fs.realpathSync(r86Argument),sharedManifest=fs.realpathSync(sharedManifestArgument),app=path.resolve(destinationArgument);
if(!app.endsWith('.app')||fs.existsSync(app)||!fs.existsSync(path.dirname(app)))throw Error('Output must be a fresh app inside an existing directory');
const shared=JSON.parse(fs.readFileSync(sharedManifest));
if(shared.schema!=='OpenCC.SE.MacSharedInput/1'||!path.isAbsolute(shared.root)||!Array.isArray(shared.files))throw Error('Invalid shared input manifest');
const run=(command,args)=>execFileSync(command,args,{encoding:'utf8',maxBuffer:1024*1024});
const info=path.join(original,'Contents/Info.plist');
const executable=run('/usr/libexec/PlistBuddy',['-c','Print :CFBundleExecutable',info]).trim();
if(executable!=='SubtitleEdit')throw Error('Unexpected native executable');
requireHash(path.join(original,'Contents/MacOS',executable),expected.officialHostSha256);
run('/usr/bin/codesign',['--verify','--deep','--strict',original]);
const engineManifest=JSON.parse(fs.readFileSync(path.join(packageRoot,'engine-input.json')));
const enginePaths=['Contents/MacOS/opencc-se-worker','Contents/Resources/OpenCC/resources.zip','Contents/Resources/OpenCC/resources-package.json'];
if(engineManifest.schema!=='OpenCC.SE.EngineAssets/1'||!Array.isArray(engineManifest.files)||engineManifest.files.length!==enginePaths.length)throw Error('Invalid engine assets manifest');
const r86Files=engineManifest.files;
for(let i=0;i<r86Files.length;i++){const file=r86Files[i];if(file.path!==enginePaths[i]||!Number.isSafeInteger(file.bytes)||file.bytes<=0||!/^[a-f0-9]{64}$/.test(file.sha256))throw Error('Invalid pinned engine asset identity');requireHash(relativeFile(r86,file.path),file.sha256,file.bytes);}
const names=new Set();
for(const file of shared.files){
 if(names.has(file.path)||!(file.path==='OpenCC'||file.path==='runtime-layout.json'||file.path.startsWith('TaskHost/')))throw Error('Unexpected shared payload file');names.add(file.path);
 requireHash(relativeFile(shared.root,file.path),file.sha256,file.bytes);
}
for(const name of ['OpenCC','runtime-layout.json','TaskHost/TaskHostRunner'])if(!names.has(name))throw Error('Incomplete shared payload: '+name);
const adapterPin=expected.adapter??hosts.adapter;
const adapter=relativeFile(packageRoot,adapterPin.file);requireHash(adapter,adapterPin.sha256);
const archive=relativeFile(packageRoot,expected.file);requireHash(archive,expected.archiveSha256);
const host=zlib.gunzipSync(fs.readFileSync(archive));if(hash(host)!==expected.sha256||host.length!==expected.bytes)throw Error('Host archive differs');
run('/usr/bin/ditto',[original,app]);
const contents=path.join(app,'Contents'),macos=path.join(contents,'MacOS'),product=path.join(contents,'Resources/OpenCC/Plugin');
fs.mkdirSync(product,{recursive:true});
fs.writeFileSync(path.join(macos,executable),host);fs.chmodSync(path.join(macos,executable),0o755);
for(const file of r86Files){const target=path.join(app,file.path);fs.mkdirSync(path.dirname(target),{recursive:true});fs.copyFileSync(relativeFile(r86,file.path),target,fs.constants.COPYFILE_EXCL);}
fs.chmodSync(path.join(macos,'opencc-se-worker'),0o755);
for(const file of shared.files){const target=path.join(product,file.path);fs.mkdirSync(path.dirname(target),{recursive:true});fs.copyFileSync(relativeFile(shared.root,file.path),target,fs.constants.COPYFILE_EXCL);}
for(const name of ['OpenCC','TaskHost/TaskHostRunner'])fs.chmodSync(path.join(product,name),0o755);
fs.copyFileSync(adapter,path.join(product,'OpenCC.SE.Adapter.dll'),fs.constants.COPYFILE_EXCL);
const layoutFile=path.join(product,'runtime-layout.json'),layout=JSON.parse(fs.readFileSync(layoutFile));
if(layout.schema!=='OpenCC.MacRuntimeLayout/1'||layout.anchor!=='bundle-contents'||!Array.isArray(layout.taskHostFiles))throw Error('Invalid shared runtime layout');
Object.assign(layout,{workerExecutable:'MacOS/opencc-se-worker',taskHostExecutable:'Resources/OpenCC/Plugin/TaskHost/TaskHostRunner',resourceBundleApplicationDirectory:'Resources'});
const taskFiles=shared.files.filter(f=>f.path.startsWith('TaskHost/')).map(f=>({name:f.path.slice('TaskHost/'.length),sha256:f.sha256}));
const normalized=list=>list.map(f=>({name:f.name,sha256:f.sha256})).sort((a,b)=>a.name.localeCompare(b.name));
if(taskFiles.some(f=>path.basename(f.name)!==f.name)||JSON.stringify(normalized(taskFiles))!==JSON.stringify(normalized(layout.taskHostFiles)))throw Error('TaskHost signed files differ from runtime layout');
fs.writeFileSync(layoutFile,JSON.stringify(layout,null,2)+'\n');
const uiHash=fileHash(path.join(product,'OpenCC'));
fs.writeFileSync(path.join(product,'OpenCC.SE.Adapter.json'),JSON.stringify({schema:'OpenCC.SE.BundleConfiguration/1',adapterPath:'OpenCC.SE.Adapter.dll',adapterSha256:adapterPin.sha256,uiPath:'OpenCC',uiSha256:uiHash,qaDiagnostics:false,targetStatusText},null,2)+'\n',{flag:'wx'});
fs.symlinkSync('../Resources/OpenCC/Plugin/OpenCC.SE.Adapter.json',path.join(macos,'OpenCC.SE.Adapter.json'));
for(const file of [path.join(product,'OpenCC'),path.join(product,'TaskHost/TaskHostRunner'),path.join(macos,'opencc-se-worker')])run('/usr/bin/codesign',['--verify','--strict',file]);
run('/usr/bin/codesign',['--force','--sign','-',app]);run('/usr/bin/codesign',['--verify','--deep','--strict',app]);
requireHash(path.join(product,'OpenCC'),uiHash);requireHash(path.join(product,'OpenCC.SE.Adapter.dll'),adapterPin.sha256);
for(const file of taskFiles)requireHash(path.join(product,'TaskHost',file.name),file.sha256);
for(const file of r86Files)requireHash(path.join(app,file.path),file.sha256,file.bytes);
const bundle=managedBundle(path.join(macos,executable),expected),files=inventory(app);
const result={schema:'OpenCC.SE.MacNormalBundle/1',version,files,hostSha256:fileHash(path.join(macos,executable)),adapterSha256:adapterPin.sha256,uiSha256:uiHash,workerSha256:r86Files[0].sha256,resourceZipSha256:r86Files[1].sha256,bootstrapSha256:expected.bootstrapSha256,...bundle,
 sharedManifestSha256:fileHash(sharedManifest),relativeConfiguration:true,externalUserState:'org.openstems.opencc',signing:'ad-hoc; not notarized',hostExecuted:false,installed:false,modelRuns:0};
const resultPath=app+'.PAYLOAD.json';fs.writeFileSync(resultPath,JSON.stringify(result,null,2)+'\n',{flag:'wx'});
console.log(JSON.stringify({app,manifest:resultPath,files:files.length,hostSha256:result.hostSha256,modelRuns:0,hostExecuted:false,installed:false}));
