import { spawnSync } from 'node:child_process';
import { lstatSync, mkdirSync, readFileSync, realpathSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const manager = fileURLToPath(new URL('./manage.mjs', import.meta.url));
const targets = {
    Aegisub: ['Aegisub', 'automation'],
    IINA: ['com.colliderli.iina', 'plugins'],
    VLC: ['org.videolan.vlc'],
};

function reply(ok, status, extra = {}) {
    return { schema: 'OpenCC.MacInstallerResult/1', protocolVersion: 1, ok, status, ...extra };
}

function transfer(action, host, target, launcher) {
    const args = [manager, action, host.toLowerCase(), target];
    if (launcher) args.push(launcher);
    const result = spawnSync(process.execPath, args, { encoding: 'utf8', timeout: 10000, maxBuffer: 65536 });
    if (result.status !== 0) throw new Error(result.stderr?.trim() || 'Unable to access the OpenCC adapter.');
    return JSON.parse(result.stdout);
}

async function execute(request) {
    if (process.platform !== 'darwin' || request.schema !== 'OpenCC.MacInstallerRequest/1' ||
        request.protocolVersion !== 1 || request.kind !== 'FileHostAdapter' || !Object.hasOwn(targets, request.host) ||
        !['probe', 'install', 'repair', 'restore'].includes(request.action)) {
        throw new Error('Invalid OpenCC host installation request.');
    }
    const { host } = request;
    if (request.nativeHost === true && request.action !== 'probe' && process.argv[2] !== '--under-host-lock') {
        const records = join(homedir(), 'Library/Application Support/org.openstems.opencc/Installer/FileHosts');
        mkdirSync(records, { recursive: true, mode: 0o700 });
        if (realpathSync(records) !== records) throw new Error('Invalid host recovery directory.');
        const result = spawnSync('/usr/bin/lockf', ['-k', '-t', '5', join(records, host + '.operation.lock'),
            process.execPath, fileURLToPath(import.meta.url), '--under-host-lock'], {
            input: JSON.stringify(request), encoding: 'utf8', maxBuffer: 1024 * 1024,
        });
        if (result.stdout?.trim()) return JSON.parse(result.stdout);
        throw new Error('Another OpenCC operation is using this host. Try again.');
    }
    const native = request.nativeHost === true ? (await import('./native-host-macos.mjs')).updateHost : null;
    const target = join(homedir(), 'Library', 'Application Support', ...targets[host]);
    const location = lstatSync(target, { throwIfNoEntry: false });
    if (location && !location.isDirectory()) {
        throw new Error('The host settings location is not a directory.');
    }
    const state = location ? transfer('status', host, target) : { registered: false, files: [] };
    const nativeState = native ? native({ ...request, action: 'probe' }) : null;
    const nativeInstalled = nativeState?.installed === true;
    const data = { registered: state.registered || nativeInstalled };
    if (state.files.includes('foreign')) {
        return reply(false, 'conflict', { data, error: 'An existing host adapter was preserved.' });
    }
    if (request.action === 'probe') {
        const ready = state.registered && !state.updateAvailable && state.files.every(file => file === 'owned');
        return reply(true, ready && (!native || nativeState.current) ? 'installed' : 'ready', { data });
    }
    if (request.action === 'restore') {
        if (nativeInstalled) native(request);
        if (state.registered) transfer('remove', host, target);
        return reply(true, data.registered ? 'removed' : 'not-installed');
    }
    const launcher = join(homedir(), 'Applications', 'OpenCC.app', 'Contents', 'Helpers',
        'OpenCC.app', 'Contents', 'MacOS', 'OpenCC');
    if (native) native(request);
    try {
        transfer('install', host, target, launcher);
    } catch (error) {
        if (native && !nativeInstalled) native({ ...request, action: 'restore' });
        throw error;
    }
    return reply(true, 'installed');
}

try {
    const input = readFileSync(0, 'utf8');
    if (input.length > 65536) throw new Error('Invalid OpenCC host installation request.');
    console.log(JSON.stringify(await execute(JSON.parse(input))));
} catch (error) {
    console.log(JSON.stringify(reply(false, 'error', { error: error.message })));
    process.exitCode = 1;
}
