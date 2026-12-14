// Fixed picker data only. Product acceptance, including actual screen timing
// and sustained playback, remains separate under V01–V09.
const fs = require('node:fs');
const path = require('node:path');
const { fixedPlatforms, engineReading, qualityFor, displayQuality } = require('./streaming-metrics.cjs');
const root = path.resolve(__dirname, '../../../../integrations/streaming');
const assets = family => require(path.join(root, family + '_resources.json')).weights;
function locales(family) {
  const raw = fs.readFileSync(path.join(root, family + '_languages.def'), 'utf8');
  const macro = new RegExp('^OPENCC_' + family.toUpperCase() + '_LANGUAGE\\("([^"]+)"', 'gm');
  const list = [...raw.matchAll(macro)].map(match => match[1]);
  if (!list.length || new Set(list).size !== list.length) throw new Error('Invalid language inventory: ' + family);
  return list;
}

function checkLiveCatalogue(reference) {
  const qwen = locales('qwen');
  const profiles = [
    ...['qwen3-asr-0.6b', 'qwen3-asr-1.7b'].map(id => [id, 'INT8', assets('qwen')[id], qwen]),
    ['nemotron-3.5-asr-streaming-0.6b', undefined, assets('nemotron'), locales('nemotron')],
    ['rumble-2-flash', 'INT8', assets('rumble'), qwen],
    ['orukeet', 'Q8_0', assets('orukeet'), ['auto']],
  ];
  const { configurations, sources } = reference;
  if (configurations.length !== profiles.length ||
      !profiles.every(([id, precision]) => configurations.filter(row =>
        row.id === id && row.precision === precision).length === 1)) {
    throw new Error('Expected five Live models with the shipped variants.');
  }
  const receipts = new Set();
  const gaps = { performance: [], quality: [], protocol: [] };
  const publisherOnly = {};
  const overallOnly = [];
  let qualityTotal = 0;
  for (const [id, , weights, languages] of profiles) {
    const model = configurations.find(row => row.id === id);
    if (model.publisherLanguages) {
      const declared = new Set(model.publisherLanguages);
      if (declared.size !== model.publisherLanguages.length || languages.some(code => !declared.has(code))) {
        throw new Error('Inconsistent published language coverage: ' + id);
      }
      publisherOnly[id] = [...declared].filter(code => !languages.includes(code));
    }
    for (const device of Object.keys(fixedPlatforms)) {
      const reading = engineReading(reference, model, device);
      if (!reading || model.engineFixture.weightsSha256 !== weights.sha256 || receipts.has(reading.sha256)) {
        gaps.performance.push(id + '/' + device);
      } else receipts.add(reading.sha256);
    }
    for (const language of languages) {
      qualityTotal++;
      const q = displayQuality(model, language, language);
      const overall = q && q === model.overallQuality;
      if (overall) overallOnly.push(id + '/' + language);
      if (!Number.isFinite(q?.value) || q.value < 0 || !['WER', 'CER', 'ERROR'].includes(q.metric) ||
          !q.sourceLabel || !q.mode || !sources?.[q.source]?.startsWith('https://') ||
          (overall && (q.mode !== 'publisher' || !q.corpus || !/^[0-9a-f]{64}$/.test(q.sourceSha256) ||
            new Set(q.measuredLanguages).size !== q.measuredLanguages.length ||
            q.measuredLanguages.some(code => !qualityFor(model,code)))) ||
          (q.weightsSha256 && q.weightsSha256 !== weights.sha256)) {
        gaps.quality.push(id + '/' + language);
      } else if (!overall && (!q.group || !q.corpus)) {
        // A publisher may provide a language value without a comparable
        // corpus. Record the missing protocol separately from display coverage.
        gaps.protocol.push(id + '/' + language);
        if (!q.section || q.mode !== 'publisher' || !/^[0-9a-f]{64}$/.test(q.sourceSha256))
          gaps.quality.push(id + '/' + language);
      }
    }
  }
  const performanceTotal = profiles.length * Object.keys(fixedPlatforms).length;
  // Published language splits are evidence, not extra forced-language routes.
  // Keep the pooled score separate; its denominator is normalized words.
  const automatic = configurations.find(model => model.id === 'orukeet');
  const splits = 'bg hr cs da nl en et fi fr de el hu it lv lt mt pl pt ro ru sk sl es sv uk'.split(' ');
  let clips = 0;
  for (const language of splits) {
    const q = qualityFor(automatic, language);
    if (q?.locale !== language || q.metric !== 'WER' || q.mode !== 'offline' ||
        q.corpus !== 'FLEURS' || q.scope === 'aggregate' ||
        !sources?.[q.source]?.includes('/' + q.revision + '/') ||
        !Number.isInteger(q.clips) || q.clips <= 0 ||
        ![q.value, q.cer].every(v => Number.isFinite(v) && v >= 0)) {
      gaps.quality.push('orukeet/' + language);
    }
    clips += q?.clips ?? 0;
  }
  if (clips !== 20146 || qualityFor(automatic, 'auto')?.clips !== clips) {
    gaps.quality.push('orukeet/fleurs-coverage');
  }
  return { models: profiles.length, performanceTotal, qualityTotal, publisherSplits: splits.length, publisherOnly,
    overallOnly, gaps, ready: !gaps.performance.length && !gaps.quality.length };
}

function checkBuild() {
  const report = checkLiveCatalogue(require('./streaming-model-reference.json'));
  if (process.argv.includes('--check-live-release')) {
    console.log(JSON.stringify({ scope: 'Live model picker data only', ...report }));
    process.exit(report.ready ? 0 : 1);
  }
}

module.exports = { checkBuild, checkLiveCatalogue };
