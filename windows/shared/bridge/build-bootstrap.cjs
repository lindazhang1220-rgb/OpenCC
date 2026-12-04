const fs = require('node:fs');
const path = require('node:path');
const esbuild = require('esbuild');

const legacy = {
  'host-runtime.mjs': 'host-runtime.legacy.mjs',
  'safe-document.mjs': 'safe-document.legacy.mjs',
};
const inputsByVersion = new Map([
  ['3.8.0', legacy],
  ['3.9.0', legacy],
  ['3.10.0', legacy],
  ['3.10.1', { 'host-runtime.mjs': 'host-runtime.3.10.1.mjs' }],
  ['3.11.0', {}],
]);
const [release, mode, ...extra] = process.argv.slice(2);
if (!inputsByVersion.has(release) || (mode && mode !== '--check') || extra.length) {
  throw new Error('Usage: node build-bootstrap.cjs <supported AutoSubs version> [--check]');
}

const releaseInputs = {
  name: 'autosubs-release-inputs',
  setup(build) {
    build.onLoad({ filter: /(?:host-runtime|safe-document)\.mjs$/ }, args => {
      if (path.dirname(args.path) !== __dirname) return;
      const replacement = inputsByVersion.get(release)[path.basename(args.path)];
      if (replacement) {
        return { contents: fs.readFileSync(path.join(__dirname, replacement), 'utf8'), resolveDir: __dirname };
      }
    });
  },
};

async function main() {
  const result = await esbuild.build({
    entryPoints: [path.join(__dirname, release === '3.11.0' ? 'bootstrap.mjs' : 'bootstrap.legacy.mjs')],
    bundle: true, format: 'iife', platform: 'browser', target: 'es2020', charset: 'ascii', minify: true,
    define: { __OPENCC_HOST_RELEASE__: JSON.stringify(release) },
    plugins: [releaseInputs], write: false,
  });
  const script = result.outputFiles[0].text;
  const units = Array.from(script, character => character.charCodeAt(0));
  const header = '#pragma once\n// Generated from candidate/bridge/bootstrap.mjs.\n' +
    'static constexpr wchar_t kOpenCCBootstrap[] = {' + units.join(',') + ',0};\n';
  const outputs = [
    [path.join(__dirname, 'bootstrap.' + release + '.bundle.js'), script],
    [path.join(__dirname, '../loader/bootstrap_script.' + release + '.h'), header],
  ];
  for (const [file, contents] of outputs) {
    if (mode === '--check') {
      if (!fs.readFileSync(file).equals(Buffer.from(contents))) throw new Error('Generated file differs: ' + file);
    } else {
      fs.writeFileSync(file, contents);
    }
  }
  console.log('AutoSubs ' + release + ' Windows bootstrap ' + (mode ? 'verified' : 'built'));
}

main().catch(error => {
  console.error(error.message);
  process.exitCode = 1;
});
