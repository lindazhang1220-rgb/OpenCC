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
          contents: 'export const listen = async (topic, handler) => { if (topic === "opencc-worker") globalThis.openccTestWorker = handler; return () => {}; };',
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
  let nextUrl = url;
  let failSeparation = false;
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
            assert.equal(args.url, nextUrl);
            media = file;
            return {
              schema: 'OpenCC.UrlMedia/1', sourceSessionId: context.sessionId,
              operationId: args.operationId, leaseId: 'lease',
              filePath: mediaPath, sha256: file.sha256, bytes: 123,
            };
          case 'start_stem_separation':
            if (failSeparation) throw Error('Input could not be processed');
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
  const first = nativeRequest.requestId;
  const changeUrl = async value => {
    const source = tree.root.findAllByType('select').find(node =>
      node.findAllByType('option').some(option => option.props.value === 'url'));
    await act(async () => { source.props.onChange({ target: { value: 'url' } }); });
    const address = tree.root.findByProps({ type: 'url' });
    await act(async () => { address.props.onChange({ target: { value } }); });
  };
  await changeUrl('');
  assert.ok(!button('Separate').props.disabled);
  await act(async () => { await button('Separate').props.onClick(); });
  assert.equal(nativeRequest.requestId, first);
  assert.match(JSON.stringify(tree.root.findByProps({ id: 'processing-input-error' }).children), /HTTP or HTTPS/);
  nextUrl = url + '-2';
  await changeUrl(nextUrl);
  failSeparation = true;
  await act(async () => { await button('Separate').props.onClick(); });
  assert.ok(tree.root.findAllByType('audio').every(node => node.props.src.includes(first)));
  failSeparation = false;
  await act(async () => { await button('Separate').props.onClick(); });
  assert.notEqual(nativeRequest.requestId, first);
  assert.ok(tree.root.findAllByType('audio').every(node => node.props.src.includes(nativeRequest.requestId)));
  const previous = nativeRequest.requestId;
  const downloads = calls.filter(command => command === 'fetch_url_media').length;
  await act(async () => { await button('Separate').props.onClick(); });
  assert.notEqual(nativeRequest.requestId, previous, 'The same source can be separated again');
  assert.equal(calls.filter(command => command === 'fetch_url_media').length, downloads, 'Reuse the downloaded source');
  await act(async () => { await button('Close stem results').props.onClick(); tree.unmount(); });
  console.log('PASS ' + platform + ' ' + input + ': reaches native separation with the selected audio, previews both outputs and saves the same result.');
}

