import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { homedir } from 'node:os';
import { fileURLToPath } from 'node:url';
import { inventory, verifyInventory, fileHash, relativeFile } from './BundleFiles.mjs';

const resources = fileURLToPath(new URL('./native-macos/', import.meta.url));
const run = (program, args) => execFileSync(program, args, {
    encoding: 'utf8', maxBuffer: 1024 * 1024, timeout: 120000,
});
const signature = app => run('/usr/bin/codesign', ['--verify', '--deep', '--strict', app]);
const sign = file => run('/usr/bin/codesign', ['--force', '--sign', '-', '--timestamp=none', file]);
const readJson = file => JSON.parse(fs.readFileSync(file, 'utf8'));
const uuid = /^[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}$/;

function stopped(bundle, executable) {
    const commands = run('/bin/ps', ['-axo', 'comm=']).split('\n').map(line => line.trim());
    if (commands.some(command => command.endsWith('/Contents/MacOS/' + executable))) {
        throw new Error('Close ' + path.basename(bundle, '.app') + ' before changing its OpenCC integration.');
    }
}

function realDirectory(directory) {
    if (!fs.lstatSync(directory).isDirectory() || fs.realpathSync(directory) !== directory) {
        throw new Error('The host or its recovery folder is not an owned directory.');
    }
    return directory;
}

function inode(directory) {
    realDirectory(directory);
    return String(fs.lstatSync(directory, { bigint: true }).ino);
}

function swap(bundle, backup, before, after, lock) {
    run(path.join(resources, 'swap-host'), [
        lock, path.join(bundle, 'Contents'), path.join(backup, 'Contents'), before, after,
    ]);
}

function hostConfig(host, selected) {
    const pins = readJson(path.join(resources, 'hosts.json'))[host];
    const allowed = ['/Applications', path.join(homedir(), 'Applications')]
        .map(folder => path.join(folder, host + '.app'));
    if (!pins || !allowed.includes(selected)) throw new Error('Select an installed ' + host + ' application.');
    realDirectory(selected);
    const plist = relativeFile(selected, 'Contents/Info.plist');
    for (const [key, value] of Object.entries({
        CFBundleIdentifier: pins.id,
        CFBundleShortVersionString: pins.version,
        CFBundleExecutable: pins.executable,
    })) {
        if (run('/usr/libexec/PlistBuddy', ['-c', 'Print :' + key, plist]).trim() !== value) {
            throw new Error('OpenCC does not support this host build.');
        }
    }
    return pins;
}

function stageBundle(bundle, host, config, backup) {
    signature(bundle);
    const original = inventory(bundle);
    run('/usr/bin/ditto', [bundle, backup]);
    verifyInventory(backup, original);
    for (const [relative, check] of Object.entries(config.files)) {
        const source = relativeFile(resources, path.posix.join(host, relative));
        const destination = path.join(backup, relative);
        if (fileHash(source) !== check.patched || fs.lstatSync(destination).isSymbolicLink() ||
            fs.realpathSync(destination) !== destination || fileHash(destination) !== check.original) {
            throw new Error('The installed host or the bundled OpenCC component changed.');
        }
        fs.copyFileSync(source, destination);
        fs.chmodSync(destination, fs.statSync(path.join(bundle, relative)).mode & 0o777);
        if (relative.endsWith('.dylib')) sign(destination);
    }
    sign(backup);
    signature(backup);
    const patched = inventory(backup);
    const prior = new Map(original.map(row => [row.path, row]));
    const allowed = new Set([...Object.keys(config.files), 'Contents/MacOS/' + config.executable,
        'Contents/_CodeSignature/CodeResources']);
    for (const item of patched) {
        if (!allowed.has(item.path) && JSON.stringify(item) !== JSON.stringify(prior.get(item.path))) {
            throw new Error('Staging changed an unrelated host resource.');
        }
        prior.delete(item.path);
    }
    if (prior.size) throw new Error('Staging removed host resources.');
    return { original, patched };
}

function verifyState(state, bundle, backup) {
    if (state.schema !== 'OpenCC.MacFileHost/1' || state.selected !== bundle ||
        !Array.isArray(state.original) || !Array.isArray(state.patched)) {
        throw new Error('The OpenCC recovery record belongs to a different host.');
    }
    const current = inode(path.join(bundle, 'Contents'));
    const other = inode(path.join(backup, 'Contents'));
    if (current === state.originalInode && other === state.patchedInode) return false;
    if (current === state.patchedInode && other === state.originalInode) return true;
    throw new Error('The host changed after installation. Preserve its OpenCC recovery copy.');
}

