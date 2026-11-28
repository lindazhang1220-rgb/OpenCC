const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const Module = require('node:module');
const esbuild = require('esbuild');
const React = require('react');
const { act, create } = require('../vendor/react-test-renderer');

async function loadApp() {
  const events = {
    name: 'worker-events',
    setup(build) {
      build.onResolve({ filter: /^@tauri-apps\/api\/event$/ }, () => ({ path: 'event', namespace: 'fixture' }));
      build.onLoad({ filter: /.*/, namespace: 'fixture' }, () => ({
        contents: 'export const listen = async (topic, callback) => { if (topic !== "opencc-worker") return () => {}; globalThis.openccFixtureEvent = callback; return () => { delete globalThis.openccFixtureEvent; }; };',
        loader: 'js',
      }));
    },
  };
  const bundle = await esbuild.build({
    entryPoints: [process.argv[2] ?? path.join(__dirname, 'src/main.jsx')],
    bundle: true, platform: 'node', format: 'cjs', write: false,
    external: ['react', 'react-dom/client'], loader: { '.css': 'empty' }, plugins: [events],
  });
  const virtual = path.join(__dirname, 'auto-apply-fixture.cjs');
  const mod = new Module(virtual, module);
  mod.filename = virtual;
  mod.paths = Module._nodeModulePaths(__dirname);
  mod._compile(bundle.outputFiles[0].text, virtual);
  return mod.exports.App;
}

const catalog = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../sdk/windows/engine/opencc-engine/tests/fixtures/distribution.json'), 'utf8'));
const runtime = {
  configured: true,
  profiles: catalog.entries.filter(row => row.platform === 'windows-x86_64' && row.backend === 'cuda' && row.delivery_ready && row.profile).map(row => ({
    ...row.profile, sources: Object.keys(row.profile.language_values ?? {}), targets: Object.keys(row.profile.target_language_values ?? {}),
  })),
};
const presentation = { uiLocale: 'zh-Hans', configuredLanguage: 'Chinese', source: 'subtitle-edit', resolution: 'native-culture' };
const movie = { mode: 'file', filePath: 'D:/opencc-fixture/sample.wav', sha256: 'a'.repeat(64) };
const mediaMissing = { mode: 'none' };
const target = 'current-new-document';
const cues = [{ start: 0.12, end: 0.56, text: '原始字幕' }];

