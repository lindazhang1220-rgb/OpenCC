import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import net from 'node:net';
import { createHash, randomBytes } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { stockRuntime } from './MacBuzzRuntime.mjs';

const contents = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const resources = path.join(contents, 'Resources');
const home = fs.realpathSync(os.homedir());
const product = path.join(home, 'Library/Application Support/org.openstems.opencc');
const destination = path.join(product, 'BuzzConnection');
const native = stockRuntime({resourceRoot:resources, product});
const recordName = 'owner.json';
const manifestSchema = 'OpenCC.BuzzMacConnection/1';
const bridgeName = 'OpenCC.BuzzBridge';
const launcherName = 'OpenCC Connection.command';
const supported = new Set(['1.4.3', '1.4.4', '1.4.5']);
const sha = p => createHash('sha256').update(fs.readFileSync(p)).digest('hex');
const read = p => JSON.parse(fs.readFileSync(p, 'utf8'));
const plist = (p, key) => execFileSync('/usr/libexec/PlistBuddy', ['-c', 'Print :' + key, p], { encoding: 'utf8', timeout: 5000 }).trim();

function host(selected, includeUnsupported = false) {
    if (typeof selected !== 'string' || !path.isAbsolute(selected)) return null;
    const app = fs.realpathSync(selected);
    if (!['/Applications', path.join(home, 'Applications')].some(root => app.startsWith(root + '/'))) return null;
    const info = path.join(app, 'Contents/Info.plist');
    if (!/^buzz$/i.test(plist(info, 'CFBundleName'))) return null;
    const version = plist(info, 'CFBundleShortVersionString');
    if (!supported.has(version) && !includeUnsupported) return null;
    const executable = plist(info, 'CFBundleExecutable');
    if (!executable || path.basename(executable) !== executable) return null;
    const bin = path.join(app, 'Contents/MacOS', executable);
    const stat = fs.lstatSync(bin, { bigint: true });
    if (!stat.isFile()) return null;
    const displayVersion = version && version.length <= 80 && !/[\u0000-\u001f\u007f]/.test(version) ? version : 'Unknown version';
    return { path: app, version: displayVersion, identity: String(stat.dev) + ':' + String(stat.ino) };
}

function ownRoot() {
    const p = fs.lstatSync(destination, { throwIfNoEntry: false });
    if (!p) return null;
    if (!p.isDirectory() || fs.realpathSync(destination) !== destination) throw Error('Preserve the existing connection folder.');
    const record = read(path.join(destination, recordName));
    if (record.schema !== manifestSchema || record.root !== destination || !Array.isArray(record.files)) throw Error('Connection ownership could not be verified.');
    return record;
}

function safeRelative(value) {
    if (typeof value !== 'string' || value.includes('\\') || value.split('/').some(p => !p || p === '.' || p === '..')) throw Error('Invalid connection file path.');
    return value;
}

function members(folder, base = folder) {
    return fs.readdirSync(folder, { withFileTypes: true }).flatMap(entry => {
        const item = path.join(folder, entry.name);
        if (entry.isDirectory()) return members(item, base);
        if (!entry.isFile()) throw Error('Preserve the unexpected connection entry: ' + item);
        return [path.relative(base, item)];
    });
}

function verifyOwned(record) {
    const actual = members(destination).filter(name => name !== recordName).sort();
    const expected = record.files.map(entry => safeRelative(entry.path)).sort();
    if (actual.length !== expected.length || actual.some((name, i) => name !== expected[i])) throw Error('Installed connection files changed.');
    for (const entry of record.files)
        if (sha(path.join(destination, entry.path)) !== entry.sha256) throw Error('Installed connection file changed: ' + entry.path);
}

function noActiveConnection() {
    const processNames = execFileSync('/bin/ps', ['-A', '-o', 'comm='], { encoding: 'utf8' });
    if (processNames.split('\n').some(name => name.trim() === bridgeName || name.trim().endsWith('/' + bridgeName)))
        throw Error('Close the OpenCC Buzz connection before changing it.');
}

