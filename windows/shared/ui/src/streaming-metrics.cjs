// The picker and both desktop builds use the same interpretation of the published rows.
const fixedPlatforms = {
  cpu: { machine: '.4', hardware: 'i7-14700KF' },
  cuda: { machine: '.4', hardware: 'RTX 4090' },
  metal: { machine: '.21', hardware: 'Apple M5' },
};
const sha = value => typeof value === 'string' && /^[0-9a-f]{64}$/.test(value);
const nonnegative = value => Number.isFinite(value) && value >= 0;
const matched = (count, total) => Number.isInteger(count) && count > 0 && count <= total;

// Engine outputs and visible captions have different clocks. Never grant a
// host timing rank or a keep-up badge from these session measurements.
function engineReading(reference, config, device) {
  const source = reference.performanceSources?.[device];
  const expected = fixedPlatforms[device];
  const fixture = config?.engineFixture;
  const entry = config?.engineReadings?.[device];
  if (!source || !expected || source.machine !== expected.machine || source.hardware !== expected.hardware ||
      !sha(fixture?.referenceSha256) || !sha(fixture.weightsSha256) || !sha(entry?.sha256) ||
      !fixture.corpus || !fixture.language || !['controller', 'sdk'].includes(fixture.kind) ||
      !Number.isInteger(fixture.segments) || fixture.segments < 1 ||
      !(fixture.chunkMs === null || (Number.isFinite(fixture.chunkMs) && fixture.chunkMs > 0)) ||
      !nonnegative(entry.firstP50) || !nonnegative(entry.commitP50) ||
      !matched(entry.firstCount, fixture.segments) || !matched(entry.commitCount, fixture.segments) ||
      !Number.isFinite(entry.computeSeconds) || entry.computeSeconds <= 0 ||
      !Number.isFinite(fixture.seconds) || fixture.seconds <= 0) return;
  return { ...entry, corpus: fixture.corpus, sampleLanguage: fixture.language,
    rate: fixture.seconds / entry.computeSeconds, chunkSeconds: fixture.chunkMs / 1000,
    group: JSON.stringify([device, source.machine, source.hardware, fixture.referenceSha256,
      fixture.language, fixture.corpus, fixture.seconds, fixture.kind, fixture.chunkMs]) };
}

function qualityFor(config, language, nativeLocale = language) {
  const languages = config?.languages;
  if (!languages) return;
  const direct = languages[language]?.quality ?? languages[nativeLocale]?.quality;
  const pooled = direct ?? Object.values(languages).find(row =>
    row.quality?.scope === 'aggregate' && row.quality.locales?.includes(nativeLocale))?.quality;
  if (!pooled) return;
  const quality = { ...config.qualityDefaults, ...pooled };
  if (quality.scope === 'aggregate') {
    if (quality.locales ? !quality.locales.includes(nativeLocale) : !quality.aggregateLabel) return;
  } else if (quality.locale && quality.locale !== language && quality.locale !== nativeLocale) return;
  return quality;
}

// An overall publisher score has its own scope. Never return it from the
// locale lookup used for recommendations or compare it with language scores.
function displayQuality(config, language, nativeLocale) {
  const direct = qualityFor(config, language, nativeLocale);
  if (direct || !nativeLocale) return direct;
  const summary = config?.overallQuality;
  if (summary?.scope === 'aggregate' && summary.aggregateLabel && !summary.group &&
      summary.metric === 'ERROR' && nonnegative(summary.value) && summary.sourceLabel &&
      summary.measuredLanguages?.length > 1 && !summary.measuredLanguages.includes(nativeLocale))
    return summary;
}

module.exports = { fixedPlatforms, engineReading, qualityFor, displayQuality };
