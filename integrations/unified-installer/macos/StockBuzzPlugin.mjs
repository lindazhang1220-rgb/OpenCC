import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { createHash } from 'node:crypto';

const id = 'org.openstems.opencc';
const owner = 'opencc-owner.json';
const config = 'opencc-install.json';
const entry = 'plugin.py';
const ownershipSchema = 'OpenCC.StockBuzzOwnership/1';
const guiRelative = 'Contents/MacOS/OpenCC';
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const fileSha = file => sha(fs.readFileSync(file));
const stat = file => fs.lstatSync(file, {throwIfNoEntry:false});
const digest = /^[a-f\d]{64}$/;
export const stockBuzzCache = () => path.join(fs.realpathSync(os.homedir()), 'Library/Caches/Buzz');

function pluginDirectory(cache) {
    assert(path.isAbsolute(cache) && path.normalize(cache) === cache, 'Invalid Buzz cache location.');
    return path.join(cache, 'plugins', id);
}

function assertDirectory(directory) {
    const item = stat(directory);
    assert(item?.isDirectory() && fs.realpathSync(directory) === directory, 'A directory is redirected: ' + directory);
}

function ensureDirectory(directory) {
    if (stat(directory)) return assertDirectory(directory);
    ensureDirectory(path.dirname(directory));
    try { fs.mkdirSync(directory, {mode:0o700}); }
    catch (error) { if (error.code !== 'EEXIST') throw error; }
    assertDirectory(directory);
}

function readOwned(directory, bundle, pluginSha256) {
    if (!stat(directory)) return null;
    assertDirectory(directory);
    const marker = path.join(directory, owner);
    const metadata = stat(marker);
    assert(metadata?.isFile() && metadata.size <= 8192, 'Preserve the existing Buzz plugin folder.');
    const record = JSON.parse(fs.readFileSync(marker, 'utf8'));
    assert(record.schema === ownershipSchema && record.bundle === bundle &&
        record.pluginSha256 === pluginSha256 && digest.test(record.configSha256), 'Buzz plugin ownership differs.');
    for (const [name, hash] of [[entry, record.pluginSha256], [config, record.configSha256]]) {
        const file = path.join(directory, name);
        const item = stat(file);
        assert(!item || item.isFile() && fileSha(file) === hash, 'Preserve the changed Buzz plugin file: ' + file);
    }
    return record;
}

export function installStockBuzz({cache, bundle, plugin, pluginSha256, uiSha256}) {
    assert(digest.test(pluginSha256) && digest.test(uiSha256) && fileSha(plugin) === pluginSha256,
        'The OpenCC Buzz package input failed verification.');
    assert(path.isAbsolute(bundle) && path.extname(bundle) === '.app', 'Invalid OpenCC runtime bundle.');
    assertDirectory(bundle);
    const binary = path.join(bundle, guiRelative);
    assert(stat(binary)?.isFile() && fs.realpathSync(binary) === binary && fileSha(binary) === uiSha256,
        'The installed OpenCC window is incompatible with the Buzz plugin.');
    const bytes = Buffer.from(JSON.stringify({schema:'OpenCC.StockBuzzPluginInstall/1', binary, sha256:uiSha256}));
    const configSha256 = sha(bytes);
    const directory = pluginDirectory(cache);
    const prior = readOwned(directory, bundle, pluginSha256);
    if (prior) {
        assert(prior.configSha256 === configSha256, 'The installed OpenCC Buzz plugin binds a different window.');
        if (stat(path.join(directory, entry)) && stat(path.join(directory, config))) return 'already-installed';
    }
    ensureDirectory(path.dirname(directory));
    const stage = fs.mkdtempSync(path.join(cache, '.opencc-stock-buzz-'));
    const stageConfig = path.join(stage, config);
    const stageEntry = path.join(stage, entry);
    const stageOwner = path.join(stage, owner);
    let acquired = false;
    const linked = [];
    try {
        fs.copyFileSync(plugin, stageEntry, fs.constants.COPYFILE_EXCL);
        assert(fileSha(stageEntry) === pluginSha256, 'The staged Buzz plugin changed.');
        fs.writeFileSync(stageConfig, bytes, {flag:'wx',mode:0o600});
        fs.writeFileSync(stageOwner, JSON.stringify({
            schema:ownershipSchema, bundle, pluginSha256, configSha256
        }), {flag:'wx',mode:0o600});
        if (!prior) {
            fs.mkdirSync(directory, {mode:0o700}); // Fails if another installer acquires this directory.
            acquired = true;
        }
        for (const name of [owner, config, entry]) {
            const source = path.join(stage, name);
            const destination = path.join(directory, name);
            if (prior && stat(destination)) continue;
            fs.linkSync(source, destination); // No file replacement, including races after preflight.
            linked.push(destination);
        }
        return 'installed';
    } catch (error) {
        // Unlink only the hard links created by this attempt.
        for (const file of linked.reverse()) {
            const original = stat(path.join(stage, path.basename(file)));
            const actual = stat(file);
            if (original && actual?.ino === original.ino && actual.dev === original.dev) fs.unlinkSync(file);
        }
        if (acquired && fs.readdirSync(directory).length === 0) fs.rmdirSync(directory);
        throw error;
    } finally {
        for (const file of [stageEntry,stageConfig,stageOwner]) if (stat(file)) fs.unlinkSync(file);
        fs.rmdirSync(stage);
    }
}

export function restoreStockBuzz({cache, bundle, pluginSha256}) {
    assert(digest.test(pluginSha256), 'Invalid OpenCC plugin identity.');
    const directory = pluginDirectory(cache);
    if (!readOwned(directory, bundle, pluginSha256)) return 'not-installed';
    // Disable the loader entry before removing the record. Other Buzz plugins and user files remain.
    for (const name of [entry,config,owner]) {
        const file = path.join(directory, name);
        if (stat(file)) fs.unlinkSync(file);
    }
    const cacheFolder = path.join(directory, '__pycache__');
    if (stat(cacheFolder)?.isDirectory()) {
        const children = fs.readdirSync(cacheFolder,{withFileTypes:true});
        const generated = children.every(item => item.isFile() && /^plugin\.cpython-\d+(?:\.opt-\d+)?\.pyc$/.test(item.name));
        if (generated) {
            for (const item of children) fs.unlinkSync(path.join(cacheFolder,item.name));
            fs.rmdirSync(cacheFolder);
        }
    }
    if (fs.readdirSync(directory).length === 0) fs.rmdirSync(directory);
    return 'restored';
}

