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
function recordOwnership(file,selectedApp,recordRoot){
 const actual=ownedPath(file,recordRoot),state=readJson(actual);
 if(state.schema!=='OpenCC.SE.MacPluginTransaction/1'||!uuid.test(state.token)||path.basename(path.dirname(actual))!==state.token||state.selected!==selectedApp||!Array.isArray(state.originalFiles)||(typeof state.originalHostSha256!=='string'||!/^[a-f0-9]{64}$/.test(state.originalHostSha256)))throw packageError('JOURNAL_INVALID','Installation record does not own the selected host');
 const parent=path.dirname(selectedApp),expected={backup:selectedApp.slice(0,-4)+'.opencc-backup-'+state.token+'.app',stage:path.join(parent,'.opencc-stage-'+state.token+'.app'),retained:path.join(parent,'.opencc-retained-'+state.token+'.app'),restore:path.join(parent,'.opencc-restore-'+state.token+'.app')};
 for(const [key,value] of Object.entries(expected))if(state[key]!==value)throw packageError('JOURNAL_INVALID','Installation record paths differ');
 return {file:actual,state};
}
function supportedJournalHost(state){
 return Object.values(hosts.hosts).some(host=>host.officialHostSha256===state.originalHostSha256);
}
export function coreRecord(file,selectedApp,recordRoot){
 const record=recordOwnership(file,selectedApp,recordRoot);
 if(!supportedJournalHost(record.state))throw packageError('JOURNAL_INVALID','Installation record does not own the selected host');
 return record;
}
function retiredForeignRecord(state){
 if(!isTerminal(state)||!state.originalFiles.length)return false;
 const stageManifest=state.stage+'.PAYLOAD.json';
 if(state.stagingManifest!=null&&state.stagingManifest!==stageManifest)return false;
 return ![state.backup,state.stage,state.retained,state.restore,stageManifest].some(presentCopy);
}
function listRecords(selectedApp,recordRoot){
 if(!fs.existsSync(recordRoot))return [];
 const result=[];
 for(const name of fs.readdirSync(recordRoot))if(uuid.test(name)){
  const file=path.join(recordRoot,name,'transaction.json');if(!fs.existsSync(file))continue;
  const state=readJson(file);if(state.selected!==selectedApp)continue;
  const record=recordOwnership(file,selectedApp,recordRoot);
  if(supportedJournalHost(record.state))result.push(record);
  else if(!retiredForeignRecord(record.state))throw packageError('JOURNAL_INVALID','Installation record does not own the selected host');
 }
 return result;
}
function isTerminal(state){return state.status==='restored'||state.status==='rolled-back';}
export function findRecord(selectedApp,recordRoot,journal){
 if(journal)return coreRecord(journal,selectedApp,recordRoot);
 const active=listRecords(selectedApp,recordRoot).filter(record=>!isTerminal(record.state));
 if(active.length>1)throw packageError('AMBIGUOUS_RECORD','More than one active installation record exists');
 return active[0]??null;
}
export function findRestoredRecord(identity,recordRoot,cleanupOnly=false){
 const records=listRecords(identity.selected,recordRoot).filter(({state})=>
  state.status==='restored'&&state.originalHostSha256===identity.originalHostSha256&&(!cleanupOnly||hasRestoredArtifacts(state)));
 if(!records.length)return null;
 let current;
 try{current=inventory(identity.selected);}catch{return null;}
 const matching=records.filter(({state})=>equal(state.originalFiles,current))
  .sort((a,b)=>Date.parse(b.state.started)-Date.parse(a.state.started));
 return matching.find(({state})=>hasRestoredArtifacts(state))??matching[0]??null;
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
  if(operation.schema!=='OpenCC.SE.MacMaintenanceTransaction/1'||operation.token!==token||operation.recordRoot!==recordRoot||actual!==expected)throw packageError('JOURNAL_INVALID','Invalid maintenance record for the selected Subtitle Edit');
  pending.push(actual);
 }
 if(pending.length>1)throw packageError('AMBIGUOUS_RECORD','More than one incomplete Subtitle Edit maintenance operation exists');
 return pending[0]??null;
}
function stopped(){
 const processes=execFileSync('/bin/ps',['-axo','pid=,comm='],{encoding:'utf8'}).split('\n');
 if(processes.some(line=>/\/SubtitleEdit$/.test(line.trim())))throw packageError('HOST_RUNNING','Close Subtitle Edit before changing its plugin');
}
function signature(app){execFileSync('/usr/bin/codesign',['--verify','--deep','--strict',app],{encoding:'utf8'});}
function presentCopy(file){return fs.lstatSync(file,{throwIfNoEntry:false,bigint:true});}
function sameNode(a,b){return a&&b&&a.dev===b.dev&&a.ino===b.ino&&a.mode===b.mode;}
function verifiedStagingManifest(state){
 const file=state.stage+'.PAYLOAD.json';
 if(state.stagingManifest!==file||!/^[a-f0-9]{64}$/.test(state.stagingManifestSha256))return null;
 try{
  const stat=presentCopy(file);
  return stat?.isFile()&&fs.realpathSync(file)===file&&fileHash(file)===state.stagingManifestSha256?{file,stat}:null;
 }catch{return null;}
}
function verifyCopy(file,stat,expected){
 if(!stat?.isDirectory()||fs.realpathSync(file)!==file||!Array.isArray(expected)||!expected.length)throw Error('Application copy identity is unavailable: '+path.basename(file));
 verifyInventory(file,expected);signature(file);
}
export function hasRestoredCopies(state){
 return state?.status==='restored'&&[state.retained,state.backup].some(presentCopy);
}
function hasRestoredArtifacts(state){return hasRestoredCopies(state)||!!verifiedStagingManifest(state);}
export function restoreAndRetire(journal,selectedApp,recordRoot){
 const pending=pendingMaintenance(selectedApp,recordRoot);
 if(pending)throw Object.assign(packageError('RECOVERY_REQUIRED','Recover the incomplete Subtitle Edit maintenance operation first'),{maintenanceJournal:pending});
 const record=coreRecord(journal,selectedApp,recordRoot);
 if(path.basename(record.file)!=='transaction.json')throw packageError('JOURNAL_INVALID','Invalid Subtitle Edit transaction filename');
 if(isTerminal(record.state)){
  const active=findRecord(selectedApp,recordRoot);
  if(active)throw Object.assign(packageError('RECOVERY_REQUIRED','The active Subtitle Edit transaction owns this application'),{maintenanceJournal:active.file});
  try{verifyCopy(selectedApp,presentCopy(selectedApp),record.state.originalFiles);}
  catch{throw packageError('HOST_CHANGED','This historical transaction does not match the current original Subtitle Edit');}
 }
 const result=restorePlugin(record.file);
 const {file,state}=coreRecord(record.file,selectedApp,recordRoot);
 if(state.status!=='restored')throw packageError('RECOVERY_REQUIRED','Restore the original Subtitle Edit before retiring transaction copies');
 const copies=[
  {file:state.retained,expected:state.installedFiles},
  {file:state.backup,expected:state.originalFiles},
 ].map(copy=>({...copy,stat:presentCopy(copy.file)})).filter(copy=>copy.stat);
 const manifest=verifiedStagingManifest(state);
 let retiredStagingManifest=null;
 try{
  if(copies.length||manifest){
   const original=presentCopy(state.selected);
   verifyCopy(state.selected,original,state.originalFiles);
   for(const copy of copies){
    if(copy.stat.dev!==original.dev||sameNode(copy.stat,original))throw Error('Application copy is not an independent sibling');
    verifyCopy(copy.file,copy.stat,copy.expected);
   }
   if(copies.length===2&&sameNode(copies[0].stat,copies[1].stat))throw Error('Transaction paths point to the same directory');
   for(const copy of copies){
    if(pendingMaintenance(selectedApp,recordRoot))throw Error('An incomplete Subtitle Edit maintenance operation owns the recovery paths');
    stopped();
    if(!sameNode(copy.stat,presentCopy(copy.file))||!sameNode(original,presentCopy(state.selected)))throw Error('Application copy changed during verification');
    fs.rmSync(copy.file,{recursive:true,maxRetries:2});
   }
   if(hasRestoredCopies(state))throw Error('A transaction copy still occupies its recorded path');
   if(manifest){
    if(pendingMaintenance(selectedApp,recordRoot)||!sameNode(original,presentCopy(state.selected)))throw Error('The application or maintenance state changed during verification');
    const current=verifiedStagingManifest(state);
    if(current&&current.stat.dev===original.dev&&sameNode(manifest.stat,current.stat)){
     fs.unlinkSync(manifest.file);
     retiredStagingManifest=manifest.file;
    }
   }
  }
 }catch(error){
  throw Object.assign(packageError('CLEANUP_REQUIRED','The original Subtitle Edit was restored. A transaction copy was preserved or could not be removed: '+error.message),{maintenanceJournal:file});
 }
 if(copies.length||retiredStagingManifest||state.backupRetained!==false||state.pluginCopyRetained!==false){
  state.backupRetained=false;
  state.pluginCopyRetained=false;
  const retiredAt=new Date().toISOString();
  if(copies.some(copy=>copy.file===state.backup))state.backupRetiredAt=retiredAt;
  if(copies.some(copy=>copy.file===state.retained))state.pluginCopyRetiredAt=retiredAt;
  if(retiredStagingManifest)state.stagingManifestRetiredAt=retiredAt;
  writeRecord(file,state);
 }
 return {...result,backupRetained:false,pluginCopyRetained:false,retiredCopies:copies.map(copy=>copy.file),retiredStagingManifest};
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
  fs.renameSync(old.restore,path.join(path.dirname(old.selected),'.opencc-maintenance-stage-'+operation.token+'.app'));
 }
 const originalAside=path.join(path.dirname(old.selected),'.opencc-maintenance-original-'+operation.token+'.app');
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
 if(operation.schema!=='OpenCC.SE.MacMaintenanceTransaction/1'||!uuid.test(operation.token)||operation.selectedApp!==selectedApp||operation.recordRoot!==recordRoot||path.basename(path.dirname(actual))!==operation.token)throw packageError('JOURNAL_INVALID','Maintenance record does not own this host');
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
 const file=path.join(directory,'transaction.json'),operation={schema:'OpenCC.SE.MacMaintenanceTransaction/1',token,action,selectedApp,recordRoot,started:new Date().toISOString(),previousJournal:previous.file,previousState:previous.state,phase:'preparing',hostAppRuns:0,modelRuns:0};writeRecord(file,operation);
 try{
  operation.phase='restoring-previous';writeRecord(file,operation);api.restorePlugin(previous.file);operation.phase='original-restored';writeRecord(file,operation);
  const result=api.installPlugin(selectedApp,sharedManifest,engineAssets,recordRoot);operation.successorJournal=result.journal;operation.phase='complete';operation.finished=new Date().toISOString();writeRecord(file,operation);
  return {...result,maintenanceJournal:file,previousJournal:previous.file,maintenanceAction:action};
 }catch(error){
  operation.error=error.message;operation.phase='recovering-previous';writeRecord(file,operation);
  try{restorePrevious(operation);operation.phase='previous-restored';operation.recoveredAt=new Date().toISOString();writeRecord(file,operation);}
  catch(recovery){operation.phase='recovery-required';operation.recoveryError=recovery.message;writeRecord(file,operation);}
  throw Object.assign(error,{maintenanceJournal:file,previousPluginRestored:operation.phase==='previous-restored'});
 }
}
