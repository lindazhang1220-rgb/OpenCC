import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';

const [baseArchive, inputs, output]=process.argv.slice(2).map(file=>fs.realpathSync(file));
assert(process.platform==='darwin' && process.arch==='arm64');
const run=(tool,args)=>execFileSync(tool,args,{encoding:'utf8',maxBuffer:6*1024**2,timeout:180000});
const sha=file=>createHash('sha256').update(fs.readFileSync(file)).digest('hex');
assert.equal(sha(baseArchive),'29245097adad980a508596169cbfbf5f0a7bad641354fa318ab5757278dd8e4e');
const app=path.join(output,'OpenCC.app');
const archive=path.join(output,'OpenCC-1.0.0-macOS-arm64.zip');
assert(!fs.existsSync(archive)&&!fs.existsSync(app));
run('/usr/bin/ditto',['-x','-k',baseArchive,output]);
run('/usr/bin/codesign',['--verify','--deep','--strict',app]);
const contents=path.join(app,'Contents');
const resources=path.join(contents,'Resources');
const dir=path.join(resources,'BuzzConnection');
fs.mkdirSync(dir);
for(const name of ['OpenCC.BuzzBridge','BuzzConnection.mjs'])
    fs.copyFileSync(path.join(inputs,name),path.join(dir,name),fs.constants.COPYFILE_EXCL);
const bridge=path.join(dir,'OpenCC.BuzzBridge');
fs.chmodSync(bridge,0o755);
run('/usr/bin/codesign',['--force','--sign','-','--timestamp=none',bridge]);
const bridgeSha256=sha(bridge);
fs.writeFileSync(path.join(dir,'BRIDGE.json'),JSON.stringify({schema:'OpenCC.BuzzBridgeAsset/1',bytes:fs.statSync(bridge).size,sha256:bridgeSha256})+'\n');
const layoutFile=path.join(resources,'installer-layout.json');
const layout=JSON.parse(fs.readFileSync(layoutFile,'utf8'));
layout.buzzConnection='Resources/BuzzConnection/BuzzConnection.mjs';
fs.writeFileSync(layoutFile,JSON.stringify(layout,null,2)+'\n');
const native=path.join(contents,'MacOS/OpenCCPluginInstaller');
run('/usr/bin/xcrun',['clang','-fobjc-arc','-O2','-arch','arm64','-mmacosx-version-min=15.0',
    path.join(inputs,'Installer.m'),'-framework','Cocoa','-o',native]);
run('/usr/bin/codesign',['--force','--sign','-','--timestamp=none',app]);
run('/usr/bin/codesign',['--verify','--deep','--strict',app]);
assert(JSON.parse(run(native,['--self-check'])).layoutResolved);
run('/usr/bin/ditto',['-c','-k','--keepParent','--norsrc','--noextattr',app,archive]);
const names=run('/usr/bin/unzip',['-Z1',archive]).split('\n').filter(Boolean);
assert.deepEqual([...new Set(names.map(n=>n.split('/')[0]))],['OpenCC.app']);
assert(!names.some(name=>/(^|\/)(Buzz(?:\.app)?|PyQt6|site-packages|SubtitleEdit(?:\.gz)?|AutoSubs\.app|Python\.framework)(\/|$)/i.test(name)));
const receipt={schema:'OpenCC.MacPluginOnlyBuzzConnectionCandidate/1',parentSha256:sha(baseArchive),
    bytes:fs.statSync(archive).size,sha256:sha(archive),bridgeSha256,archiveEntries:names.length,
    strictDeepSignatureVerified:true,selfCheckPassed:true,hostWindowRoundTripVerified:false};
fs.writeFileSync(path.join(output,'MACOS-BUZZ-CONNECTION-CANDIDATE.json'),JSON.stringify(receipt,null,2)+'\n');
console.log(JSON.stringify(receipt));

