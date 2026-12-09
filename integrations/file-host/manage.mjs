import { createHash, randomUUID } from 'node:crypto';
import { constants } from 'node:fs';
import { access, lstat, mkdir, open, readFile, realpath, rename, rmdir, unlink, writeFile } from 'node:fs/promises';
import { dirname, isAbsolute, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const integrations = fileURLToPath(new URL('../', import.meta.url));
const digest = bytes => createHash('sha256').update(bytes).digest('hex');
const iinaPlugin = 'org.openstems.opencc.iina';
const previousVlcAdapters = new Set([
  'a50308b883724e1c2e718b47fc947d2a27379077ffafc448ebfc999b4cfbd85a',
  'bd7263aa300a7d0d33d5b7f73f1312e03955c33505fee903b51c901a718ea058',
  'd6b7ff0a14245107975a0035c482c2329ef333643b49f7e255c5faa6bc13f362',
  'e757b07ad320080d94311d8f5e0ed613a899ad9b7e2a35cd2c405d4f12e6e784',
  'c7054d22c0f64125b02f01b42cdee089e6f3160bcf3b980924026f043f8fdf2b',
  'db2d22d4471b5215b24ddb784601aae57de89751774907a7e9a4240ad2f578c2',
  'b689eaf104c1d8dfa6c5388727995b2131230bf190766e7d873cc817b7ed9776',
]);
const adapterUpgrades = {
  aegisub: { index: 0, previous: new Set([
    '12ad806875b54e0e3f37d77f9d9ce66ffb5a77259b52d5af70abfca18e79ace9',
    'b9946f6bb52a1a0e99de7c2bff0ccd24af2b9b0d2903a298f817292f03e16904',
  ]) },
  vlc: { index: 0, previous: previousVlcAdapters },
  iina: { index: 1, previous: new Set([
    'd06b78f7609f24271c16249bf2453a14fc480bce644bde419242235d43b6aaf8',
  ]) },
};
const layouts = {
  aegisub: ['autoload/opencc.lua', 'include/opencc_file_host_config.lua'],
  vlc: ['lua/extensions/opencc.lua', 'opencc/launcher.txt'],
  iina: [iinaPlugin + '.iinaplugin/Info.json', iinaPlugin + '.iinaplugin/main.js',
    '.data/' + iinaPlugin + '/opencc-launcher.txt'],
  potplayer: ['Extension/Subtitle/Search/SubtitleSearch - OpenCC.as',
    'Extension/Subtitle/Search/OpenCC-launcher.txt'],
};

async function regularFile(path) {
  try {
    if (!(await lstat(path)).isFile()) throw new Error('Expected a regular file at ' + path);
    return await readFile(path);
  } catch (error) {
    if (error.code === 'ENOENT') return null;
    throw error;
  }
}

async function checkParent(root, path) {
  let directory = dirname(path);
  for (;;) {
    try {
      const actual = await realpath(directory);
      const rel = relative(root, actual);
      if (rel.startsWith('..') || isAbsolute(rel)) {
        throw new Error('Adapter directory points outside the host target: ' + actual);
      }
      return;
    } catch (error) {
      if (error.code !== 'ENOENT') throw error;
      directory = dirname(directory);
    }
  }
}

async function updateOwnedFile(path, bytes) {
  const stage = path + '.' + randomUUID() + '.tmp';
  await writeFile(stage, bytes, { flag: 'wx', mode: 0o600 });
  try { await rename(stage, path); }
  finally { await unlink(stage).catch(error => { if (error.code !== 'ENOENT') throw error; }); }
}

async function payload(host, launcher) {
  if (host === 'iina') {
    return [await readFile(resolve(integrations, host, 'Info.json')),
      await readFile(resolve(integrations, host, 'main.js')), Buffer.from(launcher)];
  }
  const source = host === 'potplayer' ? 'SubtitleSearch - OpenCC.as' : 'opencc.lua';
  const code = await readFile(resolve(integrations, host, source));
  if (host !== 'aegisub') return [code, Buffer.from(launcher)];
  let delim = '=';
  while (launcher.includes(']' + delim + ']')) delim += '=';
  const config = 'return { executable = [' + delim + '[' + launcher + ']' + delim + '] }\n';
  return [code, Buffer.from(config)];
}

async function execute() {
  const [action, host, target, launcherArg, ...extra] = process.argv.slice(2);
  if (!['install', 'remove', 'status'].includes(action) || !Object.hasOwn(layouts, host) ||
      !target || extra.length || (action === 'install') !== Boolean(launcherArg)) {
    throw new Error('Usage: node manage.mjs install|remove|status aegisub|iina|vlc|potplayer <host target directory> [OpenCC executable for install]');
  }
  if (host === 'potplayer' && process.platform !== 'win32') {
    throw new Error('PotPlayer integration requires Windows.');
  }
  if (host === 'iina' && process.platform !== 'darwin') {
    throw new Error('IINA integration requires macOS.');
  }
  if (action === 'install' && host !== 'potplayer') await mkdir(target, { recursive: true });
  const root = await realpath(target);
  if (host === 'potplayer' && action === 'install') {
    await access(resolve(root, 'PotPlayerMini64.exe'), constants.F_OK);
  }

  let launcher;
  if (launcherArg) {
    launcher = await realpath(launcherArg);
    if (/[\r\n]/.test(launcher)) throw new Error('The launcher path contains a line break.');
    if (!(await lstat(launcher)).isFile()) throw new Error('Select the OpenCC executable.');
    await access(launcher, constants.X_OK);
  }

  const relatives = layouts[host];
  const marker = resolve(root, '.opencc-' + host + '.json');
  const lock = await open(marker + '.lock', 'wx');
  try {
    const paths = relatives.map(path => resolve(root, path));
    for (const path of paths) await checkParent(root, path);
    const registered = await regularFile(marker);
    const owned = registered ? JSON.parse(registered.toString('utf8')) : null;
    if (owned && (owned.host !== host || owned.version !== 1 ||
        !Array.isArray(owned.sha256) || owned.sha256.length !== paths.length ||
        !owned.sha256.every(hash => typeof hash === 'string' && /^[a-f0-9]{64}$/.test(hash)))) {
      throw new Error('Invalid OpenCC installation receipt at ' + marker);
    }
    const actual = await Promise.all(paths.map(regularFile));
    const upgrade = adapterUpgrades[host];
    const upgradeIndex = upgrade?.previous.has(owned?.sha256[upgrade.index]) ? upgrade.index : -1;
    const currentCode = upgradeIndex >= 0 && await readFile(resolve(integrations, host, host === 'iina' ? 'main.js' : 'opencc.lua'));
    const statuses = actual.map((bytes, index) => {
      if (bytes === null) return 'missing';
      if (index === upgradeIndex && bytes.equals(currentCode)) return 'owned';
      return owned?.sha256[index] === digest(bytes) ? 'owned' : 'foreign';
    });
    if (action === 'status') {
      console.log(JSON.stringify({ host, root, registered: Boolean(owned), files: statuses, updateAvailable: upgradeIndex >= 0 }));
      return;
    }

    if (action === 'remove') {
      if (!owned) throw new Error('This target has no installation receipt.');
      if (statuses.includes('foreign')) throw new Error('An adapter file changed. All files were kept.');
      for (const [index, path] of paths.entries()) {
        if (statuses[index] === 'owned') await unlink(path);
      }
      if (host === 'iina') {
        await rmdir(dirname(paths[0])).catch(error => {
          if (error.code !== 'ENOENT' && error.code !== 'ENOTEMPTY') throw error;
        });
      }
      await unlink(marker);
      console.log(JSON.stringify({ host, root, status: 'removed' }));
      return;
    }

    const contents = await payload(host, launcher);
    const sha256 = contents.map(digest);
    if (statuses.includes('foreign') || (owned && sha256.some((hash, i) =>
      owned.sha256[i] !== hash && i !== upgradeIndex))) {
      throw new Error('An existing adapter differs. Remove the registered copy before installing this version.');
    }
    if (!owned) await writeFile(marker, JSON.stringify({ host, version: 1, sha256 }) + '\n', { flag: 'wx' });
    for (const [index, path] of paths.entries()) {
      if (index === upgradeIndex && statuses[index] === 'owned' && !actual[index].equals(contents[index])) {
        await updateOwnedFile(path, contents[index]);
      }
      if (statuses[index] !== 'missing') continue;
      await mkdir(dirname(path), { recursive: true });
      await checkParent(root, path);
      await writeFile(path, contents[index], { flag: 'wx' });
    }
    if (upgradeIndex >= 0) await updateOwnedFile(marker, JSON.stringify({ host, version: 1, sha256 }) + '\n');
    console.log(JSON.stringify({ host, root, status: 'installed' }));
  } finally {
    await lock.close();
    await unlink(marker + '.lock');
  }
}

execute().catch(error => {
  console.error(error.message);
  process.exitCode = 1;
});