async function exercise(App, {
  pick = false, uncheck = false, capabilityLost = false, newRevision = false, cancelled = false, legacy = false,
  expectAuto = false, expectManual = false, outputChoice = null,
}) {
  let media = pick ? mediaMissing : movie;
  let revision = 'source-document';
  let safe = !pick;
  const starts = [];
  const applies = [];
  const cancels = [];
  let terminalRelease;
  let preparedGenerationRequest;
  const snapshot = () => ({
    documentId: 'document', documentRevision: revision, sourceSessionId: 'session', presentation,
    visible: { filename: null, subtitles: [], media },
    capabilities: { safeAutoApply: safe, currentNewDocument: !legacy && media === movie },
  });
  const invoke = async (command, args) => {
    if (command === 'get_source_context') return { source: 'Subtitle Edit', sessionId: 'session', media, presentation };
    if (command === 'get_runtime_status') return { status: runtime };
    if (command === 'choose_input_media') return { status: 'selected', path: movie.filePath };
    if (command === 'start_generation') { starts.push(args); return; }
    if (command === 'cancel_generation') { cancels.push(args); return; }
    if (command === 'release_media') {
      terminalRelease?.();
      terminalRelease = undefined;
      return;
    }
    if (['record_start', 'record_apply', 'record_cancel', 'get_resource_sources'].includes(command)) return;
    assert.equal(command, 'host_request');
    if (args.action === 'snapshot') return { status: 'ok', payload: snapshot() };
    if (args.action === 'media-tool-probe') {
      assert.equal(args.payload.availabilityOnly, true);
      return { status: 'ok', payload: { usable: true } };
    }
    if (args.action === 'prepare-current-media') {
      preparedGenerationRequest = args.payload.generationRequestId;
      const reused = media === movie;
      media = movie;
      if (!reused) revision = 'prepared-document';
      safe = true;
      const after = snapshot();
      return { status: 'ok', payload: {
        schema: 'OpenCC.SE.CurrentMediaReady/1', status: 'ready', ready: true, operationId: args.operationId,
        sourceSessionId: 'session', reusedCurrentMedia: reused, afterDocumentId: after.documentId,
        afterRevision: after.documentRevision, inputMedia: movie, snapshot: after,
      } };
    }
    assert.equal(args.action, 'apply');
    applies.push(args.payload);
    return { status: 'ok', payload: {
      operationId: args.operationId, status: 'applied', displayed: true, persisted: false,
      saveAsRequired: true, undoAvailable: true, afterRevision: 'applied', afterDocumentId: 'document',
      suggestedFileName: 'sample.srt',
    } };
  };
  global.window = { __TAURI_INTERNALS__: { invoke } };
  let tree;
  try {
    await act(async () => { tree = create(React.createElement(App)); });
    const button = label => tree.root.findAllByType('button').find(node => node.children.includes(label));
    for (const [label, value] of [['设备', 'gpu'], ['源语言', 'zh'], ['识别模型', 'qwen17']]) {
      await act(async () => {
        const control = tree.root.findAllByType('label').find(node => node.children[0] === label).findByType('select');
        control.props.onChange({ target: { value } });
      });
    }
    if (outputChoice) {
      for (const [label, value] of [['处理方式', 'both'], ['目标语言', 'en'], ['翻译模型', 'index2b'], ['结果内容', outputChoice]]) {
        await act(async () => {
          const control = tree.root.findAllByType('label').find(node => node.children[0] === label).findByType('select');
          control.props.onChange({ target: { value } });
        });
      }
    }
    if (pick) await act(async () => { await button('选择媒体文件…').props.onClick(); });
    const checkbox = () => tree.root.findAllByType('input').find(node =>
      node.props.type === 'checkbox' && node.parent.children.includes('安全时自动送回'));
    if (uncheck) await act(async () => { checkbox().props.onChange({ target: { checked: false } }); });
    assert.equal(checkbox().props.checked, !pick && !uncheck && !legacy);
    assert.equal(checkbox().props.disabled, pick || legacy);
    const generate = button(outputChoice ? '识别并翻译' : '生成字幕');
    assert.equal(generate.props.disabled, false);
    await act(async () => { await generate.props.onClick(); });
    assert.equal(starts.length, 1);
    assert.equal(preparedGenerationRequest, starts[0].requestId);
    assert.equal(starts[0].mediaPath, movie.filePath);

    if (capabilityLost) safe = false;
    if (newRevision) revision = 'different-document-revision';
    if (cancelled) await act(async () => { await button('取消处理').props.onClick(); });
    await act(async () => {
      const released = new Promise((resolve, reject) => {
        const timeout = setTimeout(() => reject(Error('Terminal handling did not release media')), 3000);
        terminalRelease = () => { clearTimeout(timeout); resolve(); };
      });
      global.openccFixtureEvent({ payload: {
        kind: 'terminal', requestId: starts[0].requestId,
        result: outputChoice ? {
          status: 'succeeded',
          transcript: { segments: [{ ...cues[0], text: 'Translation' }], originalSegments: [{ ...cues[0], cueId: 'cue-1', text: 'Translation' }] },
          sourceTranscript: { segments: cues, originalSegments: [{ ...cues[0], cueId: 'cue-1' }] },
        } : { status: 'succeeded', transcript: { segments: cues } },
      } });
      await released;
    });
    assert.equal(applies.length, Number(expectAuto), 'Unexpected automatic return after generation');
    assert.equal(cancels.length, Number(cancelled));
    if (legacy) assert.equal(button('回填当前窗口（可撤销，需另存）'), undefined);
    if (expectManual) {
      const fill = button('回填当前窗口（可撤销，需另存）');
      assert.equal(fill.props.disabled, false);
      await act(async () => { await fill.props.onClick(); });
      assert.equal(applies.length, 1);
    }
    if (applies.length) {
      assert.equal(applies[0].target, target);
      const expected = outputChoice === 'output' ? [{ ...cues[0], text: 'Translation' }] : cues;
      assert.deepEqual(applies[0].transcript.segments, expected);
    }
  } finally {
    if (tree) await act(async () => { tree.unmount(); });
  }
}

async function main() {
  global.localStorage = { getItem: () => null, setItem() {} };
  global.document = { documentElement: {}, getElementById: () => null };
  const App = await loadApp();
  for (const [name, fixture] of Object.entries({
    'translation selection fills only translated text': { outputChoice: 'output', expectAuto: true },
    'source chosen before submit returns original text': { outputChoice: 'source', expectAuto: true },
    'unchecked in a blank host before Choose media prepares it': { pick: true, expectManual: true },
    'checked and enabled by default in a safe host': { expectAuto: true },
    'explicitly unchecked with existing media': { uncheck: true, expectManual: true },
    'latest host revokes automatic apply while keeping manual Fill': { capabilityLost: true, expectManual: true },
    'latest source revision no longer matches': { newRevision: true },
    'cancel accepted before a late successful result': { cancelled: true },
    'legacy SE capability keeps a generated preview and no current-document Fill': { legacy: true },
  })) {
    await exercise(App, fixture);
    console.log('PASS ' + name);
  }
}

main().catch(error => { console.error(error); process.exitCode = 1; });
