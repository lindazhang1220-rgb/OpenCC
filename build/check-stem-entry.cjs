const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const Module = require('node:module');
const React = require('react');
const { create, act } = require('react-test-renderer');
const esbuild = require('esbuild');

const platform = process.argv[2];
assert(['windows', 'macos'].includes(platform), 'Pass windows or macos.');
const directory = path.resolve(__dirname, '..', platform, 'shared/ui');
const runtime = JSON.parse(fs.readFileSync(path.join(directory, 'test-runtime-status.fixture.json')));
const url = 'https://example.org/short-video';
const mediaPath = platform === 'windows' ? 'D:/OpenCC Media/Short.mp4' : '/tmp/OpenCC Media/Short.mp4';

async function loadApp() {
  const bundle = await esbuild.build({
    entryPoints: [path.join(directory, 'src/main.jsx')],
    bundle: true, platform: 'node', format: 'cjs', write: false,
    external: ['react', 'react-dom/client'], loader: { '.css': 'empty' },
    plugins: [{
      name: 'listen-fixture',
      setup(build) {
        build.onResolve({ filter: /^@tauri-apps\/api\/event$/ }, () => ({ path: 'event', namespace: 'fixture' }));
        build.onLoad({ filter: /.*/, namespace: 'fixture' }, () => ({
          contents: 'export const listen = async () => () => {};',
        }));
      },
    }],
  });
  const filename = path.join(directory, 'check-stem-entry-fixture.cjs');
  const fixture = new Module(filename, module);
  fixture.filename = filename;
  fixture.paths = Module._nodeModulePaths(directory);
  fixture._compile(bundle.outputFiles[0].text, filename);
  return fixture.exports.App;
}

const tick = () => new Promise(resolve => setTimeout(resolve, 10));

