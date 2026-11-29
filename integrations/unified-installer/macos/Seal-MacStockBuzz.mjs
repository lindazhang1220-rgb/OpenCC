import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const app = 'OpenCC.app';
const resources = 'Contents/Resources';
const buzz = 'BuzzConnection';
const uiMember = 'Contents/MacOS/OpenCC';
const worker = 'Engine/Contents/MacOS/opencc-se-worker';
const taskHost = 'Shared/TaskHost/TaskHostRunner';
const pluginFiles = ['BuzzConnection.mjs', 'MacBuzzRuntime.mjs', 'StockBuzzPlugin.mjs', 'plugin.py'];
const template = buzz + '/NativeTemplate';
const pins = {
    parent: 'd1aa53fb571a5206cb2fe0ac8639a79906461095a86f8101e28df8d62e253d21',
    parentBackend: 'be1107c02d6fe5f550fb86d9dda91fc3ea1924b828b90340ab3bbf5b129d74d4',
    ui: 'fb4536fd03d6aec780d77dd0c583a688ed7d51d01291a8bdbdca77fc40ea87c3',
    worker: '929a211564168816b59e1125092e411cb7b3e47ae958dc383905498f7b52a792',
    runner: '83f9c8db1ce4968895708430cc1cf22581d91e425830e50f9dbd07dd4f5db095',
    resources: '7e11db73753ba3e95994b0614761a25009287405caf7855f08bf1d9aadccb4c7',
    source: {
        'Installer.m': '016382ef06b0a75b29c8445a09edb849fd1afa36d9bd7a668923d79afbccae07',
        'BuzzConnection.mjs': 'c757e601e9b5b343ac903ca0afea6f22258abca6014c054becba4bb873e39e87',
        'MacBuzzRuntime.mjs': 'a77232907766e7138bb309c322b364777de194c3c01807cfef2cdea8ad77ef23',
        'StockBuzzPlugin.mjs': 'aad155e075e5aad6b0a8652fa3b5df92e94439b9beb3be355f27e46cb5fce3af',
        'plugin.py': '14144a843197f32c81c454c250305b797700ceaead6fedd21b5f04d37517394f',
    },
};

function run(executable, args, options = {}) {
    return execFileSync(executable, args, {
        timeout: 240_000,
        maxBuffer: 4 * 1024 * 1024,
        encoding: 'utf8',
        ...options,
    });
}

function relativePath(value) {
    assert(typeof value === 'string' && !value.includes('\\') && !value.includes(':'), 'Invalid member path');
    assert(value.split('/').every(part => part && part !== '.' && part !== '..'), 'Invalid member path');
    return value;
}

function identity(file) {
    const stat = fs.lstatSync(file);
    assert(stat.isFile(), 'Expected a regular file: ' + file);
    return {
        sha256: createHash('sha256').update(fs.readFileSync(file)).digest('hex'),
        bytes: stat.size,
        mode: stat.mode & 0o777,
    };
}

const read = file => JSON.parse(fs.readFileSync(file, 'utf8'));

export function runtimeCopies(shared, engine) {
    assert(Array.isArray(shared.taskHostFiles) && shared.taskHostFiles.length === 195, 'Expected the 1.0.0 TaskHost closure');
    assert(Array.isArray(engine.files) && engine.files.length === 3, 'Expected the 1.0.0 Mac engine closure');
    const paths = shared.taskHostFiles.map(row => {
        assert(relativePath(row.name) === path.posix.basename(row.name), 'Expected a TaskHost file name');
        return { source: 'Shared/TaskHost/' + row.name, path: resources + '/TaskHost/' + row.name, sha256: row.sha256 };
    });
    for (const row of engine.files) {
        const member = 'Engine/' + relativePath(row.path);
        paths.push({ source: member, path: resources + '/' + member, sha256: row.sha256, bytes: row.bytes });
    }
    assert(new Set(paths.map(row => row.path)).size === paths.length, 'Duplicate Buzz runtime paths');
    const expected = {
        [worker]: pins.worker,
        [taskHost]: pins.runner,
        'Engine/Contents/Resources/OpenCC/resources.zip': pins.resources,
    };
    for (const [source, digest] of Object.entries(expected)) {
        assert.equal(paths.find(row => row.source === source)?.sha256, digest, 'Unexpected runtime binding: ' + source);
    }
    return paths;
}

