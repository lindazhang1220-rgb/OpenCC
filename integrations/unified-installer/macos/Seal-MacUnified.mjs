import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {execFileSync} from 'node:child_process';
import {installSetupIcon} from './Install-MacSetupIcon.mjs';

const [baseline, repository, patchTools, output]=process.argv.slice(2).map(value=>fs.realpathSync(value));
assert(process.platform==='darwin' && process.arch==='arm64');
const app=path.join(output,'OpenCC.app');
const archive=path.join(output,'OpenCC-1.0.0-macOS-arm64.zip');
assert(!fs.existsSync(app)&&!fs.existsSync(archive),'Preserve existing output');
const run=(tool,args)=>execFileSync(tool,args,{encoding:'utf8',maxBuffer:4*1024**2,timeout:280000});
const read=file=>JSON.parse(fs.readFileSync(file,'utf8'));
const write=(file,value)=>fs.writeFileSync(file,JSON.stringify(value,null,2)+'\n');
const sha=file=>createHash('sha256').update(fs.readFileSync(file)).digest('hex');
run('/usr/bin/codesign',['--verify','--deep','--strict',baseline]);
run('/bin/cp',['-cRp',baseline,app]);
const contents=path.join(app,'Contents');
const resources=path.join(contents,'Resources');
fs.copyFileSync(path.join(repository,'integrations/unified-installer/setup-locales.json'),path.join(resources,'setup-locales.json'));
const se=path.join(resources,'SE');
fs.rmSync(path.join(resources,'Buzz'),{recursive:true,force:true});
for(const version of ['5.1','5.2','5.3','5.4','5.5'])
  fs.rmSync(path.join(se,'hosts',version,'SubtitleEdit.gz'),{force:true});
const source=path.join(repository,'macos/se-backend/Resources/SE');
for(const name of ['Assemble.mjs','HOSTS.json','PatchInstalledHost.mjs','PluginTransaction.mjs'])
  fs.copyFileSync(path.join(source,name),path.join(se,name));
const manifest=read(path.join(patchTools,'manifest.json'));
assert.equal(manifest.schema,'OpenCC.SE.MacPatchTools/1');
fs.mkdirSync(path.join(se,'patcher'));
for(const entry of [manifest.patcher,manifest.bootstrap]){
  const name=path.basename(entry.path);
  assert.equal(entry.path,'patcher/'+name);
  const sourceFile=path.join(patchTools,name);
  assert.equal(fs.statSync(sourceFile).size,entry.bytes);
  assert.equal(sha(sourceFile),entry.sha256);
  fs.copyFileSync(sourceFile,path.join(se,entry.path),fs.constants.COPYFILE_EXCL);
}
write(path.join(se,'patcher','manifest.json'),manifest);
const patcher=path.join(se,manifest.patcher.path);
fs.chmodSync(patcher,0o755);
run('/usr/bin/codesign',['--force','--sign','-','--timestamp=none',patcher]);
manifest.patcher.bytes=fs.statSync(patcher).size;
manifest.patcher.sha256=sha(patcher);
write(path.join(se,'patcher','manifest.json'),manifest);
const layoutFile=path.join(resources,'installer-layout.json');
const layout=read(layoutFile);
delete layout.buzzBackend;
write(layoutFile,layout);
const native=path.join(contents,'MacOS/OpenCCPluginInstaller');
installSetupIcon(contents,path.join(repository,'macos/shared/ui/src-tauri/icons/icon.png'));
run('/usr/bin/xcrun',['clang','-fobjc-arc','-O2','-arch','arm64','-mmacosx-version-min=15.0',
  path.join(repository,'integrations/unified-installer/macos/Installer.m'),'-framework','Cocoa','-o',native]);
run('/usr/bin/codesign',['--force','--sign','-','--timestamp=none',app]);
run('/usr/bin/codesign',['--verify','--deep','--strict',app]);
const selfCheck=JSON.parse(run(native,['--self-check']));
assert(selfCheck.layoutResolved);
run('/usr/bin/ditto',['-c','-k','--keepParent','--norsrc','--noextattr',app,archive]);
const entries=run('/usr/bin/unzip',['-Z1',archive]).split('\n').filter(Boolean);
assert.deepEqual([...new Set(entries.map(name=>name.split('/')[0]))],['OpenCC.app']);
assert(!entries.some(name=>/(^|\/)(Buzz|PyQt6|site-packages|SubtitleEdit(?:\.gz)?|AutoSubs\.app|Python\.framework)(\/|$)/i.test(name)),
  'A host payload was found in the archive');
console.log(JSON.stringify({archive,bytes:fs.statSync(archive).size,sha256:sha(archive),
  selfCheck,archiveEntries:entries.length,browserLaunchVerified:false,hostTransactionVerified:false},null,2));