function copyVerified(source, stage, relative, bytes, digest) {
    const result = path.join(stage, safeRelative(relative));
    if (fs.statSync(source).size !== bytes || sha(source) !== digest) throw Error('OpenCC package input differs: ' + relative);
    fs.mkdirSync(path.dirname(result), { recursive: true });
    fs.copyFileSync(source, result, fs.constants.COPYFILE_EXCL);
    return result;
}

async function freePort() {
    const server = net.createServer();
    return await new Promise((resolve, reject) => {
        server.once('error', reject);
        server.listen(0, '127.0.0.1', () => {
            const { port } = server.address();
            server.close(error => error ? reject(error) : resolve(port));
        });
    });
}

async function install(selected) {
    const installedHost = host(selected);
    if (!installedHost) throw Error('Install a supported Buzz release, then click Rescan.');
    if (ownRoot()) return { status: 'already-installed' };
    fs.mkdirSync(product, { recursive: true, mode: 0o700 });
    if (fs.realpathSync(product) !== product) throw Error('Choose your local OpenCC application support directory.');
    const stage = fs.mkdtempSync(path.join(product, '.buzz-stage-'));
    try {
        const layout = read(path.join(resources, 'installer-layout.json'));
        const manifest = read(path.join(contents, safeRelative(layout.sharedManifest)));
        for (const entry of manifest.files.filter(item => item.path.startsWith('TaskHost/')))
            copyVerified(path.join(contents, safeRelative(layout.sharedRoot), safeRelative(entry.path)), stage, entry.path, entry.bytes, entry.sha256);
        const engine = read(path.join(resources, 'SE/engine-input.json'));
        for (const entry of engine.files)
            copyVerified(path.join(contents, safeRelative(layout.engineRoot), safeRelative(entry.path)), stage, 'Engine/' + entry.path, entry.bytes, entry.sha256);
        const binding = read(path.join(resources, 'BuzzConnection/BRIDGE.json'));
        if (binding.schema !== 'OpenCC.BuzzBridgeAsset/1') throw Error('Invalid packaged bridge manifest.');
        const executable = copyVerified(path.join(resources, 'BuzzConnection', bridgeName), stage, bridgeName, binding.bytes, binding.sha256);
        const runner = path.join(stage, 'TaskHost/TaskHostRunner');
        const worker = path.join(stage, 'Engine/Contents/MacOS/opencc-se-worker');
        for (const executableFile of [executable, runner, worker]) fs.chmodSync(executableFile, 0o700);
        const settingsFile = path.join(product, 'settings.json');
        const existing = fs.existsSync(settingsFile) ? read(settingsFile).modelCacheDirectory : null;
        const cache = typeof existing === 'string' && path.isAbsolute(existing) ? existing : path.join(product, 'Models');
        fs.mkdirSync(cache, { recursive: true, mode: 0o700 });
        const prepared = JSON.parse(execFileSync(runner, ['--prepare-resources', path.join(stage, 'Engine/Contents/Resources'), stage],
            { encoding: 'utf8', timeout: 90000 }));
        const catalogue = prepared.resourceDirectory;
        if (typeof catalogue !== 'string' || !catalogue.startsWith(stage + '/resources-expanded/')) throw Error('OpenCC package resources did not prepare.');
        fs.writeFileSync(path.join(stage, 'connection.json'), JSON.stringify({
            schema: 'OpenCC.BuzzLoopback/1', port: await freePort(), accessToken: randomBytes(32).toString('hex'),
            runner: path.join(destination, 'TaskHost/TaskHostRunner'), runnerSha256: sha(runner),
            worker: path.join(destination, 'Engine/Contents/MacOS/opencc-se-worker'), workerSha256: sha(worker),
            resourceDirectory: path.join(destination, path.relative(stage, catalogue)), catalogueSha256: sha(path.join(catalogue, 'distribution.json')),
            cacheDirectory: cache, modelId: 'large-v3-turbo', backend: 'metal', device: 0, sourceLanguage: 'auto', translationModelId: 'hy1.8b'
        }) + '\n', { flag: 'wx', mode: 0o600 });
        fs.writeFileSync(path.join(stage, launcherName),
            '#!/bin/sh\nset -eu\nroot="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)"\nexec "$root/OpenCC.BuzzBridge" --connect "$root/connection.json"\n',
            { flag: 'wx', mode: 0o700 });
        const files = members(stage).map(relative => ({ path: relative, sha256: sha(path.join(stage, relative)) }));
        fs.writeFileSync(path.join(stage, recordName), JSON.stringify({ schema: manifestSchema, root: destination, files }) + '\n',
            { flag: 'wx', mode: 0o600 });
        if (ownRoot()) throw Error('Another setup completed the Buzz connection.');
        fs.renameSync(stage, destination);
        return { status: 'installed' };
    } finally {
        if (fs.existsSync(stage)) fs.rmSync(stage, { recursive: true });
    }
}

