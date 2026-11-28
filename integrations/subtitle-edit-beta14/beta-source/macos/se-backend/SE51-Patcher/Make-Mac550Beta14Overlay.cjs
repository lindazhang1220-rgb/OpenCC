const fs = require('node:fs');
const path = require('node:path');
const zlib = require('node:zlib');
const {createHash} = require('node:crypto');
const [stage, receiptPath, output, hostManifest, adapterPath] = process.argv.slice(2);
const sha = data => createHash('sha256').update(data).digest('hex');
const receipt = JSON.parse(fs.readFileSync(receiptPath,'utf8').replace(/^\uFEFF/,''));
const bytes = fs.readFileSync(stage);
if (receipt.sourceSha256 !== 'c0b2986f8ce8afbf188d56721dfb999d78c0d48e60e99ca6aaa0e98eb644bdeb' ||
    sha(bytes)!==receipt.outputSha256 || receipt.platform!=='macos-arm64' || receipt.bundleEntries!==253 ||
    receipt.patchedOffset % 4096 || bytes.readUInt32LE(0)!==0xfeedfacf || bytes.readUInt32LE(4)!==0x0100000c)
  throw Error('Not the verified unsigned ARM64 5.5 beta14 patch stage.');
let cursor=32;
let found=0;
const commandsEnd=32+bytes.readUInt32LE(20);
for(let i=0;i<bytes.readUInt32LE(16);i++) {
  const kind=bytes.readUInt32LE(cursor);
  const size=bytes.readUInt32LE(cursor+4);
  if(size<8 || cursor+size>commandsEnd || kind===0x1d) throw Error('Unexpected Mach-O command');
  if(kind===0x19 && bytes.toString('ascii',cursor+8,cursor+24).replace(/\0.*/, '')==='__LINKEDIT') {
    const offset=Number(bytes.readBigUInt64LE(cursor+40));
    const previous=Number(bytes.readBigUInt64LE(cursor+48));
    if(++found!==1 || size<72 || offset+previous!==148221760 || bytes.length<=offset+previous)
      throw Error('Unexpected __LINKEDIT bounds');
    bytes.writeBigUInt64LE(BigInt(Math.ceil((bytes.length-offset)/16384)*16384),cursor+32);
    bytes.writeBigUInt64LE(BigInt(bytes.length-offset),cursor+48);
  }
  cursor+=size;
}
if(found!==1 || cursor!==commandsEnd) throw Error('Missing __LINKEDIT');
const packed=zlib.gzipSync(bytes,{level:6});
fs.mkdirSync(path.dirname(output),{recursive:true});
fs.writeFileSync(output,packed,{flag:'wx'});
const readback=fs.readFileSync(output);
if(sha(readback)!==sha(packed) || !zlib.gunzipSync(readback).equals(bytes)) throw Error('Host archive readback differs');
const host={
  file:'hosts/5.5/SubtitleEdit.gz',
  bytes:bytes.length,
  sha256:sha(bytes),
  archiveSha256:sha(packed),
  officialHostSha256:'05cf729e3e82a222e0dfa5807e8889b9a83e521d08b6fb7ea32c4e26b0c9b993',
  managedSha256:receipt.patchedAssemblySha256,
  managedOffset:receipt.patchedOffset,
  bundleEntries:receipt.bundleEntries,
  bootstrapSha256:receipt.bootstrapSha256,
  adapter:{file:'hosts/5.5/OpenCC.SE.Adapter.dll',sha256:sha(fs.readFileSync(adapterPath))}
};
const manifest=JSON.parse(fs.readFileSync(hostManifest,'utf8'));
if(manifest.hosts['5.5']) throw Error('Existing manifest entry must be preserved');
manifest.hosts['5.5']=host;
fs.writeFileSync(hostManifest,JSON.stringify(manifest,null,2)+'\n');
console.log(JSON.stringify({output:path.resolve(output),archiveBytes:packed.length,host,gzipReadbackVerified:true,requiresMacSigning:true}));
