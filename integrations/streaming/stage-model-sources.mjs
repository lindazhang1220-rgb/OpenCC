import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { createHash } from 'node:crypto';
import { fileURLToPath } from 'node:url';

// Stage the ordinary OpenCC sources/2 catalogue. No network, weights or installer changes.
const args = process.argv.slice(2);
assert(args.length === 6, 'Use --publication <verified receipt> --resources <existing resources> --output <new sources JSON>');
const options = new Map();
for (let i = 0; i < args.length; i += 2) {
  assert(['--publication', '--resources', '--output'].includes(args[i]) && !options.has(args[i]), 'Invalid or repeated option');
  options.set(args[i], path.resolve(args[i + 1]));
}
const resources = await fs.realpath(options.get('--resources'));
const output = options.get('--output');
assert(output !== path.join(resources, 'distribution-sources.json'), 'Do not overwrite the original source document');
await assert.rejects(fs.stat(output), error => error.code === 'ENOENT', 'Output already exists');
const digest = bytes => createHash('sha256').update(bytes).digest('hex');
const readJson = async file => JSON.parse((await fs.readFile(file, 'utf8')).replace(/^\uFEFF/, ''));

// Read the identities that the actual Windows worker-facing UI is compiled with.
const profileFile = fileURLToPath(new URL('../../windows/shared/ui/src-tauri/src/streaming_profile.rs', import.meta.url));
const profileSource = await fs.readFile(profileFile, 'utf8');
const ids = new Map([...profileSource.matchAll(/const (QWEN_\w+): &str = "([^"]+)";/g)].map(match => [match[1], match[2]]));
const expected = [...profileSource.matchAll(/(QWEN_\w+) => \(\s*(QWEN_\w+), "(INT8|BF16)", "([^"]+)", ([\d_]+),\s*"([a-f0-9]{64})",/g)]
  .map(match => ({ modelId: ids.get(match[1]), runtime: ids.get(match[2]), precision: match[3],
    fileName: match[4], bytes: Number(match[5].replaceAll('_', '')), sha256: match[6] }));
assert.deepEqual(expected.map(row => row.modelId).sort(), ['qwen3-asr-0.6b', 'qwen3-asr-1.7b']);
assert(expected.every(row => row.precision === 'INT8' && row.runtime === row.modelId), 'Unexpected Qwen runtime or precision');

const publication = await readJson(options.get('--publication'));
assert(publication.schema === 'OpenCC.LiveModelPublication/1' && Array.isArray(publication.files), 'Expected the approved publication receipt');
const sourceFile = path.join(resources, 'distribution-sources.json');
const originalSources = await fs.readFile(sourceFile);
const sources = await readJson(sourceFile);
assert(sources.schema === 'OpenCC.distribution.sources/2', 'Preserve the ordinary OpenCC sources/2 contract');
assert(sources.sources?.release && sources.probes?.huggingface && sources.probes?.modelscope, 'Base resource configuration is incomplete');
assert(sources.objects === undefined || Array.isArray(sources.objects), 'Invalid object map');
const sidecar = [];
if (sources.objects_file) {
  const pin = sources.objects_file;
  assert(pin.path === path.basename(pin.path), 'Object sidecar must be adjacent');
  const bytes = await fs.readFile(path.join(resources, pin.path));
  assert(bytes.length === pin.bytes && digest(bytes) === pin.sha256, 'Original sidecar identity mismatch');
  sidecar.push(...JSON.parse(bytes));
}
const allObjects = [...(sources.objects ?? []), ...sidecar];
const keys = new Set(allObjects.map(row => `${row.source_id}:${row.path}`));
assert(keys.size === allObjects.length, 'Base resource objects contain duplicate keys');
sources.objects ??= [];
const staged = [];
for (const model of expected) {
  const published = publication.files.filter(row => row.sha256 === model.sha256);
  assert(published.length === 1, `Missing or repeated approved identity: ${model.modelId}`);
  const file = published[0];
  const logicalPath = `objects/${model.sha256}/payload`;
  const assetPath = `assets/${model.runtime}/${model.fileName}`;
  assert(file.bytes === model.bytes && file.path === assetPath && file.source === 'release' && file.resourceKey === logicalPath,
    `Publication differs from frozen UI: ${model.modelId}`);
  assert(file.origins?.length === 2, 'Both approved mirrors are required');
  const providers = new Set();
  const origins = file.origins.map(origin => {
    assert(origin.publicAnonymousGetVerified === true && /^[a-f0-9]{40}$/.test(origin.revision), 'Origin must have verified public access and a pinned revision');
    assert(origin.path === assetPath && !providers.has(origin.provider), 'Repeated provider or wrong asset');
    providers.add(origin.provider);
    const url = new URL(origin.url);
    assert(url.protocol === 'https:' && !url.username && !url.password && !url.hash, 'Invalid origin URL');
    if (origin.provider === 'huggingface') {
      assert(origin.repository === 'OpenStems/OpenCC-Models' && url.origin === 'https://huggingface.co' &&
        url.pathname === `/OpenStems/OpenCC-Models/resolve/${origin.revision}/${assetPath}` && !url.search, 'Wrong Hugging Face revision/path');
    } else {
      assert(origin.provider === 'modelscope' && origin.repository === 'thenextshine/OpenCC-Models' &&
        url.origin === 'https://modelscope.cn' && url.pathname === '/api/v1/models/thenextshine/OpenCC-Models/repo' &&
        url.searchParams.get('Revision') === origin.revision && url.searchParams.get('FilePath') === assetPath &&
        [...url.searchParams].length === 2, 'Wrong ModelScope revision/path');
    }
    return { provider: origin.provider, revision: origin.revision, url: origin.url };
  });
  assert(providers.has('huggingface') && providers.has('modelscope'), 'Missing approved provider');
  const row = { source_id: 'release', path: logicalPath, bytes: model.bytes, sha256: model.sha256, origins };
  const existing = allObjects.find(item => item.source_id === row.source_id && item.path === row.path);
  if (existing) assert.deepEqual(existing, row, `Existing frozen origin conflict: ${model.modelId}`);
  else sources.objects.push(row);
  staged.push({ ...model, providers: [...providers], resourceKey: logicalPath });
}

// The caller keeps its existing resource tree and sidecar; do not copy payloads or follow junctions.
const replacement = Buffer.from(JSON.stringify(sources) + '\n');
await fs.writeFile(output, replacement, { flag: 'wx' });
console.log(JSON.stringify({ output, originalSourceSha256: digest(originalSources), stagedSourceSha256: digest(replacement),
  uiIdentitySourceSha256: digest(profileSource), originalObjectCount: allObjects.length,
  stagedObjectCount: sidecar.length + sources.objects.length, profiles: staged, downloaded: false }, null, 2));