export async function run(request) {
    if (request.action === 'probe') {
        const legacyInstalled = !!ownRoot();
        const stockInstalled = native.installed();
        const nativeNeedsUpdate = stockInstalled && native.needsUpdate();
        const candidates = Array.isArray(request.candidates) ? request.candidates : [];
        const found = candidates.slice(0, 32).map(candidate => {
            try { return host(candidate, true); } catch { return null; }
        }).filter(Boolean);
        const candidate = found.find(app => supported.has(app.version));
        return {
            status: stockInstalled || legacyInstalled ? 'installed' : 'not-installed',
            candidate,
            nativeInstallAvailable: candidate?.version === '1.4.5' && (!stockInstalled || nativeNeedsUpdate),
            nativeNeedsUpdate,
            nativeInstalled: stockInstalled,
            unsupportedVersion: candidate ? undefined : found[0]?.version,
            launcher: stockInstalled ? candidate?.version === '1.4.5' ? candidate.path : null
                : legacyInstalled ? path.join(destination, launcherName) : null,
        };
    }
    if (request.action === 'install') {
        const current = host(request.selectedApp);
        if (!current || current.identity !== request.identity || current.version !== request.version)
            throw Error('The installed Buzz application changed. Click Rescan.');
        return current.version === '1.4.5' ? {status:native.install()} : await install(request.selectedApp);
    }
    if (!['repair','restore'].includes(request.action)) throw Error('Unknown OpenCC action.');
    const record = ownRoot();
    const stock = native.installed();
    if (!record && !stock) return { status: 'not-installed' };
    if (record) {
        noActiveConnection();
        verifyOwned(record);
    }
    if (request.action === 'repair') {
        if (stock) native.install();
        return {status:'verified'};
    }
    if (stock) native.restore();
    if (!record) return {status:'restored'};
    const retired = fs.mkdtempSync(path.join(product, '.buzz-removal-'));
    try {
        fs.renameSync(destination, path.join(retired, 'owned'));
        fs.rmSync(path.join(retired, 'owned'), { recursive: true });
        return { status: 'restored' };
    } finally {
        if (fs.readdirSync(retired).length === 0) fs.rmdirSync(retired);
    }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
    let outcome;
    try {
        let content = '';
        for await (const chunk of process.stdin) {
            content += chunk.toString('utf8');
            if (Buffer.byteLength(content) > 65536) throw Error('OpenCC setup request is too large.');
        }
        const request = JSON.parse(content);
        if (request.schema !== 'OpenCC.MacInstallerRequest/1' || request.protocolVersion !== 1) throw Error('Invalid OpenCC setup request.');
        const data = await run(request);
        outcome = { ok: true, status: data.status, data };
    } catch (error) {
        outcome = { ok: false, status: 'refused', error: error.message };
    }
    console.log(JSON.stringify({ schema: 'OpenCC.MacInstallerResult/1', protocolVersion: 1, ...outcome }));
    if (!outcome.ok) process.exitCode = 1;
}

