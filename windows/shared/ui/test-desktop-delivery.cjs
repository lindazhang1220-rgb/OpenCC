const assert = require('node:assert/strict');
const Module = require('node:module');
const path = require('node:path');
const esbuild = require('esbuild');
const React = require('react');
const { create, act } = require('react-test-renderer');

async function run() {
  const entry = path.resolve(process.argv[2] ?? path.join(__dirname, 'src/desktop-delivery.jsx'));
  const bundle = await esbuild.build({
    entryPoints: [entry], bundle: true, platform: 'node', format: 'cjs',
    external: ['react'], write: false,
  });
  const virtual = path.join(__dirname, 'desktop-delivery-fixture.cjs');
  const component = new Module(virtual, module);
  component.filename = virtual;
  component.paths = Module._nodeModulePaths(__dirname);
  component._compile(bundle.outputFiles[0].text, virtual);
  const { DesktopDelivery } = component.exports;
  const media = 'D:/fixture.mp4';
  const transcript = {
    segments: [{ start: 0, end: 1, text: 'fixture' }],
    inputIdentity: { sourceSessionId: 'session', normalizedSha256: 'a'.repeat(64) },
  };
  const result = { requestId: 'result', source: { visible: { media: { filePath: media } } },
    choice: 'output', variants: { output: transcript } };
  const supported = entry.includes(path.join('macos', 'shared'))
    ? ['AutoSubs','Subtitle Edit','Buzz','Aegisub','VLC','IINA']
    : ['AutoSubs','Subtitle Edit','Buzz','Aegisub','VLC','PotPlayer'];
  const calls = [];
  let targets = [];
  let acknowledged = null;
  const invoke = async (cmd, payload) => {
    calls.push({cmd, payload});
    if (cmd === 'list_desktop_targets') {
      assert.equal(payload.path, media);
      return targets;
    }
    assert.equal(cmd, 'send_desktop_result');
    assert.equal(payload.path, media);
    assert.equal(payload.transcript, transcript);
    return { status: 'loaded', host: 'Subtitle Edit' };
  };
  function Fixture() {
    const [selection, setSelection] = React.useState(null);
    return React.createElement(DesktopDelivery, {
      t: String, invoke, result, blocked: false, selection, onSelect: setSelection,
      allowOtherWindows: true, showScan: true, onDelivered: id => { acknowledged = id; },
    });
  }
  let tree;
  try {
    await act(async () => { tree = create(React.createElement(Fixture)); });
    const button = label => tree.root.findAllByType('button').find(node => node.children.includes(label));
    assert.equal(button('发送到宿主').props.disabled, true);
    targets = supported.map((host, i) => ({
      id: String(i), title: 'Fixture window', host, opensMedia: true,
    }));
    await act(async () => { button('扫描宿主').props.onClick(); });
    const receiver = tree.root.findByType('select');
    assert.deepEqual(receiver.findAllByType('option').slice(1).map(option => option.children.join('').split(' · ')[0]), supported);
    assert.equal(button('发送到宿主').props.disabled, true);
    await act(async () => { receiver.props.onChange({target: {value: '1'}}); });
    assert.equal(button('发送到宿主').props.disabled, false);
    await act(async () => { await button('发送到宿主').props.onClick(); });
    assert.equal(calls.at(-1).payload.targetId, '1');
    assert.equal(acknowledged, 'result');
    assert.deepEqual(calls.map(call => call.cmd), ['list_desktop_targets','list_desktop_targets','send_desktop_result']);
    const previous = 'D:/other-video.mp4';
    targets = [{ id: 'aegisub-window-7', title: 'Existing.ass', host: 'Aegisub', replacesMedia: previous }];
    await act(async () => { button('扫描宿主').props.onClick(); });
    await act(async () => { receiver.props.onChange({ target: { value: targets[0].id } }); });
    const sends = () => calls.filter(call => call.cmd === 'send_desktop_result');
    const before = sends().length;
    await act(async () => { await button('发送到宿主').props.onClick(); });
    assert.equal(tree.root.findAllByType('dialog').length, 1);
    assert.equal(sends().length, before);
    await act(async () => { button('取消').props.onClick(); });
    assert.equal(tree.root.findAllByType('dialog').length, 0);
    assert.equal(sends().length, before);
    await act(async () => { await button('发送到宿主').props.onClick(); });
    await act(async () => { button('覆盖').props.onClick(); });
    assert.equal(sends().length, before + 1);
    assert.equal(sends().at(-1).payload.confirmedMedia, previous);
    assert.equal(sends().at(-1).payload.targetId, 'aegisub-window-7');
    console.log('PASS: scan refreshes the in-app receiver list, and sends only to the selected host.');
  } finally {
    if (tree) await act(async () => tree.unmount());
  }
}
run().catch(error => { console.error(error); process.exitCode = 1; });
