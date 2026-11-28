import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import {execFileSync} from 'node:child_process';
import {installPlugin,restorePlugin} from './PluginTransaction.mjs';
import {fileHash,inventory,verifyInventory} from './BundleFiles.mjs';
import {packageError,within} from './PackagePaths.mjs';

const uuid=/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;
const hosts=JSON.parse(fs.readFileSync(new URL('./HOSTS.json',import.meta.url)));
const equal=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
export function canonicalTarget(value){
 if(typeof value!=='string'||!path.isAbsolute(value)||!value.endsWith('.app'))throw packageError('INVALID_REQUEST','Select an absolute application bundle path');
 return fs.existsSync(value)?fs.realpathSync(value):path.join(fs.realpathSync(path.dirname(value)),path.basename(value));
}
function readJson(file){if(!fs.lstatSync(file).isFile()||fs.statSync(file).size>2*1024*1024)throw packageError('JOURNAL_INVALID','Invalid installation record');return JSON.parse(fs.readFileSync(file));}
export function writeRecord(file,state){const temporary=file+'.writing-'+crypto.randomUUID();fs.writeFileSync(temporary,JSON.stringify(state,null,2)+'\n',{flag:'wx',mode:0o600});fs.renameSync(temporary,file);}
function ownedPath(file,recordRoot){
 if(!path.isAbsolute(file)||!fs.existsSync(recordRoot))throw packageError('JOURNAL_INVALID','Installation record is unavailable');
 const actual=fs.realpathSync(file),root=fs.realpathSync(recordRoot);if(!within(root,actual))throw packageError('JOURNAL_INVALID','Installation record is outside its private directory');return actual;
}
export function coreRecord(file,selectedApp,recordRoot){
 const actual=ownedPath(file,recordRoot),state=readJson(actual);
 if(state.schema!=='OpenCC.AutoSubs.MacPluginTransaction/1'||!uuid.test(state.token)||actual!==path.join(fs.realpathSync(recordRoot),state.token,'transaction.json')||state.selected!==selectedApp||!Array.isArray(state.originalFiles)||!Object.values(hosts.hosts).some(host=>host.officialHostSha256===state.originalHostSha256))throw packageError('JOURNAL_INVALID','Installation record does not own the selected host');
 const parent=path.dirname(selectedApp),expected={backup:selectedApp.slice(0,-4)+'.opencc-autosubs-backup-'+state.token+'.app',stage:path.join(parent,'.opencc-autosubs-stage-'+state.token+'.app'),retained:path.join(parent,'.opencc-autosubs-retained-'+state.token+'.app'),restore:path.join(parent,'.opencc-autosubs-restore-'+state.token+'.app')};
 for(const [key,value] of Object.entries(expected))if(state[key]!==value)throw packageError('JOURNAL_INVALID','Installation record paths differ');
 return {file:actual,state};
}
function listRecords(selectedApp,recordRoot){
 if(!fs.existsSync(recordRoot))return [];
 const result=[];
 for(const name of fs.readdirSync(recordRoot))if(uuid.test(name)){
  const file=path.join(recordRoot,name,'transaction.json');if(!fs.existsSync(file))continue;
  const state=readJson(file);if(state.selected!==selectedApp)continue;result.push(coreRecord(file,selectedApp,recordRoot));
 }
 return result;
}
export function findRecord(selectedApp,recordRoot,journal){
 if(journal)return coreRecord(journal,selectedApp,recordRoot);
 const records=listRecords(selectedApp,recordRoot),active=records.filter(record=>!['restored','rolled-back'].includes(record.state.status));
 if(active.length>1)throw packageError('AMBIGUOUS_RECORD','More than one active installation record exists');
 if(active.length===1)return active[0];
 return records.sort((a,b)=>Date.parse(b.state.started)-Date.parse(a.state.started))[0]??null;
}
function stopped(){
 const processes=execFileSync('/bin/ps',['-axo','pid=,comm='],{encoding:'utf8'}).split('\n');
 if(processes.some(line=>/\/autosubs$/.test(line.trim())))throw packageError('HOST_RUNNING','Close AutoSubs before changing its plugin');
}
function signature(app){execFileSync('/usr/bin/codesign',['--verify','--deep','--strict',app],{encoding:'utf8'});}
function retirementPaths(state){
 return [state.retained,state.stage,state.restore,state.stage+'.PAYLOAD.json',state.backup];
}
function present(file){return fs.lstatSync(file,{throwIfNoEntry:false,bigint:true});}
export function findRestoredCopies(selectedApp,recordRoot){
 return listRecords(selectedApp,recordRoot).find(({state})=>state.status==='restored'&&retirementPaths(state).some(present))??null;
}
export function pendingMaintenance(selectedApp,recordRoot){
 const root=path.join(recordRoot,'.maintenance');
 if(!fs.existsSync(root))return null;
 const pending=[];
 for(const token of fs.readdirSync(root).filter(name=>uuid.test(name))){
  const file=path.join(root,token,'transaction.json');
  if(!fs.existsSync(file))continue;
  const actual=ownedPath(file,recordRoot),operation=readJson(actual);
  if(operation.selectedApp!==selectedApp||['complete','previous-restored'].includes(operation.phase))continue;
  const expected=path.join(fs.realpathSync(recordRoot),'.maintenance',token,'transaction.json');
  if(operation.schema!=='OpenCC.AutoSubs.MacMaintenanceTransaction/1'||operation.token!==token||operation.recordRoot!==recordRoot||actual!==expected)throw packageError('JOURNAL_INVALID','Invalid maintenance record for the selected AutoSubs');
  pending.push(actual);
 }
 if(pending.length>1)throw packageError('AMBIGUOUS_RECORD','More than one incomplete AutoSubs maintenance operation exists');
 return pending[0]??null;
}
function retireRestoredCopies(record){
 const {file,state}=record;
 if(state.status!=='restored')throw packageError('RECOVERY_REQUIRED','The original AutoSubs must be restored before removing replacement copies');
 const [retained,stage,restore,manifest,backup]=retirementPaths(state);
 const candidates=[
  {file:retained,expected:state.installedFiles},{file:stage,expected:state.installedFiles},
  {file:restore,expected:state.originalFiles},{file:manifest},{file:backup,expected:state.originalFiles},
 ].map(candidate=>({...candidate,stat:present(candidate.file)})).filter(candidate=>candidate.stat);
 if(!candidates.length&&!state.backupRetained)return [];
 try{
  for(const candidate of candidates){
   if(candidate.file===manifest){
    if(!candidate.stat.isFile()||state.stagingManifest!==manifest||fileHash(manifest)!==state.stagingManifestSha256)throw Error('Assembly manifest identity differs');
   }else{
    if(!candidate.stat.isDirectory()||!Array.isArray(candidate.expected))throw Error('Application copy identity is unavailable');
    verifyInventory(candidate.file,candidate.expected);
    signature(candidate.file);
   }
  }
  for(const candidate of candidates){
   const current=present(candidate.file);
   if(!current||current.dev!==candidate.stat.dev||current.ino!==candidate.stat.ino)throw Error('Application copy changed during verification');
   if(candidate.file===manifest)fs.unlinkSync(manifest);
   else fs.rmSync(candidate.file,{recursive:true,maxRetries:2});
  }
 }catch(error){
  throw Object.assign(packageError('CLEANUP_REQUIRED','The current AutoSubs was preserved. A transaction copy could not be removed: '+error.message),{maintenanceJournal:file});
 }
 state.backupRetained=false;
 state.copiesRetiredAt=new Date().toISOString();
 writeRecord(file,state);
 return candidates.map(candidate=>candidate.file);
}
export function restoreAndRetire(journal,selectedApp,recordRoot){
 const pending=pendingMaintenance(selectedApp,recordRoot);
 if(pending)throw Object.assign(packageError('RECOVERY_REQUIRED','Recover the incomplete AutoSubs maintenance operation first'),{maintenanceJournal:pending});
 const current=coreRecord(journal,selectedApp,recordRoot);
 const result=restorePlugin(current.file);
 const retiredCopies=[];
 for(const record of listRecords(selectedApp,recordRoot))if(record.state.status==='restored')retiredCopies.push(...retireRestoredCopies(record));
 return {...result,backupRetained:false,retiredCopies};
}
function snapshotIdentity(state){return JSON.stringify([state.selected,state.token,state.backup,state.restore,state.retained,state.originalHostSha256,state.originalFiles,state.installedFiles]);}
function restorePrevious(operation){
 const previous=coreRecord(operation.previousJournal,operation.selectedApp,operation.recordRoot);
 if(snapshotIdentity(previous.state)!==snapshotIdentity(operation.previousState))throw packageError('JOURNAL_INVALID','Previous installation ownership changed');
 const old=operation.previousState;
 const successors=listRecords(operation.selectedApp,operation.recordRoot).filter(record=>record.file!==previous.file&&Date.parse(record.state.started)>=Date.parse(operation.started));
 const active=successors.filter(record=>!['restored','rolled-back'].includes(record.state.status));
 if(active.length>1)throw packageError('AMBIGUOUS_RECORD','More than one successor installation exists');
 if(active.length===1)restorePlugin(active[0].file);
 stopped();
 if(fs.existsSync(old.selected)&&equal(inventory(old.selected),old.installedFiles)){
  previous.state.status='installed';previous.state.maintenanceRecoveredAt=new Date().toISOString();writeRecord(previous.file,previous.state);return;
 }
 verifyInventory(old.backup,old.originalFiles);signature(old.backup);
 verifyInventory(old.retained,old.installedFiles);signature(old.retained);
 if(fs.existsSync(old.restore)){
  verifyInventory(old.restore,old.originalFiles);
  fs.renameSync(old.restore,path.join(path.dirname(old.selected),'.opencc-autosubs-maintenance-stage-'+operation.token+'.app'));
 }
 const originalAside=path.join(path.dirname(old.selected),'.opencc-autosubs-maintenance-original-'+operation.token+'.app');
 if(fs.existsSync(originalAside))throw packageError('RECOVERY_REQUIRED','Preserve the previous recovery directory');
 let moved=false,restored=false;
 try{
  if(fs.existsSync(old.selected)){verifyInventory(old.selected,old.originalFiles);fs.renameSync(old.selected,originalAside);moved=true;}
  fs.renameSync(old.retained,old.selected);restored=true;verifyInventory(old.selected,old.installedFiles);signature(old.selected);
 }catch(error){if(restored)fs.renameSync(old.selected,old.retained);if(moved)fs.renameSync(originalAside,old.selected);throw error;}
 previous.state.status='installed';previous.state.maintenanceRecoveredAt=new Date().toISOString();writeRecord(previous.file,previous.state);
}
export function recoverMaintenance(journal,selectedApp,recordRoot){
 const actual=ownedPath(journal,recordRoot),operation=readJson(actual);
 if(operation.schema!=='OpenCC.AutoSubs.MacMaintenanceTransaction/1'||!uuid.test(operation.token)||operation.selectedApp!==selectedApp||operation.recordRoot!==recordRoot||path.basename(path.dirname(actual))!==operation.token)throw packageError('JOURNAL_INVALID','Maintenance record does not own this host');
 if(operation.phase==='complete')return restoreAndRetire(operation.successorJournal,selectedApp,recordRoot);
 if(operation.phase==='previous-restored'){
  const previous=coreRecord(operation.previousJournal,selectedApp,recordRoot);
  if(snapshotIdentity(previous.state)!==snapshotIdentity(operation.previousState))throw packageError('JOURNAL_INVALID','Previous installation ownership changed');
  verifyInventory(selectedApp,previous.state.installedFiles);signature(selectedApp);
 }
 if(operation.phase!=='previous-restored'){
  restorePrevious(operation);operation.phase='previous-restored';operation.recoveredAt=new Date().toISOString();writeRecord(actual,operation);
 }
 return {status:'previous-plugin-restored',journal:operation.previousJournal,maintenanceJournal:actual,selected:selectedApp,hostAppRuns:0,modelRuns:0};
}
export function maintain(action,selectedApp,recordRoot,sharedManifest,engineAssets,journal,api={installPlugin,restorePlugin}){
 const previous=findRecord(selectedApp,recordRoot,journal);
 if(!previous||['restored','rolled-back'].includes(previous.state.status))return api.installPlugin(selectedApp,sharedManifest,engineAssets,recordRoot);
 verifyInventory(selectedApp,previous.state.installedFiles);signature(selectedApp);
 const token=crypto.randomUUID(),directory=path.join(recordRoot,'.maintenance',token);fs.mkdirSync(directory,{recursive:true,mode:0o700});
 const file=path.join(directory,'transaction.json'),operation={schema:'OpenCC.AutoSubs.MacMaintenanceTransaction/1',token,action,selectedApp,recordRoot,started:new Date().toISOString(),previousJournal:previous.file,previousState:previous.state,phase:'preparing',hostAppRuns:0,modelRuns:0};writeRecord(file,operation);
 let result;
 try{
  operation.phase='restoring-previous';writeRecord(file,operation);api.restorePlugin(previous.file);operation.phase='original-restored';writeRecord(file,operation);
  result=api.installPlugin(selectedApp,sharedManifest,engineAssets,recordRoot);operation.successorJournal=result.journal;operation.phase='complete';operation.finished=new Date().toISOString();writeRecord(file,operation);
 }catch(error){
  operation.error=error.message;operation.phase='recovering-previous';writeRecord(file,operation);
  try{restorePrevious(operation);operation.phase='previous-restored';operation.recoveredAt=new Date().toISOString();writeRecord(file,operation);}
  catch(recovery){operation.phase='recovery-required';operation.recoveryError=recovery.message;writeRecord(file,operation);}
  throw Object.assign(error,{maintenanceJournal:file,previousPluginRestored:operation.phase==='previous-restored'});
 }
 const retiredCopies=retireRestoredCopies(coreRecord(previous.file,selectedApp,recordRoot));
 return {...result,maintenanceJournal:file,previousJournal:previous.file,maintenanceAction:action,retiredCopies};
}
