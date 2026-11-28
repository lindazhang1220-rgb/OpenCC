import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import os from 'node:os';
import {execFileSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
import {fileHash,requireHash,relativeFile,inventory,verifyInventory} from './BundleFiles.mjs';
import {verifiedPatchTools} from './PatchInstalledHost.mjs';
import {preserveModelCache} from './UserSettings.mjs';
const packageRoot=path.dirname(fileURLToPath(import.meta.url));
const hosts=JSON.parse(fs.readFileSync(path.join(packageRoot,'HOSTS.json')));
const run=(exe,args)=>execFileSync(exe,args,{encoding:'utf8',maxBuffer:4*1024*1024,timeout:120000});
const same=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
function stopped(){
 const active=run('/bin/ps',['-axo','pid=,comm=']).split('\n').filter(line=>/\/SubtitleEdit$/.test(line.trim()));
 if(active.length)throw Error('Close Subtitle Edit before changing its plugin');
}
function signature(app){run('/usr/bin/codesign',['--verify','--deep','--strict',app]);}
function writeJournal(file,state){
 const temporary=file+'.writing-'+crypto.randomUUID();fs.writeFileSync(temporary,JSON.stringify(state,null,2)+'\n',{flag:'wx',mode:0o600});fs.renameSync(temporary,file);
}
function siblingPaths(selected,token){
 const parent=path.dirname(selected);
 return {backup:selected.slice(0,-4)+'.opencc-backup-'+token+'.app',stage:path.join(parent,'.opencc-stage-'+token+'.app'),retained:path.join(parent,'.opencc-retained-'+token+'.app'),restore:path.join(parent,'.opencc-restore-'+token+'.app')};
}
export function identify(selectedArgument){
 const selected=fs.realpathSync(selectedArgument);
 if(!selected.endsWith('.app')||!fs.statSync(selected).isDirectory())throw Error('Select an existing Subtitle Edit app bundle');
 const originalHostSha256=fileHash(relativeFile(selected,'Contents/MacOS/SubtitleEdit'));
 const match=Object.entries(hosts.hosts).find(([,value])=>value.officialHostSha256===originalHostSha256);
 if(!match)throw Error('Unsupported host identity; the selected application has not been changed');
 return {selected,version:match[0],originalHostSha256};
}
export function assertMinimalDelta(before,after){
 const original=new Map(before.map(file=>[file.path,file])),updated=new Map(after.map(file=>[file.path,file]));
 const mutations=new Set(['Contents/MacOS/SubtitleEdit','Contents/_CodeSignature/CodeResources']);
 for(const [name,file] of original)if(!updated.has(name)||(!mutations.has(name)&&!same(updated.get(name),file)))throw Error('Unrelated host content changed: '+name);
 const additions=new Set(['Contents/MacOS/opencc-se-worker','Contents/MacOS/OpenCC.SE.Adapter.json','Contents/Resources/OpenCC/resources.zip','Contents/Resources/OpenCC/resources-package.json']);
 for(const name of updated.keys())if(!original.has(name)&&!additions.has(name)&&!name.startsWith('Contents/Resources/OpenCC/Plugin/'))throw Error('Unexpected plugin change: '+name);
}
export function installPlugin(selectedArgument,sharedManifestArgument,engineAssetsArgument,recordsArgument,planOnly=false){
 // Refuse unknown installations before creating directories or journals.
 const host=identify(selectedArgument),sharedManifest=fs.realpathSync(sharedManifestArgument),engineAssets=fs.realpathSync(engineAssetsArgument),records=path.resolve(recordsArgument);
 if(records===host.selected||records.startsWith(host.selected+'/')||records.split(path.sep).some(part=>part.endsWith('.app')))throw Error('Installation records must be outside app bundles');
 const shared=JSON.parse(fs.readFileSync(sharedManifest));
 if(shared.schema!=='OpenCC.SE.MacSharedInput/1'||!path.isAbsolute(shared.root)||!Array.isArray(shared.files))throw Error('Invalid shared payload manifest');
 const expected=hosts.hosts[host.version];
 const adapter=expected.adapter??hosts.adapter;
 requireHash(relativeFile(packageRoot,adapter.file),adapter.sha256);
 verifiedPatchTools(packageRoot,expected);
 signature(host.selected);stopped();const originalFiles=inventory(host.selected);
 if(planOnly){
  for(const file of shared.files)requireHash(relativeFile(shared.root,file.path),file.sha256,file.bytes);
  return {schema:'OpenCC.SE.MacPluginPlan/1',...host,originalFiles:originalFiles.length,sharedFiles:shared.files.length,hostChanged:false};
 }
 const token=crypto.randomUUID(),paths=siblingPaths(host.selected,token),recordDirectory=path.join(records,token);
 for(const file of Object.values(paths))if(fs.existsSync(file))throw Error('Preserve existing installation transaction paths');
 fs.mkdirSync(recordDirectory,{recursive:true,mode:0o700});const journal=path.join(recordDirectory,'transaction.json');
 const state={schema:'OpenCC.SE.MacPluginTransaction/1',token,started:new Date().toISOString(),status:'assembling',...host,...paths,originalFiles,sharedManifestSha256:fileHash(sharedManifest),installedFiles:null,hostAppRuns:0,modelRuns:0};
 writeJournal(journal,state);let moved=false,installed=false;
 try{
  const result=JSON.parse(run(process.execPath,[path.join(packageRoot,'Assemble.mjs'),host.version,host.selected,engineAssets,sharedManifest,paths.stage]).trim().split('\n').at(-1));
  const manifest=JSON.parse(fs.readFileSync(result.manifest));assertMinimalDelta(originalFiles,manifest.files);verifyInventory(paths.stage,manifest.files);signature(paths.stage);
  state.installedFiles=manifest.files;state.installedHostSha256=result.hostSha256;state.stagingManifest=result.manifest;state.stagingManifestSha256=fileHash(result.manifest);state.status='prepared';writeJournal(journal,state);
  stopped();verifyInventory(host.selected,originalFiles);
  fs.renameSync(host.selected,paths.backup);moved=true;state.status='backed-up';writeJournal(journal,state);
  // Recheck the actual renamed source to catch an edit at the commit boundary.
  verifyInventory(paths.backup,originalFiles);
  fs.renameSync(paths.stage,host.selected);installed=true;state.status='installed-verifying';writeJournal(journal,state);
  verifyInventory(host.selected,manifest.files);signature(host.selected);
  state.userSettings=preserveModelCache(os.homedir());state.status='installed';state.finished=new Date().toISOString();writeJournal(journal,state);
  return {schema:state.schema,journal,status:state.status,selected:host.selected,version:host.version,originalHostSha256:host.originalHostSha256,installedHostSha256:state.installedHostSha256,backup:paths.backup,originalFiles:originalFiles.length,installedFiles:manifest.files.length,unrelatedHostFilesPreserved:true,userSettings:state.userSettings,hostAppRuns:0,modelRuns:0};
 }catch(error){
  if(installed)fs.renameSync(host.selected,paths.retained);
  if(moved)fs.renameSync(paths.backup,host.selected);
  state.status='rolled-back';state.error=error.stack;state.finished=new Date().toISOString();writeJournal(journal,state);throw error;
 }
}
export function restorePlugin(journalArgument){
 const journal=fs.realpathSync(journalArgument),state=JSON.parse(fs.readFileSync(journal));
 if(state.schema!=='OpenCC.SE.MacPluginTransaction/1'||!/^[a-f0-9-]{36}$/.test(state.token)||path.basename(path.dirname(journal))!==state.token||!path.isAbsolute(state.selected)||!state.selected.endsWith('.app'))throw Error('Invalid plugin transaction identity');
 for(const [key,value] of Object.entries(siblingPaths(state.selected,state.token)))if(state[key]!==value)throw Error('Transaction path differs from the selected host');
 if(!Object.values(hosts.hosts).some(host=>host.officialHostSha256===state.originalHostSha256)||!Array.isArray(state.originalFiles))throw Error('Unknown original host identity');
 stopped();
 if(['restored','rolled-back','assembling','prepared'].includes(state.status)){
  if(fs.existsSync(state.selected)&&same(inventory(state.selected),state.originalFiles)){
   if(state.status!=='restored'){
    state.status='restored';state.restoreMode='original-already-present';state.restoredAt=new Date().toISOString();writeJournal(journal,state);
   }
   return {journal,status:state.status,selected:state.selected,originalHostSha256:state.originalHostSha256,hostChanged:false,hostAppRuns:0,modelRuns:0};
  }
  // A process can stop after the directory rename and before its next journal
  // write. Verify actual directories against the recorded identities below.
  if(!fs.existsSync(state.backup))throw Error('Original host changed; recovery has not modified it');
 }
 if(!['installed','installed-verifying','backed-up','prepared','assembling','restored','rolled-back'].includes(state.status))throw Error('Unsupported transaction state; preserve the journal');
 const backup=fs.lstatSync(state.backup,{throwIfNoEntry:false});
 if(!backup?.isDirectory()||fs.realpathSync(state.backup)!==state.backup)throw Error('Preserve existing recovery paths: the original backup is not an owned directory');
 verifyInventory(state.backup,state.originalFiles);signature(state.backup);
 if(fs.existsSync(state.selected)){
  if(!Array.isArray(state.installedFiles))throw Error('Installed file identity is unavailable');
  verifyInventory(state.selected,state.installedFiles);signature(state.selected);
 }
 if(fs.lstatSync(state.restore,{throwIfNoEntry:false})||fs.lstatSync(state.retained,{throwIfNoEntry:false}))throw Error('Preserve existing recovery paths');
 run('/usr/bin/ditto',[state.backup,state.restore]);verifyInventory(state.restore,state.originalFiles);signature(state.restore);
 let moved=false,replaced=false;
 try{
  stopped();if(fs.existsSync(state.selected)){verifyInventory(state.selected,state.installedFiles);fs.renameSync(state.selected,state.retained);moved=true;}
  fs.renameSync(state.restore,state.selected);replaced=true;verifyInventory(state.selected,state.originalFiles);signature(state.selected);
 }catch(error){if(replaced)fs.renameSync(state.selected,state.restore);if(moved)fs.renameSync(state.retained,state.selected);throw error;}
 state.status='restored';state.restoreMode='exact-original-bundle';state.restoredAt=new Date().toISOString();state.backupRetained=true;writeJournal(journal,state);
 return {journal,status:state.status,selected:state.selected,originalHostSha256:state.originalHostSha256,originalFiles:state.originalFiles.length,backupRetained:true,unrelatedHostFilesPreserved:true,userSettingsPreserved:true,hostAppRuns:0,modelRuns:0};
}