async function checkConsecutiveSubtitles(App) {
  const file = (name) => ({ mode: 'file', filePath: mediaPath.replace('Short.mp4', name), sha256: 'a'.repeat(64) });
  let media = { mode: 'none' };
  let fileToPick;
  const starts = [];
  const urls = [];
  global.window = {
    addEventListener() {}, removeEventListener() {},
    __TAURI_INTERNALS__: {
      invoke: async (command, args) => {
        switch (command) {
          case 'get_source_context': return { source: 'Standalone', sessionId: 'source-session', media };
          case 'get_runtime_status': return { status: runtime };
          case 'list_desktop_targets': return [];
          case 'host_request': return { status: 'ok', payload: {
            sourceSessionId: 'source-session', documentId: 'doc', documentRevision: 'r',
            visible: { media, subtitles: [], speakers: [] }, capabilities: {},
          } };
          case 'choose_input_media':
            media = fileToPick;
            return { status: 'selected', path: media.filePath };
          case 'fetch_url_media':
            urls.push(args.url);
            media = file('url-' + urls.length + '.mp4');
            return { schema: 'OpenCC.UrlMedia/1', sourceSessionId: 'source-session', operationId: args.operationId,
              leaseId: 'lease', filePath: media.filePath, sha256: media.sha256, bytes: 123 };
          case 'start_generation': starts.push(args); return;
          default: return {};
        }
      },
    },
  };
  let tree;
  await act(async () => { tree = create(React.createElement(App)); });
  const button = text => tree.root.findAllByType('button').find(node => node.children.includes(text));
  const click = async text => {
    const action = button(text);
    assert.ok(action, text);
    assert.ok(!action.props.disabled, text);
    await act(async () => { await action.props.onClick(); });
  };
  const complete = async text => {
    const result = text
      ? { status: 'succeeded', transcript: { segments: [{ start: 0, end: 1, text }] } }
      : { status: 'failed', error: 'Input could not be processed' };
    await act(async () => {
      global.openccTestWorker({ payload: { kind: 'terminal', requestId: starts.at(-1).requestId, result } });
      await tick();
    });
  };
  const previewContains = text =>
    tree.root.findByProps({ id: 'held-result-preview' }).findAllByType('div').some(node => node.children.includes(text));
  await click('Generate');
  assert.equal(starts.length, 0);
  assert.match(JSON.stringify(tree.root.findByProps({ id: 'processing-input-error' }).children), /Select a media file/);
  for (const name of ['first.wav', 'second.wav']) {
    fileToPick = file(name);
    await click('Choose media file…');
    await click('Generate');
    assert.equal(starts.at(-1).mediaPath, fileToPick.filePath);
    const processing = button('Generate');
    assert.equal(processing.props.disabled, true);
    await act(async () => { await processing.props.onClick(); });
    assert.equal(starts.filter(call => call.mediaPath === fileToPick.filePath).length, 1);
    await complete('Subtitle from ' + name);
    assert.ok(previewContains('Subtitle from ' + name));
    assert.equal(button('Generate').props.disabled, false);
  }
  const source = tree.root.findAllByType('select').find(node =>
    node.findAllByType('option').some(option => option.props.value === 'url'));
  await act(async () => { source.props.onChange({ target: { value: 'url' } }); });
  await click('Generate');
  assert.equal(starts.length, 2);
  assert.match(JSON.stringify(tree.root.findByProps({ id: 'processing-input-error' }).children), /HTTP or HTTPS/);
  const address = tree.root.findByProps({ type: 'url' });
  for (const [i, link] of [url, url + '-2'].entries()) {
    await act(async () => { address.props.onChange({ target: { value: link } }); });
    await click('Generate');
    assert.equal(starts.length, 3 + i);
    assert.equal(starts.at(-1).mediaPath, file('url-' + (i + 1) + '.mp4').filePath);
    await complete(i ? 'Subtitle from second URL' : null);
    assert.ok(previewContains(i ? 'Subtitle from second URL' : 'Subtitle from second.wav'));
  }
  const lastUrlRequest = starts.at(-1);
  await click('Generate');
  assert.notEqual(starts.at(-1).requestId, lastUrlRequest.requestId);
  assert.equal(starts.at(-1).mediaPath, lastUrlRequest.mediaPath);
  await complete('Subtitle from repeated URL');
  assert.ok(previewContains('Subtitle from repeated URL'));
  assert.deepEqual(urls, [url, url + '-2']);

  await act(async () => { source.props.onChange({ target: { value: 'file' } }); });
  fileToPick = file('repeat.wav');
  await click('Choose media file…');
  await click('Generate');
  const lastFileRequest = starts.at(-1);
  await complete('Subtitle from repeat.wav');
  await click('Generate');
  assert.notEqual(starts.at(-1).requestId, lastFileRequest.requestId);
  assert.equal(starts.at(-1).mediaPath, lastFileRequest.mediaPath);
  await complete('Subtitle from repeated file');
  assert.ok(previewContains('Subtitle from repeated file'));
  await act(async () => { tree.unmount(); });
  console.log('PASS ' + platform + ': consecutive files and URLs, empty-input prompts, duplicate click protection and preserving the previous preview on failure.');
}

(async () => {
  const App = await loadApp();
  await exercise(App, 'file');
  await exercise(App, 'url', 'applied');
  await exercise(App, 'file', 'failed');
  await checkConsecutiveSubtitles(App);
})().catch(error => { console.error(error); process.exitCode = 1; });
