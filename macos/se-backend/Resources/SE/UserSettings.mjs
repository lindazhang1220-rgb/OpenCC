import fs from 'node:fs';
import path from 'node:path';
import {fileHash} from './BundleFiles.mjs';

// Import the existing cache association only on first use of the shared UI.
// No model file is enumerated, moved or copied; existing user settings win.
export function preserveModelCache(home){
 const directory=path.join(home,'Library/Application Support/org.openstems.opencc'),destination=path.join(directory,'settings.json');
 const retained=()=>{
  const stat=fs.lstatSync(destination);
  if(!stat.isFile()||stat.isSymbolicLink())throw Error('Existing OpenCC user settings are not a regular file');
  return {status:'retained',path:destination,sha256:fileHash(destination),created:false};
 };
 if(fs.existsSync(destination))return retained();
 const source=path.join(home,'Library/Application Support/Subtitle Edit/OpenCC/storage-settings.json');
 if(!fs.existsSync(source))return {status:'no-existing-association',created:false};
 const stat=fs.lstatSync(source);
 if(!stat.isFile()||stat.isSymbolicLink()||stat.size>64*1024)throw Error('Existing SE cache settings are invalid');
 const settings=JSON.parse(fs.readFileSync(source,'utf8'));
 if(settings.schema!=='OpenCC.SE.StorageSettings/1'||typeof settings.modelCacheDirectory!=='string'||!path.isAbsolute(settings.modelCacheDirectory))throw Error('Existing SE cache association is invalid');
 const cache=fs.realpathSync(settings.modelCacheDirectory);
 if(!fs.statSync(cache).isDirectory()||cache.split(path.sep).some(part=>part.endsWith('.app')))throw Error('Existing model cache must be a directory outside app bundles');
 if(fs.existsSync(directory)){
  const parent=fs.lstatSync(directory);if(!parent.isDirectory()||parent.isSymbolicLink())throw Error('OpenCC user state root is invalid');
 }else fs.mkdirSync(directory,{recursive:true,mode:0o700});
 try{fs.writeFileSync(destination,JSON.stringify({schema:'OpenCC.UserSettings/1',modelCacheDirectory:cache},null,2)+'\n',{flag:'wx',mode:0o600});}
 catch(error){if(error.code==='EEXIST')return retained();throw error;}
 return {status:'inherited-se-association',path:destination,sha256:fileHash(destination),source,sourceSha256:fileHash(source),modelCacheDirectory:cache,created:true,modelFilesCopied:0};
}