export function updateHost(request) {
    const { host, selectedApp: bundle, action } = request;
    const config = hostConfig(host, bundle);
    const payload = crypto.createHash('sha256').update(JSON.stringify(config.files)).digest('hex');
    const expectedRecords = path.join(homedir(), 'Library/Application Support/org.openstems.opencc/Installer');
    if (request.recordRoot !== expectedRecords) throw new Error('Invalid host recovery directory.');
    const records = path.join(expectedRecords, 'FileHosts');
    const name = crypto.createHash('sha256').update(bundle).digest('hex');
    const journal = path.join(records, name + '.json');
    const record = fs.lstatSync(journal, { throwIfNoEntry: false });
    let state, backup, installed = false;
    if (record) {
        realDirectory(records);
        if (!record.isFile() || record.uid !== process.getuid() || record.size > 8 * 1024 * 1024) {
            throw new Error('Invalid OpenCC recovery record.');
        }
        state = readJson(journal);
        if (!uuid.test(state.token)) throw new Error('Invalid OpenCC recovery slot.');
        const container = realDirectory(path.join(path.dirname(bundle), '.opencc-file-host-' + state.token));
        backup = realDirectory(path.join(container, path.basename(bundle)));
        installed = verifyState(state, bundle, backup);
        if (action === 'probe') {
            const files = installed ? state.patched : state.original;
            for (const relative of Object.keys(config.files)) {
                const wanted = files.find(file => file.path === relative);
                if (!wanted || fileHash(relativeFile(bundle, relative)) !== wanted.sha256) {
                    throw new Error('The installed host changed. Recover the original before adding OpenCC.');
                }
            }
            return { installed, current: installed && state.payload === payload };
        }
    } else {
        for (const [relative, pin] of Object.entries(config.files)) {
            if (fileHash(relativeFile(bundle, relative)) !== pin.original) {
                throw new Error('OpenCC does not support this host build.');
            }
        }
        if (action === 'probe') return { installed: false, current: false };
        if (action === 'restore') return false;
    }

    stopped(bundle, config.executable);
    let retired;
    if (state && action !== 'restore' && state.payload !== payload) {
        if (installed) updateHost({ ...request, action: 'restore' });
        verifyInventory(bundle, state.original);
        verifyInventory(backup, state.patched);
        retired = backup;
        state = undefined;
        installed = false;
    }
    if (!state) {
        fs.mkdirSync(records, { recursive: true, mode: 0o700 });
        realDirectory(records);
        const token = crypto.randomUUID();
        const container = path.join(path.dirname(bundle), '.opencc-file-host-' + token);
        fs.mkdirSync(container, { mode: 0o700 });
        backup = path.join(container, path.basename(bundle));
        let files;
        try { files = stageBundle(bundle, host, config, backup); }
        catch (error) {
            fs.rmSync(container, { recursive: true, force: true });
            throw error;
        }
        state = {
            schema: 'OpenCC.MacFileHost/1', token, selected: bundle, payload, ...files,
            originalInode: inode(path.join(bundle, 'Contents')),
            patchedInode: inode(path.join(backup, 'Contents')),
        };
        const temporary = journal + '.' + token;
        fs.writeFileSync(temporary, JSON.stringify(state), { mode: 0o600, flag: 'wx' });
        if (retired) {
            // Both journals describe the same pristine original. Switch only after the new slot is complete.
            fs.renameSync(temporary, journal);
            fs.rmSync(retired, { recursive: true });
            const container = path.dirname(retired);
            if (!fs.readdirSync(container).length) fs.rmdirSync(container);
        } else {
            try { fs.linkSync(temporary, journal); }
            finally { fs.unlinkSync(temporary); }
        }
    }

    const wanted = action !== 'restore';
    const current = installed ? state.patched : state.original;
    const saved = installed ? state.original : state.patched;
    verifyInventory(bundle, current);
    verifyInventory(backup, saved);
    const originalBundle = installed ? backup : bundle;
    const patchedBundle = installed ? bundle : backup;
    for (const relative of Object.keys(config.files)) {
        const mode = fs.statSync(relativeFile(originalBundle, relative)).mode & 0o777;
        const file = relativeFile(patchedBundle, relative);
        if ((fs.statSync(file).mode & 0o777) !== mode) fs.chmodSync(file, mode);
    }
    signature(bundle);
    signature(backup);
    if (installed === wanted) return installed;

    const before = installed ? state.patchedInode : state.originalInode;
    const after = installed ? state.originalInode : state.patchedInode;
    const lock = path.join(records, name + '.lock');
    stopped(bundle, config.executable);
    swap(bundle, backup, before, after, lock);
    try {
        verifyInventory(bundle, saved);
        signature(bundle);
    } catch (error) {
        swap(bundle, backup, after, before, lock);
        throw error;
    }
    return wanted;
}