async function exercise(App, input, enhancement = null) {
  const file = { mode: 'file', filePath: mediaPath, sha256: 'a'.repeat(64) };
  let media = input === 'file' ? file : { mode: 'none' };
  const context = { source: 'Standalone', sessionId: 'source-session', media };
  let nativeRequest;
  const audacity = { host: 'Audacity', id: 'a'.repeat(32), session: '1'.repeat(32), revision: '1', title: 'Selected project' };
  const otherTarget = { ...audacity, id: 'b'.repeat(32), title: 'Another project' };
  const stemDeck = { ...audacity, host: 'StemDeck', title: 'Song' };
  let deliveryChecks = 0;
  const calls = [];
  const speed = platform === 'windows' ? 3.04 : 4.24;
  const backend = platform === 'windows' ? 'CPU' : 'Metal';
  global.localStorage = { getItem: key => key === 'opencc.ui-language.v1' ? 'en' : null, setItem() {} };
  global.window = {
    addEventListener() {}, removeEventListener() {},
    __TAURI_INTERNALS__: {
      convertFileSrc: (name, scheme) => scheme + '://localhost/' + name,
      invoke: async (command, args) => {
        calls.push(command);
        switch (command) {
          case 'get_source_context': return { ...context, media };
          case 'get_runtime_status': return { status: runtime };
          case 'list_desktop_targets': return [];
          case 'list_stem_targets': return [otherTarget, audacity, stemDeck];
          case 'send_stem_result':
            assert.equal(args.requestId, nativeRequest.requestId);
            assert.deepEqual(args.target, audacity);
            return ++deliveryChecks === 1 ? 'pending' : 'applied';
          case 'host_request': {
            if (args.action !== 'snapshot') return { status: 'unsupported' };
            return { status: 'ok', payload: {
              sourceSessionId: context.sessionId, documentId: 'doc', documentRevision: 'r',
              visible: { media, subtitles: [], speakers: [] }, capabilities: {},
            }};
          }
          case 'list_stem_models': return [
            { id: 'B400', modelKey: 'B400', label: 'B400', backend, accuracy: 4.38, speed, canEnhance: true },
            { id: 'B400-alternate', modelKey: 'B400', label: 'B400', backend: backend === 'CPU' ? 'CUDA' : 'CPU',
              accuracy: 4.38, speed: 3.50, canEnhance: true },
          ];
          case 'fetch_url_media':
            assert.equal(args.url, url);
            media = file;
            return {
              schema: 'OpenCC.UrlMedia/1', sourceSessionId: context.sessionId,
              operationId: args.operationId, leaseId: 'lease',
              filePath: mediaPath, sha256: file.sha256, bytes: 123,
            };
          case 'start_stem_separation':
            nativeRequest = args;
            return {
              id: args.requestId, audio: { sampleRate: enhancement === 'applied' ? 48000 : 44100 },
              needsOriginalConfirmation: enhancement === 'failed',
              tracks: [{ id: 'lead_vocals' }, { id: 'other' }],
            };
          case 'accept_original_stems':
            assert.equal(args.requestId, nativeRequest.requestId);
            return;
          case 'save_stem_result':
            assert.equal(args.requestId, nativeRequest.requestId);
            return 'Saved Stems';
          case 'discard_stem_result':
            assert.equal(args.requestId, nativeRequest.requestId);
            return;
          case 'start_generation': assert.fail('Stem mode invoked the subtitle worker'); break;
          default: return {};
        }
      },
    },
  };
  let tree;
  await act(async () => { tree = create(React.createElement(App)); await tick(); });
  const mode = tree.root.findAllByType('select').find(node =>
    node.findAllByType('option').some(option => option.props.value === 'stems'));
  assert(mode);
  await act(async () => { mode.props.onChange({ target: { value: 'stems' } }); await tick(); });
  const model = tree.root.findAllByType('option').find(option => option.props.value === 'B400');
  assert(model);
  const label = model.children.join('').replace(/\s+/g, ' ').trim();
  assert.equal(label, 'B400 · Quality 4.38 · Speed ' + speed.toFixed(2));
  const device = tree.root.findAllByType('select').find(node => node.props.value === backend);
  assert(device);
  const alternate = backend === 'CPU' ? 'CUDA' : 'CPU';
  await act(async () => { device.props.onChange({ target: { value: alternate } }); });
  assert.equal(tree.root.findByProps({ id: 'stem-model-scores' }).children.join(''), 'Quality 4.38 · Speed 3.50');
  await act(async () => { device.props.onChange({ target: { value: backend } }); });
  assert.equal(tree.root.findByProps({ id: 'stem-model-scores' }).children.join(''), 'Quality 4.38 · Speed ' + speed.toFixed(2));
  if (input === 'url') {
    const source = tree.root.findAllByType('select').find(node =>
      node.findAllByType('option').some(option => option.props.value === 'url'));
    await act(async () => { source.props.onChange({ target: { value: 'url' } }); await tick(); });
    const address = tree.root.findAllByType('input').find(node => node.props.type === 'url');
    assert(address);
    await act(async () => { address.props.onChange({ target: { value: url } }); await tick(); });
  }
  const fieldset = tree.root.findByType('fieldset');
  const inputs = fieldset.findAllByType('input');
  assert.equal(inputs.length, 6);
  for (const node of inputs.slice(1)) {
    await act(async () => { node.props.onChange({ target: { checked: false } }); });
  }
  if (enhancement !== null) {
    const toggle = tree.root.findAllByType('label').find(node => node.children.includes('Enhance to 48 kHz'));
    assert(toggle);
    await act(async () => { toggle.findByType('input').props.onChange({ target: { checked: true } }); });
  }
  const button = text => tree.root.findAllByType('button').find(node => node.children.includes(text));
  assert(button('Separate') && !button('Separate').props.disabled);
  await act(async () => { await button('Separate').props.onClick(); await tick(); });
  assert(nativeRequest);
  assert.equal(nativeRequest.mediaPath, mediaPath);
  assert.deepEqual(nativeRequest.selection, {
    model: 'B400', selected: ['lead_vocals'], enhance: enhancement !== null, audioTrack: 0, clipStartMs: 0, clipEndMs: null,
  });
  assert.equal(calls.includes('fetch_url_media'), input === 'url');
  assert.deepEqual(tree.root.findAllByType('audio').map(x => x.props.src.split('/').at(-1)), ['lead_vocals', 'other']);
  const destination = tree.root.findAllByType('select').find(select =>
    select.findAllByType('option').some(option => option.children.join('') === 'Audacity · Selected project'));
  assert(destination);
  const option = destination.findAllByType('option').find(node =>
    node.children.join('') === 'Audacity · Selected project');
  await act(async () => { destination.props.onChange({ target: { value: option.props.value } }); });
  if (enhancement === 'failed') {
    assert.equal(button('Send to host').props.disabled, true);
    assert.equal(button('Save WAV stems').props.disabled, true);
    await act(async () => { await button('Keep 44.1 kHz stems').props.onClick(); });
    assert(calls.includes('accept_original_stems'));
  }
  assert.equal(button('Send to host').props.disabled, false);
  await act(async () => { await button('Send to host').props.onClick(); });
  assert(button('Check delivery status'));
  await act(async () => { await button('Check delivery status').props.onClick(); });
  assert.equal(deliveryChecks, 2);
  assert.equal(button('Save WAV stems').props.disabled, false);
  await act(async () => { await button('Save WAV stems').props.onClick(); });
  await act(async () => { await button('Close stem results').props.onClick(); tree.unmount(); });
  console.log('PASS ' + platform + ' ' + input + ': reaches native separation with the selected audio, previews both outputs and saves the same result.');
}

(async () => {
  const App = await loadApp();
  await exercise(App, 'file');
  await exercise(App, 'url', 'applied');
  await exercise(App, 'file', 'failed');
})().catch(error => { console.error(error); process.exitCode = 1; });
