import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const repository = fileURLToPath(new URL('../', import.meta.url));
const options = new Set(process.argv.slice(2));
const [, , flag, component = 'list'] = process.argv;
const platforms = new Map([
  ['windows-ui', { folder: 'windows', host: 'win32', arch: 'x64' }],
  ['macos-ui', { folder: 'macos', host: 'darwin', arch: 'arm64' }],
]);
if (flag === undefined || (flag === '--component' && component === 'list')) {
  console.log('Supported components: windows-ui, macos-ui');
  console.log('Add --execute to build. Add --web-only to build only the web assets.');
  process.exit(0);
}
if (flag !== '--component' || !platforms.has(component) ||
    [...options].some(arg => !['--component', component, '--execute', '--web-only'].includes(arg))) {
  throw new Error('Use --component windows-ui|macos-ui [--execute] [--web-only].');
}
const { folder, host, arch } = platforms.get(component);
const ui = path.join(repository, folder, 'shared', 'ui');
const stages = [[process.execPath, [path.join(ui, 'build-ui.cjs')]]];
if (!options.has('--web-only')) {
  if (options.has('--execute') && (process.platform !== host || process.arch !== arch)) {
    throw new Error('The native UI requires the matching platform and architecture.');
  }
  stages.push(['cargo', ['build', '--release', '--locked', '--manifest-path', path.join(ui, 'src-tauri', 'Cargo.toml')]]);
}
for (const [command, args] of stages) {
  if (!options.has('--execute')) {
    console.log([command, ...args].map(part => JSON.stringify(part)).join(' '));
    continue;
  }
  const result = spawnSync(command, args, { cwd: repository, stdio: 'inherit' });
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status ?? 1);
}
