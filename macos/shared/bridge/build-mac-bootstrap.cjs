const fs = require('node:fs');
const path = require('node:path');
const esbuild = require('esbuild');

const [release, mode, ...extra] = process.argv.slice(2);
if (!['3.8.0', '3.9.0', '3.10.0', '3.10.1', '3.11.0'].includes(release) ||
    (mode && mode !== '--check') || extra.length) {
  throw new Error('Usage: node build-mac-bootstrap.cjs <supported AutoSubs version> [--check]');
}
const result = esbuild.buildSync({
  entryPoints: [path.join(__dirname, release === '3.11.0' ? 'bootstrap.mjs' : 'bootstrap.legacy.mjs')],
  bundle: true, format: 'iife', platform: 'browser', target: 'es2020', charset: 'ascii', minify: true,
  define: { __OPENCC_HOST_RELEASE__: JSON.stringify(release) }, write: false,
});
const script = Buffer.from(result.outputFiles[0].contents);
if (mode === '--check') {
  const packaged = path.join(__dirname, '../../autosubs-backend/Resources/AutoSubs/bootstraps', release, 'bootstrap.macos.js');
  if (!fs.readFileSync(packaged).equals(script)) throw new Error('Generated file differs: ' + packaged);
} else {
  fs.writeFileSync(path.join(__dirname, 'bootstrap.' + release + '.macos.js'), script);
}
console.log('AutoSubs ' + release + ' macOS bootstrap ' + (mode ? 'verified' : 'built'));
