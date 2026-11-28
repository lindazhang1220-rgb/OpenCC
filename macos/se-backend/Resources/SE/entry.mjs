import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';

const actions=new Set(['probe','plan','install','restore','repair','recover']);
const fields=new Set(['schema','protocolVersion','action','selectedApp','recordRoot','sharedManifest','engineAssets','journal']);
const response=(action,ok,status,error,data)=>({schema:'OpenCC.MacInstallerResult/1',protocolVersion:1,ok,action,status,error,data});
function validate(request){
 if(!request||Array.isArray(request)||typeof request!=='object'||Object.keys(request).some(key=>!fields.has(key))||request.schema!=='OpenCC.MacInstallerRequest/1'||request.protocolVersion!==1||!actions.has(request.action))throw Object.assign(new Error('Malformed or unsupported installer request'),{installerCode:'INVALID_REQUEST'});
 for(const field of ['selectedApp','recordRoot','sharedManifest','engineAssets'])if(typeof request[field]!=='string'||!request[field]||!path.isAbsolute(request[field]))throw Object.assign(new Error('Invalid internal installer path: '+field),{installerCode:'INVALID_REQUEST'});
 if(request.journal!==undefined&&(typeof request.journal!=='string'||!path.isAbsolute(request.journal)))throw Object.assign(new Error('Invalid installation journal'),{installerCode:'INVALID_REQUEST'});
 if(request.recordRoot.split(path.sep).some(part=>part.endsWith('.app')))throw Object.assign(new Error('Private records must remain outside application bundles'),{installerCode:'INVALID_REQUEST'});
}
function codeFor(error){
 if(error.installerCode)return error.installerCode;
 if(error.code==='EACCES'||error.code==='EPERM')return 'PERMISSION_DENIED';
 if(/Unsupported host identity/.test(error.message))return 'UNSUPPORTED_HOST';
 if(/Close Subtitle Edit/.test(error.message))return 'HOST_RUNNING';
 if(/bundle manifest differs|host changed|content changed|recovery paths|record.*differ/i.test(error.message))return 'HOST_CHANGED';
 return 'OPERATION_FAILED';
}
export async function execute(request){
 const action=typeof request?.action==='string'?request.action:'';
 try{
  validate(request);
  if(process.platform!=='darwin'||process.arch!=='arm64')throw Object.assign(new Error('This installer component requires macOS arm64'),{installerCode:'PLATFORM_UNSUPPORTED'});
  const paths=await import('./PackagePaths.mjs'),maintenance=await import('./Maintenance.mjs'),core=await import('./PluginTransaction.mjs'),files=await import('./BundleFiles.mjs');
  const pack=paths.loadPackage();
  if(fs.realpathSync(request.sharedManifest)!==pack.sharedManifest||fs.realpathSync(request.engineAssets)!==pack.engineAssets)throw paths.packageError('LAYOUT_INVALID','Dispatcher resource paths differ from the installer bundle');
  const selected=maintenance.canonicalTarget(request.selectedApp),recordRoot=path.resolve(request.recordRoot);
  let record=null;
  if(request.journal){
   const real=fs.realpathSync(request.journal);
   if(!fs.existsSync(recordRoot)||!paths.within(fs.realpathSync(recordRoot),real))throw paths.packageError('JOURNAL_INVALID','Installation record is outside the private record root');
   const schema=JSON.parse(fs.readFileSync(real)).schema;
   if(schema==='OpenCC.SE.MacMaintenanceTransaction/1'){
    if(!['restore','recover'].includes(action))throw paths.packageError('RECOVERY_REQUIRED','Recover the recorded maintenance operation first');
    const data=maintenance.recoverMaintenance(real,selected,recordRoot);return {exitCode:0,result:response(action,true,data.status,null,data)};
   }
  }
  const pending=maintenance.pendingMaintenance(selected,recordRoot);
  if(pending){
   if(action==='probe')return {exitCode:0,result:response(action,true,'recovery-required',null,{selected,installed:false,journal:pending,hostChanged:false,hostAppRuns:0,modelRuns:0})};
   if(action==='recover'){
    const data=maintenance.recoverMaintenance(pending,selected,recordRoot);return {exitCode:0,result:response(action,true,data.status,null,data)};
   }
   throw Object.assign(paths.packageError('RECOVERY_REQUIRED','Recover the incomplete Subtitle Edit maintenance operation first'),{maintenanceJournal:pending});
  }
  record=maintenance.findRecord(selected,recordRoot,request.journal);
  if(['restore','recover'].includes(action)){
   if(!record){
    const identity=core.identify(selected);
    record=maintenance.findRestoredRecord(identity,recordRoot);
    if(!record)return {exitCode:0,result:response(action,true,'not-installed',null,{...identity,hostChanged:false,hostAppRuns:0,modelRuns:0})};
   }
   const data=action==='restore'||['restored','rolled-back'].includes(record.state.status)
    ?maintenance.restoreAndRetire(record.file,selected,recordRoot):core.restorePlugin(record.file);
   return {exitCode:0,result:response(action,true,data.status,null,data)};
  }
  if(record&&!['installed','restored','rolled-back'].includes(record.state.status)){
   if(action==='probe')return {exitCode:0,result:response(action,true,'recovery-required',null,{selected,installed:false,journal:record.file,hostChanged:false,hostAppRuns:0,modelRuns:0})};
   throw Object.assign(paths.packageError('RECOVERY_REQUIRED','Recover the previous installation before continuing'),{maintenanceJournal:record.file});
  }
  const installed=record?.state.status==='installed';
  let identity;
  if(installed){files.verifyInventory(selected,record.state.installedFiles);identity={selected,version:record.state.version,originalHostSha256:record.state.originalHostSha256};}
  else identity=core.identify(selected);
  if(action==='probe'){
   const cleanupJournal=installed?null:maintenance.findRestoredRecord(identity,recordRoot,true)?.file??null;
   return {exitCode:0,result:response(action,true,installed?'installed':'supported',null,{...identity,installed,journal:installed?record.file:null,cleanupJournal,hostChanged:false,hostAppRuns:0,modelRuns:0})};
  }
  let input;
  try{input=paths.verifyInputs(pack);}catch(error){throw paths.packageError('PAYLOAD_INVALID',error.message);}
  if(action==='plan'&&installed)return {exitCode:0,result:response(action,true,'installed',null,{...identity,journal:record.file,sharedFiles:input.files.length,hostChanged:false,hostAppRuns:0,modelRuns:0})};
  if(action==='install'&&installed)return {exitCode:0,result:response(action,true,'already-installed',null,{...identity,journal:record.file,hostChanged:false,hostAppRuns:0,modelRuns:0})};
  const normalized=paths.rebaseManifest(pack,input,recordRoot);
  const data=action==='repair'?maintenance.maintain(action,selected,recordRoot,normalized.path,pack.engineAssets,request.journal):core.installPlugin(selected,normalized.path,pack.engineAssets,recordRoot,action==='plan');
  data.producerSharedManifestSha256=normalized.sourceSha256;data.normalizedSharedManifestSha256=normalized.reboundSha256;
  return {exitCode:0,result:response(action,true,data.status??'planned',null,data)};
 }catch(error){
  const errorCode=codeFor(error),data={errorCode};
  if(error.maintenanceJournal)data.journal=error.maintenanceJournal;
  if(error.previousPluginRestored!==undefined)data.previousPluginRestored=error.previousPluginRestored;
  return {exitCode:errorCode==='INVALID_REQUEST'?2:1,result:response(action,false,'refused',String(error.message||error).slice(0,4096),data)};
 }
}
async function main(){
 let outcome;
 try{
  let size=0;const chunks=[];
  for await(const chunk of process.stdin){size+=chunk.length;if(size>65536)throw new Error('Request exceeds 65536 bytes');chunks.push(chunk);}
  const text=new TextDecoder('utf-8',{fatal:true}).decode(Buffer.concat(chunks));outcome=await execute(JSON.parse(text));
 }catch(error){outcome={exitCode:2,result:response('',false,'refused',String(error.message).slice(0,4096),{errorCode:'INVALID_REQUEST'})};}
 const output=JSON.stringify(outcome.result);
 if(Buffer.byteLength(output,'utf8')>1048576){console.log(JSON.stringify(response(outcome.result.action,false,'failed','Installer response exceeds its protocol limit',{errorCode:'RESPONSE_TOO_LARGE'})));process.exitCode=1;return;}
 process.stdout.write(output+'\n');process.exitCode=outcome.exitCode;
}
if(process.argv[1]&&path.resolve(process.argv[1])===fileURLToPath(import.meta.url))await main();