const verifyBundle = appPath => run('/usr/bin/codesign', ['--verify', '--deep', '--strict', appPath]);
const signBundle = (appPath, preserve = false) => run('/usr/bin/codesign', [
    '--force', '--sign', '-', '--timestamp=none',
    ...(preserve ? ['--preserve-metadata=identifier,entitlements,flags'] : []),
    appPath,
]);

function copyFile(source, dest) {
    fs.mkdirSync(path.dirname(dest), { recursive: true });
    fs.copyFileSync(source, dest, fs.constants.COPYFILE_EXCL | fs.constants.COPYFILE_FICLONE);
    fs.chmodSync(dest, fs.lstatSync(source).mode & 0o777);
}

function mountReadOnly(image, work, name, use) {
    const mount = path.join(work, name);
    fs.mkdirSync(mount);
    run('/usr/bin/hdiutil', ['attach', '-readonly', '-nobrowse', '-noautoopen', '-mountpoint', mount, image]);
    try {
        return use(mount);
    } finally {
        run('/usr/bin/hdiutil', ['detach', mount]);
    }
}

function setupRuntime(baseApp, work, gui, setup) {
    const resourceRoot = path.join(baseApp, resources);
    const pathRoot = path.join(work, 'runtime', app);
    const setupRoot = path.join(resourceRoot, buzz);
    assert.equal(identity(path.join(setupRoot, 'BuzzConnection.mjs')).sha256, pins.parentBackend);
    const shared = read(path.join(resourceRoot, 'Shared/runtime-layout.json'));
    const layout = read(path.join(resourceRoot, 'SE/engine-input.json'));
    const members = runtimeCopies(shared, layout).map(row => {
        const input = path.join(resourceRoot, row.source);
        const actual = identity(input);
        assert.equal(actual.sha256, row.sha256);
        if (row.bytes !== undefined) assert.equal(actual.bytes, row.bytes);
        copyFile(input, path.join(pathRoot, row.path));
        return { source: row.source, path: row.path, ...actual };
    });

    const ui = path.join(pathRoot, uiMember);
    copyFile(gui, ui);
    const layoutMember = resources + '/OpenCC/runtime-layout.json';
    const manifest = path.join(pathRoot, layoutMember);
    fs.mkdirSync(path.dirname(manifest), { recursive: true });
    fs.writeFileSync(manifest, JSON.stringify({
        ...shared,
        workerExecutable: 'Resources/' + worker,
        taskHostExecutable: 'Resources/TaskHost/TaskHostRunner',
        resourceBundleApplicationDirectory: 'Resources/Engine/Contents/Resources',
    }, null, 2) + '\n', { flag: 'wx' });

    const plistMember = 'Contents/Info.plist';
    const plist = path.join(pathRoot, plistMember);
    fs.writeFileSync(plist, JSON.stringify({
        CFBundleIdentifier: 'org.openstems.opencc',
        CFBundleName: 'OpenCC',
        CFBundleDisplayName: 'OpenCC',
        CFBundleExecutable: 'OpenCC',
        CFBundlePackageType: 'APPL',
        CFBundleVersion: '1.0.0',
        CFBundleShortVersionString: '1.0.0',
        LSMinimumSystemVersion: '15.0',
        NSHighResolutionCapable: true,
    }), { flag: 'wx' });
    run('/usr/bin/plutil', ['-convert', 'xml1', plist]);
    signBundle(pathRoot);
    verifyBundle(pathRoot);
    run(ui, ['--verify-worker-identity', path.join(pathRoot, resources, worker)], { timeout: 15_000 });

    for (const member of [uiMember, layoutMember, plistMember, 'Contents/_CodeSignature/CodeResources']) {
        const file = path.join(pathRoot, member);
        const source = template + '/' + member;
        copyFile(file, path.join(resourceRoot, source));
        members.push({ source, path: member, ...identity(file) });
    }
    for (const filename of pluginFiles) {
        fs.copyFileSync(path.join(setup, filename), path.join(setupRoot, filename));
    }
    fs.writeFileSync(path.join(setupRoot, 'NativeRuntime.json'), JSON.stringify({
        schema: 'OpenCC.MacStockBuzzRuntime/1',
        pluginSha256: pins.source['plugin.py'],
        files: members.sort((left, right) => left.path < right.path ? -1 : left.path > right.path ? 1 : 0),
    }, null, 2) + '\n', { flag: 'wx' });
}

