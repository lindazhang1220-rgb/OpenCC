import fs from 'node:fs';
import path from 'node:path';
import { createHash } from 'node:crypto';
import { execFileSync, spawnSync } from 'node:child_process';
import { installStockBuzz, restoreStockBuzz, stockBuzzCache } from './StockBuzzPlugin.mjs';

const recordName = 'owner.json';
const executable = 'Contents/MacOS/OpenCC';
const runtimeSchema = 'OpenCC.MacStockBuzzRuntime/1';
const ownershipSchema = 'OpenCC.MacStockBuzzOwnership/1';
const lstat = file => fs.lstatSync(file, {throwIfNoEntry:false});
const hash = file => createHash('sha256').update(fs.readFileSync(file)).digest('hex');
const read = file => JSON.parse(fs.readFileSync(file, 'utf8'));
const signed = app => execFileSync('/usr/bin/codesign', ['--verify', '--deep', '--strict', app], {timeout:30000,stdio:'pipe'});
const require = (condition, message) => { if (!condition) throw Error(message); };

function relative(value) {
    require(typeof value === 'string' && !value.includes('\\') &&
        value.split('/').every(part => part && part !== '.' && part !== '..'), 'Invalid Buzz runtime member.');
    return value;
}

function verified(file, row) {
    const item = lstat(file);
    require(item?.isFile() && fs.realpathSync(file) === file &&
        item.size === row.bytes && item.mode % 512 === row.mode && hash(file) === row.sha256,
        'The OpenCC Buzz runtime member changed: ' + path.basename(file));
}

function members(folder, base = folder) {
    return fs.readdirSync(folder, {withFileTypes:true}).flatMap(entry => {
        const item = path.join(folder, entry.name);
        if (entry.isDirectory()) return members(item, base);
        require(entry.isFile(), 'Preserve the unexpected runtime member: ' + item);
        return [path.relative(base, item)];
    }).sort();
}

function compare(folder, files) {
    const listed = members(folder).filter(name => name !== recordName);
    const expected = files.map(row => 'OpenCC.app/' + row.path).sort();
    require(listed.length === expected.length && listed.every((name,index) => name === expected[index]),
        'The owned Buzz runtime membership changed.');
    for (const row of files) verified(path.join(folder, 'OpenCC.app', relative(row.path)), row);
}

export function stockRuntime({resourceRoot, product, cache = stockBuzzCache()}) {
    const destination = path.join(product, 'BuzzNative');
    const bundle = path.join(destination, 'OpenCC.app');
    const support = path.join(resourceRoot, 'BuzzConnection');
    const manifestPath = path.join(support, 'NativeRuntime.json');

    function inputs() {
        const manifest = read(manifestPath);
        require(manifest.schema === runtimeSchema && Array.isArray(manifest.files) &&
            /^[a-f\d]{64}$/.test(manifest.pluginSha256), 'Invalid packaged Buzz runtime.');
        const ui = manifest.files.find(row => row.path === executable);
        require(ui, 'The packaged Buzz window is missing.');
        return {manifest, asset:{cache,bundle,plugin:path.join(support,'plugin.py'),
            pluginSha256:manifest.pluginSha256,uiSha256:ui.sha256}};
    }

    function owned() {
        const folder = lstat(destination);
        if (!folder) return null;
        require(folder.isDirectory() && fs.realpathSync(destination) === destination, 'Preserve the existing OpenCC Buzz runtime.');
        const marker = path.join(destination, recordName);
        const markerInfo = lstat(marker);
        require(markerInfo?.isFile() && markerInfo.size <= 1024*1024, 'OpenCC Buzz runtime ownership unavailable.');
        const record = read(marker);
        require(record.schema === ownershipSchema && record.destination === destination && Array.isArray(record.files) &&
            /^[a-f\d]{64}$/.test(record.pluginSha256), 'OpenCC Buzz runtime ownership differs.');
        return record;
    }

    function assertIdle() {
        const names = execFileSync('/bin/ps', ['-Ac', '-o', 'comm='], {encoding:'utf8'});
        require(!names.split('\n').some(name => name.trim().toLowerCase() === 'buzz'),
            'Save your work and close Buzz before continuing.');
        const privateExecutables = [executable, 'Contents/Resources/Engine/Contents/MacOS/opencc-se-worker',
            'Contents/Resources/TaskHost/TaskHostRunner'].map(name => path.join(bundle, name)).filter(file => lstat(file)?.isFile());
        if (!privateExecutables.length) return;
        const active = spawnSync('/usr/sbin/lsof', ['-t', ...privateExecutables], {encoding:'utf8', timeout:10000});
        require(active.status === 1 && !active.stdout.trim(), 'Close the OpenCC session opened from Buzz before continuing.');
    }

    function install() {
        assertIdle();
        const {manifest,asset} = inputs();
        const prior = owned();
        if (prior) {
            compare(destination, prior.files);
            signed(bundle);
            if (prior.runtimeManifestSha256 === hash(manifestPath)) return installStockBuzz(asset);
        }
        fs.mkdirSync(product,{recursive:true,mode:0o700});
        require(fs.realpathSync(product) === product, 'OpenCC application support is redirected.');
        const stage = fs.mkdtempSync(path.join(product,'.buzz-native-'));
        let published = false;
        try {
            for (const row of manifest.files) {
                const input = path.join(resourceRoot, relative(row.source));
                verified(input,row);
                const output = path.join(stage,'OpenCC.app',relative(row.path));
                fs.mkdirSync(path.dirname(output),{recursive:true});
                fs.copyFileSync(input,output,fs.constants.COPYFILE_EXCL);
                fs.chmodSync(output,row.mode);
            }
            compare(stage,manifest.files);
            signed(path.join(stage,'OpenCC.app'));
            fs.writeFileSync(path.join(stage,recordName), JSON.stringify({
                schema:ownershipSchema, destination, files:manifest.files, pluginSha256:manifest.pluginSha256,
                runtimeManifestSha256:hash(manifestPath)
            }),{flag:'wx',mode:0o600});
            if (prior) {
                // Only retire the verified old connection after the new runtime is fully staged.
                require(owned()?.runtimeManifestSha256 === prior.runtimeManifestSha256, 'The Buzz connection changed. Scan again.');
                restore();
            }
            require(!owned(), 'Another installer added the Buzz runtime.');
            fs.renameSync(stage,destination);
            published = true;
            return installStockBuzz(asset);
        } catch (error) {
            if (published) {
                // If the loader is occupied, retain a verified recovery record for the runtime.
                throw Error('Buzz plugin setup needs attention. Use Repair or Uninstall. ' + error.message);
            }
            throw error;
        } finally {
            if (!published && lstat(stage)?.isDirectory() && fs.realpathSync(stage) === stage)
                fs.rmSync(stage,{recursive:true});
        }
    }

    function restore() {
        assertIdle();
        const record = owned();
        if (!record) return 'not-installed';
        compare(destination,record.files);
        restoreStockBuzz({cache,bundle,pluginSha256:record.pluginSha256});
        const retired = fs.mkdtempSync(path.join(product,'.buzz-native-removed-'));
        const privateCopy = path.join(retired,'owned');
        fs.renameSync(destination,privateCopy);
        fs.rmSync(privateCopy,{recursive:true});
        fs.rmdirSync(retired);
        return 'restored';
    }
    function needsUpdate() {
        const record = owned();
        return !!record && record.runtimeManifestSha256 !== hash(manifestPath);
    }
    return {installed:() => !!owned(), needsUpdate, install, restore};
}

