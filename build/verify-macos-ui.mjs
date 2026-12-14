// Check the packaged bytes themselves. A valid signature alone also accepts
// a stale executable copied from a different Cargo target directory.
import { readFileSync, readdirSync } from 'node:fs';
import { basename, dirname, join } from 'node:path';
import { brotliDecompressSync } from 'node:zlib';
import { createHash } from 'node:crypto';

const [compiled, dist, packaged = compiled] = process.argv.slice(2);
const build = join(dirname(compiled), 'build');
const deps = readFileSync(compiled + '.d', 'utf8');
const binary = readFileSync(packaged);
const hashes = {};
for (const extension of ['js', 'css']) {
  const filename = 'app.' + extension;
  const expected = readFileSync(join(dist, filename));
  const matches = new Set(deps.match(new RegExp('tauri-codegen-assets/[a-f0-9]+\\.' + extension + '\\b', 'g')));
  const candidates = readdirSync(build).filter(name => name.startsWith('opencc-prototype-'));
  const ok = candidates.some(name => [...matches].some(relative => {
    const path = join(build, name, 'out', 'tauri-codegen-assets', basename(relative));
    let bytes;
    try { bytes = readFileSync(path); }
    catch (e) { if (e.code === 'ENOENT') return false; throw e; }
    return binary.includes(bytes) && (bytes.equals(expected) || brotliDecompressSync(bytes).equals(expected));
  }));
  if (!ok) throw new Error('OpenCC executable does not contain the current ' + filename);
  hashes[filename] = createHash('sha256').update(expected).digest('hex');
}
console.log(JSON.stringify(hashes));