function build(input, gui, setup, output) {
    assert(process.platform === 'darwin' && process.arch === 'arm64', 'DMG assembly requires Apple Silicon macOS');
    assert.equal(identity(input).sha256, pins.parent, 'Use the pinned 1.0.0 baseline DMG');
    assert.equal(identity(gui).sha256, pins.ui, 'Use the pinned signed OpenCC Buzz native UI');
    for (const [name, expected] of Object.entries(pins.source)) {
        assert.equal(identity(path.join(setup, name)).sha256, expected, 'Source input changed: ' + name);
    }
    run('/usr/bin/codesign', ['--verify', '--strict', gui]);
    assert.equal(path.extname(output), '.dmg', 'Output must have a .dmg extension');
    assert(!fs.existsSync(output), 'Choose a new output file');
    const owner = fs.realpathSync(path.dirname(output));
    const work = fs.mkdtempSync(path.join(owner, '.opencc-dmg-'));
    try {
        const volume = path.join(work, 'volume');
        fs.mkdirSync(volume);
        const stage = path.join(volume, app);
        mountReadOnly(input, work, 'baseline', mounted => {
            const source = path.join(mounted, app);
            verifyBundle(source);
            run('/usr/bin/ditto', [source, stage]);
        });
        setupRuntime(stage, work, gui, setup);
        const installer = path.join(stage, 'Contents/MacOS/OpenCCPluginInstaller');
        run('/usr/bin/xcrun', ['clang', '-fobjc-arc', '-O2', '-arch', 'arm64', '-mmacosx-version-min=15.0',
            path.join(setup, 'Installer.m'), '-framework', 'Cocoa', '-o', installer]);
        signBundle(stage, true);
        verifyBundle(stage);

        const candidate = path.join(work, 'OpenCC.dmg');
        run('/usr/bin/hdiutil', ['create', '-volname', 'OpenCC', '-srcfolder', volume, '-format', 'UDZO', '-fs', 'HFS+', candidate]);
        run('/usr/bin/hdiutil', ['verify', candidate]);
        const installed = mountReadOnly(candidate, work, 'sealed', mounted => {
            const sealedApp = path.join(mounted, app);
            verifyBundle(sealedApp);
            const root = path.join(sealedApp, resources);
            const runtime = read(path.join(root, buzz, 'NativeRuntime.json'));
            assert.equal(runtime.pluginSha256, identity(path.join(root, buzz, 'plugin.py')).sha256);
            assert.equal(runtime.files.length, 202);
            for (const { source, sha256, bytes, mode } of runtime.files) {
                assert.deepEqual(identity(path.join(root, relativePath(source))), { sha256, bytes, mode });
            }
            return runtime.files.length;
        });
        fs.copyFileSync(candidate, output, fs.constants.COPYFILE_EXCL | fs.constants.COPYFILE_FICLONE);
        const result = { asset: output, ...identity(output), privateRuntimeFiles: installed };
        assert(path.dirname(fs.realpathSync(work)) === owner && path.basename(work).startsWith('.opencc-dmg-'));
        fs.rmSync(work, { recursive: true });
        console.log(JSON.stringify(result));
    } catch (error) {
        console.error('Packaging stopped. Scratch directory: ' + work);
        throw error;
    }
}

if (process.argv[1] && fs.realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) {
    const [input, gui, setup, output, ...extra] = process.argv.slice(2);
    assert(input && gui && setup && output && !extra.length,
        'Usage: node Seal-MacStockBuzz.mjs <baseline DMG> <signed OpenCC UI> <installer source directory> <new DMG>');
    build(fs.realpathSync(input), fs.realpathSync(gui), fs.realpathSync(setup), path.resolve(output));
}

