const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const Module = require('node:module');
const esbuild = require('esbuild');
const React = require('react');
const { renderToStaticMarkup } = require('react-dom/server');

async function main() {
  const { buildPlan, policy, restoreSettings } = await import('./src/settings-selection.mjs');
  const { createUiTranslator } = await import('./src/ui-locale.mjs');
  const runtime = JSON.parse(fs.readFileSync(path.join(__dirname, 'test-runtime-status.fixture.json'), 'utf8'));
  const bundled = esbuild.buildSync({
    entryPoints: [path.join(__dirname, 'src/settings-panel.jsx')],
    bundle: true, platform: 'node', format: 'cjs', external: ['react'], write: false,
  });
  const filename = path.join(__dirname, 'settings-panel-regression.cjs');
  const compiled = new Module(filename, module);
  compiled.filename = filename;
  compiled.paths = Module._nodeModulePaths(__dirname);
  compiled._compile(bundled.outputFiles[0].text, filename);
  const { SettingsPanel } = compiled.exports;
  const { t } = createUiTranslator({ uiLocale: 'en-US' });

  function settingsView(modelId) {
    const settings = {
      ...restoreSettings({}),
      language: 'en',
      enableGpu: false,
      enableForcedAlignment: false,
      asrChoice: policy({ kind: 'choice', action: 'manual', modelId }),
    };
    const plan = buildPlan(runtime, settings, null);
    assert.equal(plan.error, null);
    assert.equal(plan.asr.resolution.modelId, modelId);
    const html = renderToStaticMarkup(React.createElement(SettingsPanel, {
      t, runtime, settings, plan, busy: false, mode: 'generate', scope: 'all', source: 'Standalone',
    }));
    return { html, plan };
  }

  const sensevoice = settingsView('sensevoice');
  assert.equal(sensevoice.plan.subtitleAlignmentRequired, true);
  assert.equal(sensevoice.plan.selection.options.enableForcedAlignment, false);
  assert.match(sensevoice.html, /id="required-subtitle-alignment"/);
  assert.match(sensevoice.html, /Resources may be downloaded on first use/);
  assert.doesNotMatch(sensevoice.html, /<input[^>]+\/?>Forced Alignment<\/label>/);

  const whisper = settingsView('large-v3-turbo');
  assert.equal(whisper.plan.subtitleAlignmentRequired, false);
  assert.doesNotMatch(whisper.html, /id="required-subtitle-alignment"/);
  assert.match(whisper.html, /<input[^>]+\/?>Forced Alignment<\/label>/);
  console.log('PASS required alignment is visible before generation; optional timing controls remain available');
}

main().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
