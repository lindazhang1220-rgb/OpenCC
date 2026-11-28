import fs from 'node:fs';
import path from 'node:path';
import {execFileSync} from 'node:child_process';
import {managedBundle,relativeFile,requireHash} from './BundleFiles.mjs';

export function verifiedPatchTools(packageRoot, expected) {
  const manifest=JSON.parse(fs.readFileSync(path.join(packageRoot,'patcher','manifest.json'),'utf8'));
  if(manifest.schema!=='OpenCC.SE.MacPatchTools/1' || manifest.bootstrap?.sha256!==expected.bootstrapSha256)
    throw Error('Subtitle Edit adapter inputs could not be verified');
  const files=['patcher','bootstrap'].map(name=>{
    const file=manifest[name];
    const actual=relativeFile(packageRoot,file.path);
    requireHash(actual,file.sha256,file.bytes);
    return actual;
  });
  return {patcher:files[0], bootstrap:files[1]};
}

function updateLinkEdit(input, output) {
  const originalBytes=fs.statSync(input).size;
  const data=fs.readFileSync(output);
  const loadCommandsEnd=32+data.readUInt32LE(20);
  let cursor=32;
  let linkEditFound=false;
  for(let i=0;i<data.readUInt32LE(16);i++){
    const kind=data.readUInt32LE(cursor);
    const size=data.readUInt32LE(cursor+4);
    if(size<8||cursor+size>loadCommandsEnd||kind===0x1d)throw Error('Unexpected Mach-O load command');
    if(kind===0x19&&data.toString('ascii',cursor+8,cursor+24).split('\0',1)[0]==='__LINKEDIT'){
      if(linkEditFound||size<72)throw Error('Unexpected __LINKEDIT command');
      linkEditFound=true;
      const offset=Number(data.readBigUInt64LE(cursor+40));
      const oldSize=Number(data.readBigUInt64LE(cursor+48));
      if(offset+oldSize!==originalBytes||data.length<=originalBytes)throw Error('Unexpected __LINKEDIT bounds');
      data.writeBigUInt64LE(BigInt(Math.ceil((data.length-offset)/16384)*16384),cursor+32);
      data.writeBigUInt64LE(BigInt(data.length-offset),cursor+48);
    }
    cursor+=size;
  }
  if(!linkEditFound||cursor!==loadCommandsEnd)throw Error('Missing valid Mach-O __LINKEDIT command');
  fs.writeFileSync(output,data);
}

export function buildHostAdapter(packageRoot, stagedHost, expected) {
  requireHash(stagedHost,expected.officialHostSha256);
  const {patcher,bootstrap}=verifiedPatchTools(packageRoot,expected);
  const temporary=fs.mkdtempSync(path.join(path.dirname(stagedHost),'.opencc-patch-'));
  const input=path.join(temporary,'original');
  const output=path.join(temporary,'patched');
  const run=(exe,args)=>execFileSync(exe,args,{encoding:'utf8',timeout:90000,maxBuffer:1048576,env:{...process.env,DOTNET_BUNDLE_EXTRACT_BASE_DIR:path.join(temporary,'dotnet')}});
  try {
    fs.copyFileSync(stagedHost,input,fs.constants.COPYFILE_EXCL);
    run('/usr/bin/codesign',['--remove-signature',input]);
    const result=JSON.parse(run(patcher,[input,bootstrap,output]));
    if(result.platform!=='macos-arm64'||result.bootstrapSha256!==expected.bootstrapSha256)
      throw Error('Unexpected Subtitle Edit adapter output');
    requireHash(output,result.outputSha256);
    managedBundle(output,expected);
    updateLinkEdit(input,output);
    fs.chmodSync(output,0o755);
    fs.renameSync(output,stagedHost);
  } finally {
    fs.rmSync(temporary,{recursive:true});
  }
}
