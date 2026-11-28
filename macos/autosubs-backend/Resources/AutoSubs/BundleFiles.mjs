import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import zlib from 'node:zlib';
export const hash=b=>crypto.createHash('sha256').update(b).digest('hex');
export function fileHash(file){
 const digest=crypto.createHash('sha256'),fd=fs.openSync(file,'r'),buffer=Buffer.alloc(1024*1024);
 try{for(;;){const size=fs.readSync(fd,buffer,0,buffer.length,null);if(!size)break;digest.update(buffer.subarray(0,size));}}finally{fs.closeSync(fd);}
 return digest.digest('hex');
}
export function relativeFile(base,name){
 if(typeof name!=='string'||!name||name.includes('\\')||name.includes(':')||path.isAbsolute(name)||name.split('/').some(p=>!p||p==='.'||p==='..'))throw Error('Invalid package path');
 const directory=fs.realpathSync(base),file=fs.realpathSync(path.join(directory,name)),relative=path.relative(directory,file);
 if(!relative||path.isAbsolute(relative)||relative==='..'||relative.startsWith('..'+path.sep)||!fs.statSync(file).isFile())throw Error('Package file points outside its root');
 return file;
}
export function requireHash(file,sha256,bytes){
 if(!/^[a-f0-9]{64}$/.test(sha256)||fileHash(file)!==sha256||(bytes!==undefined&&fs.statSync(file).size!==bytes))throw Error('File identity differs: '+file);
}
export function inventory(app){
 const root=fs.realpathSync(app),files=[];
 function walk(directory,relative=''){
  for(const name of fs.readdirSync(directory).sort()){
   const file=path.join(directory,name),local=path.posix.join(relative,name),stat=fs.lstatSync(file);
   if(stat.isSymbolicLink()){
    const target=fs.readlinkSync(file),resolved=fs.realpathSync(file),remaining=path.relative(root,resolved);
    if(path.isAbsolute(target)||path.isAbsolute(remaining)||remaining==='..'||remaining.startsWith('..'+path.sep))throw Error('External bundle link: '+local);
    files.push({path:local,type:'symlink',target});
   }else if(stat.isDirectory())walk(file,local);
   else if(stat.isFile())files.push({path:local,type:'file',bytes:stat.size,sha256:fileHash(file)});
   else throw Error('Unsupported bundle member: '+local);
  }
 }
 walk(root);return files;
}
export function verifyInventory(app,expected){
 const actual=inventory(app);
 if(JSON.stringify(actual)!==JSON.stringify(expected))throw Error('Installed bundle manifest differs');
 return actual.length;
}
export function managedBundle(host,expected){
 const data=fs.readFileSync(host),signature=Buffer.from('8b1202b96a612038727b930214d7a03213f5b9e6efae3318ee3b2dce24b36aae','hex'),marker=data.indexOf(signature);
 if(marker<8||data.indexOf(signature,marker+signature.length)>=0)throw Error('Invalid single-file marker');
 let cursor=Number(data.readBigInt64LE(marker-8));
 if(!Number.isSafeInteger(cursor)||cursor<0||cursor>data.length-12||data.readUInt32LE(cursor)!==6||data.readUInt32LE(cursor+4)!==0||data.readInt32LE(cursor+8)!==expected.bundleEntries)throw Error('Invalid single-file header');
 cursor+=12;
 function str(){let count=0,shift=0,value;do{if(cursor>=data.length||shift>28)throw Error('Invalid bundle string');value=data[cursor++];count|=(value&127)<<shift;shift+=7;}while(value&128);if(count<0||cursor+count>data.length)throw Error('Invalid bundle string bounds');const result=data.toString('utf8',cursor,cursor+count);cursor+=count;return result;}
 const bundleId=str();cursor+=40;const names=new Set();let managed=null;
 for(let i=0;i<expected.bundleEntries;i++){
  if(cursor>data.length-25)throw Error('Invalid bundle entry');
  const offset=Number(data.readBigInt64LE(cursor)),bytes=Number(data.readBigInt64LE(cursor+8)),compressed=Number(data.readBigInt64LE(cursor+16));cursor+=25;const name=str();
  if(names.has(name)||![offset,bytes,compressed].every(Number.isSafeInteger)||Math.min(offset,bytes,compressed)<0||offset+(compressed||bytes)>data.length)throw Error('Invalid bundle member');names.add(name);
  if(name==='SubtitleEdit.dll'){
   const input=data.subarray(offset,offset+(compressed||bytes)),output=compressed?zlib.inflateRawSync(input):input;
   if(output.length!==bytes||offset%4096||offset!==expected.managedOffset||hash(output)!==expected.managedSha256)throw Error('Managed assembly identity/alignment differs');
   managed={sha256:hash(output),offset,bytes};
  }
 }
 if(!managed)throw Error('Managed assembly missing');return {bundleId,managed};
}
