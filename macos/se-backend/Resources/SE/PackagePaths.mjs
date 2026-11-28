import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import {fileURLToPath} from 'node:url';
import {requireHash,fileHash,relativeFile} from './BundleFiles.mjs';

export function packageError(code,message){return Object.assign(new Error(message),{installerCode:code});}
export function within(root,value){const local=path.relative(root,value);return local!==''&&!path.isAbsolute(local)&&local!=='..'&&!local.startsWith('..'+path.sep);}
function inside(contents,relative,kind){
 if(typeof relative!=='string'||!relative||relative.includes('\\')||relative.includes(':')||path.isAbsolute(relative)||relative.split('/').some(part=>!part||part==='.'||part==='..'))throw packageError('LAYOUT_INVALID','Invalid installer resource path');
 const resolved=fs.realpathSync(path.join(contents,relative));
 if(!within(contents,resolved)||(kind==='file'?!fs.statSync(resolved).isFile():!fs.statSync(resolved).isDirectory()))throw packageError('LAYOUT_INVALID','Installer resource points outside its bundle');
 return resolved;
}
export function loadPackage(){
 let contents=fs.realpathSync(path.dirname(fileURLToPath(import.meta.url)));
 while(path.basename(contents)!=='Contents'){const parent=path.dirname(contents);if(parent===contents)throw packageError('LAYOUT_INVALID','Installer must run from its bundle');contents=parent;}
 const layoutPath=path.join(contents,'Resources/installer-layout.json');
 if(fs.statSync(layoutPath).size>64*1024)throw packageError('LAYOUT_INVALID','Installer layout is too large');
 const layout=JSON.parse(fs.readFileSync(layoutPath));
 if(layout.schema!=='OpenCC.MacInstallerLayout/1'||layout.anchor!=='bundle-contents')throw packageError('LAYOUT_INVALID','Unsupported installer layout');
 const sharedRoot=inside(contents,layout.sharedRoot,'directory'),sharedManifest=inside(contents,layout.sharedManifest,'file'),engineAssets=inside(contents,layout.engineRoot,'directory'),nodeExecutable=inside(contents,layout.nodeExecutable,'file');
 if(fs.realpathSync(process.execPath)!==nodeExecutable)throw packageError('RUNTIME_UNAVAILABLE','Installer private runtime identity differs');
 return {contents,sharedRoot,sharedManifest,engineAssets,nodeExecutable,layoutSha256:fileHash(layoutPath)};
}
export function verifyInputs(pack){
 const input=JSON.parse(fs.readFileSync(pack.sharedManifest));
 if(input.schema!=='OpenCC.SE.MacSharedInput/1'||!Array.isArray(input.files)||input.files.length===0)throw packageError('PAYLOAD_INVALID','Shared installer payload is invalid');
 if(input.root!=='.')throw packageError('PAYLOAD_INVALID','Shared payload must use its package-relative root');
 if(fs.realpathSync(path.dirname(pack.sharedManifest))!==pack.sharedRoot)throw packageError('LAYOUT_INVALID','Shared payload root differs from the installer layout');
 const seen=new Set();
 for(const file of input.files){if(seen.has(file.path))throw packageError('PAYLOAD_INVALID','Duplicate shared payload entry');seen.add(file.path);requireHash(relativeFile(pack.sharedRoot,file.path),file.sha256,file.bytes);}
 const engine=JSON.parse(fs.readFileSync(new URL('./engine-input.json',import.meta.url)));
 if(engine.schema!=='OpenCC.SE.EngineAssets/1'||!Array.isArray(engine.files)||!engine.files.length)throw packageError('PAYLOAD_INVALID','Engine asset manifest is invalid');
 for(const file of engine.files)requireHash(relativeFile(pack.engineAssets,file.path),file.sha256,file.bytes);
 return input;
}
export function rebaseManifest(pack,input,recordRoot){
 if(typeof recordRoot!=='string'||!path.isAbsolute(recordRoot)||recordRoot.split(path.sep).some(part=>part.endsWith('.app')))throw packageError('INVALID_REQUEST','Private installation records must be outside app bundles');
 const directory=path.join(recordRoot,'.requests',crypto.randomUUID());fs.mkdirSync(directory,{recursive:true,mode:0o700});
 const file=path.join(directory,'shared-input.json');fs.writeFileSync(file,JSON.stringify({...input,root:pack.sharedRoot},null,2)+'\n',{flag:'wx',mode:0o600});
 return {path:file,sourceSha256:fileHash(pack.sharedManifest),reboundSha256:fileHash(file)};
}
