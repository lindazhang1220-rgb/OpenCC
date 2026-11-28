import fs from 'node:fs';
import crypto from 'node:crypto';

// M1 isolated-copy patch: an exact source digest is mandatory. The caller must
// separately sign and validate the resulting bundle. Never edits the input.
const [input,output,expected,loadName]=process.argv.slice(2);
if(!input||!output||!expected||!loadName||!/^[0-9a-f]{64}$/.test(expected))throw Error('Usage: node patch-macho.mjs input output source-sha @executable_path/...');
if(!/^@executable_path\/\.\.\/Frameworks\/[A-Za-z0-9_.-]+\.dylib$/.test(loadName))throw Error('Invalid fixed loader path');
if(fs.existsSync(output))throw Error('Output exists');
const source=fs.readFileSync(input),sha=crypto.createHash('sha256').update(source).digest('hex');
if(sha!==expected||source.readUInt32LE(0)!==0xfeedfacf)throw Error('Input identity or Mach-O format mismatch');
const ncmds=source.readUInt32LE(16),cmdbytes=source.readUInt32LE(20),end=32+cmdbytes;
let cursor=32;const sections=[];
for(let n=0;n<ncmds;n++){
  const cmd=source.readUInt32LE(cursor),size=source.readUInt32LE(cursor+4);
  if(size<8||cursor+size>end)throw Error('Invalid load command');
  if(cmd===0x19){const count=source.readUInt32LE(cursor+64);for(let i=0;i<count;i++){const section=cursor+72+i*80;if(section+80>cursor+size)throw Error('Invalid section');const at=source.readUInt32LE(section+48);if(at)sections.push(at);}}
  cursor+=size;
}
if(cursor!==end||!sections.length)throw Error('Invalid header');
const first=Math.min(...sections),name=Buffer.from(loadName+'\0','utf8'),size=(24+name.length+7)&~7;
if(first<end||size>first-end||!source.subarray(end,end+size).every(b=>b===0))throw Error('Insufficient clean header space');
const outputBytes=Buffer.from(source);outputBytes.writeUInt32LE(ncmds+1,16);outputBytes.writeUInt32LE(cmdbytes+size,20);
outputBytes.writeUInt32LE(0xc,end);outputBytes.writeUInt32LE(size,end+4);outputBytes.writeUInt32LE(24,end+8);
outputBytes.writeUInt32LE(0,end+12);outputBytes.writeUInt32LE(0x10000,end+16);outputBytes.writeUInt32LE(0x10000,end+20);name.copy(outputBytes,end+24);
fs.writeFileSync(output,outputBytes,{flag:'wx',mode:0o755});
console.log(JSON.stringify({schema:'OpenCC.MacMachOLoadPatch/1',inputSha256:sha,outputSha256:crypto.createHash('sha256').update(outputBytes).digest('hex'),bytes:outputBytes.length,loadName,commandSize:size,scope:'Isolated unsigned input for subsequent signing; not actual host acceptance'}));
