const assert = require('node:assert/strict');
const Module = require('node:module');
const path = require('node:path');
const { buildSync } = require('esbuild');
const React = require('react');
const { act, create } = require('react-test-renderer');

function loadDelivery(platform) {
  const filename = path.resolve(__dirname, '..', platform, 'shared/ui/src/desktop-delivery.jsx');
  const { outputFiles } = buildSync({
    entryPoints: [filename],
    format: 'cjs',
    write: false,
  });
  const compiled = new Module(filename, module);
  compiled.filename = filename;
  compiled.paths = module.paths;
  compiled._compile(outputFiles[0].text, filename);
  return compiled.exports.DesktopDelivery;
}

async function verifySend(DesktopDelivery, host, preparedAudio, choice) {
  const filePath = '/qa/url-media/short-video.mp4';
  const normalizedSha256 = 'b'.repeat(64);
  const transcript = { inputIdentity: { normalizedSha256 } };
  const result = {
    source: { visible: { media: { filePath } } },
    variants: { [choice]: transcript },
    choice,
    translated: true,
    preparedAudio,
    requestId: 'result-1',
  };
  const receiver = { id: 'receiver-1', host, title: 'Current document' };
  const sent = [];
  const delivered = [];

  async function invoke(command, payload) {
    if (command === 'list_desktop_targets') {
      assert.deepEqual(payload, { path: filePath });
      return [receiver];
    }
    assert.equal(command, 'send_desktop_result');
    sent.push(payload);
    return { status: 'loaded', host };
  }

  let view;
  try {
    await act(async () => {
      view = create(React.createElement(DesktopDelivery, {
        t: text => text,
        result,
        invoke,
        allowOtherWindows: true,
        onDelivered: requestId => delivered.push(requestId),
      }));
    });
    const sendButton = view.root.findByType('button');
    assert.equal(sendButton.props.disabled, false);
    await act(async () => { await sendButton.props.onClick(); });
    assert.deepEqual(sent, [{
      path: filePath,
      targetId: receiver.id,
      confirmedMedia: null,
      transcript,
      sourceSha256: preparedAudio?.sourceSha256 ?? normalizedSha256,
      preparedAudio,
      translated: choice === 'output',
    }]);
    assert.deepEqual(delivered, [result.requestId]);
  } finally {
    if (view) await act(async () => { view.unmount(); });
  }
}

async function main() {
  const platforms = process.argv[2] ? [process.argv[2]] : ['windows', 'macos'];
  for (const platform of platforms) {
    assert.ok(platform === 'windows' || platform === 'macos', 'Expected windows or macos');
    const DesktopDelivery = loadDelivery(platform);
    for (const host of ['AutoSubs', 'Subtitle Edit']) {
      await verifySend(DesktopDelivery, host, { sourceSha256: 'a'.repeat(64) }, 'output');
      await verifySend(DesktopDelivery, host, null, 'source');
    }
    console.log(`PASS ${platform} desktop return keeps the verified media digest for both editors`);
  }
}

main().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
