import React, { useEffect, useState } from 'react';
import { AppIcon, Layers, Check, ChevronDown } from './app-icons.jsx';
import reference from './streaming-model-reference.json';
import { engineReading, qualityFor, displayQuality } from './streaming-metrics.cjs';
import { resolveModelLanguage, speechLanguage } from './streaming-language.mjs';

export const streamingBackends = { cpu: 'CPU', cuda: 'GPU (CUDA)', metal: 'GPU (Metal)' };
const catalogue = new Map(reference.configurations.map(config => [config.id, config]));

// A publisher declaration can explain an unavailable route, never enable it.
export function publisherListsLanguage(id, language) {
  return catalogue.get(id)?.publisherLanguages?.includes(language) === true;
}

function rankBy(rows, score, priority) {
  let rank = 0;
  let priorValue;
  let priorPriority;
  return [...rows].sort((a, b) => priority(a) - priority(b) || score(a) - score(b)).map((row, index) => {
    const value = score(row);
    const tier = priority(row);
    if (value !== priorValue || tier !== priorPriority) rank = index + 1;
    priorValue = value;
    priorPriority = tier;
    return { ...row, rank };
  });
}

function rankComparable(rows, group, score, priority = () => 0) {
  const cohorts = new Map();
  const unmatched = [];
  for (const row of rows) {
    const key = group(row);
    if (!key) {
      unmatched.push({ ...row, comparisonGroup: null });
      continue;
    }
    if (!cohorts.has(key)) cohorts.set(key, []);
    cohorts.get(key).push({ ...row, comparisonGroup: key });
  }
  return [...cohorts.values()].flatMap(cohort => cohort.length > 1
    ? rankBy(cohort, score, priority) : cohort).concat(unmatched);
}

function visibleTiming(entry, scenario) {
  const timing = entry?.timing?.[scenario];
  return timing?.kind === 'host-visible' && timing.group ? timing : undefined;
}

const finite = value => Number.isFinite(value) && value >= 0;
const hasHostTiming = row => row.timing?.kind === 'host-visible' && row.timing.group;
const hasFirstText = row => hasHostTiming(row) && finite(row.timing.shownP90);
const hasPace = row => hasHostTiming(row) && row.timing.playbackRate === 1 && typeof row.timing.pace === 'boolean'
  && finite(row.timing.commitP90) && typeof row.timing.backlogGrowing === 'boolean'
  && typeof row.timing.tailComplete === 'boolean' && typeof row.timing.immutableCommit === 'boolean';
const keepsUp = row => row.timing.pace && !row.timing.backlogGrowing && row.timing.tailComplete
  && row.timing.immutableCommit && row.timing.eofOnlyFinalization !== true;
const hasQuality = row => finite(row.quality?.value) && row.quality.metric && row.quality.sourceLabel;

// The menu and the comparison share language eligibility. A different
// language can unlock a model, so retain its metrics and manual choice.
export function groupModelChoices(models) {
  const groups = new Map([['', []]]);
  for (const model of models) {
    const hint = model.languageHint || '';
    if (!groups.has(hint)) groups.set(hint, []);
    groups.get(hint).push(model);
  }
  return groups;
}

export function compareModelRows(models, order, language, t) {
  const groups = groupModelChoices(models);
  const options = groups.get('');
  const firstGroup = row => hasFirstText(row) ? row.timing.group : undefined;
  const paceGroup = row => hasPace(row) && keepsUp(row) ? row.timing.group : undefined;
  const qualityGroup = row => {
    if (!hasQuality(row) || !row.quality.group || !row.quality.corpus) return undefined;
    const { quality } = row;
    const locale = row.qualityLocale ?? language;
    const pooled = quality.scope === 'aggregate';
    const matches = pooled
      ? (quality.locales ? quality.locales.includes(locale) : Boolean(quality.aggregateLabel))
      : !quality.locale || quality.locale === locale || quality.locale === language;
    if (!matches) return undefined;
    return JSON.stringify([quality.group, quality.metric, pooled ? quality.locales ?? quality.aggregateLabel : quality.locale ?? locale,
      quality.corpus, quality.normalization, quality.mode ?? quality.sourceLabel, quality.chunkSeconds, quality.languageMode]);
  };
  // A different clip, chunk schedule or compute boundary is a separate cohort.
  const engineGroup = row => row.engine?.group;
  const ranked = {
    first: rankComparable(options, engineGroup, row => row.engine.firstP50),
    final: rankComparable(options, engineGroup, row => row.engine.commitP50),
    speed: rankComparable(options, engineGroup, row => -row.engine.rate),
    realtime: rankComparable(options, paceGroup, row => row.timing.commitP90, row => keepsUp(row) ? 0 : 1),
    shownP90: rankComparable(options, firstGroup, row => row.timing.shownP90),
    quality: rankComparable(options, qualityGroup, row => row.quality.value),
  };
  const available = Object.fromEntries(Object.entries(ranked).map(([key, rows]) =>
    [key, rows.some(row => row.rank !== undefined)]));
  const selectedOrder = available[order] ? order : 'catalogue';
  const rows = selectedOrder === 'catalogue'
    ? options : ranked[selectedOrder];
  const rankedGroups = new Set(rows.filter(row => row.rank !== undefined).map(row => row.comparisonGroup));
  let previousGroup;
  const ordered = rows.map(row => {
    const evidence = selectedOrder === 'quality' ? row.quality
      : ['first', 'final', 'speed'].includes(selectedOrder) ? row.engine : row.timing;
    const title = rankedGroups.size > 1 && row.rank !== undefined && row.comparisonGroup !== previousGroup
      ? (evidence.aggregateLabel ? t(evidence.aggregateLabel) : evidence.sampleLanguage
        ? t.languageLabel?.({ value: evidence.sampleLanguage, label: evidence.sampleLanguage }) : null)
      : null;
    previousGroup = row.comparisonGroup;
    return { ...row, groupTitle: title };
  });
  for (const [hint, items] of groups) {
    if (!hint) continue;
    items.forEach((row, index) => ordered.push({ ...row, groupTitle: index === 0 ? hint : null }));
  }
  return { available, selectedOrder, rows: ordered };
}

// The interface locale is independent of the speech locale and the OS language.
const format = (value, t, digits = 1) => new Intl.NumberFormat(t?.locale ?? 'en', { maximumFractionDigits: digits }).format(value);
const percent = (value, t) => new Intl.NumberFormat(t?.locale ?? 'en', {
  style: 'percent', maximumFractionDigits: 2,
}).format(value / 100);
const delay = (value, t, scenario) => t(scenario === 'microphone' ? '首段文字 {0} 秒' : '首条字幕 {0} 秒')
  .replace('{0}', format(value, t));
function qualityDescription(quality, t) {
  const value = t(quality.metric === 'CER' ? '字错率 {0}%'
    : quality.metric === 'WER' ? '词错率 {0}%' : '识别错误率 {0}%').replace('{0}%', () => percent(quality.value, t));
  if (quality.scope !== 'aggregate') return value;
  return [value, aggregateLabel(quality, t)].filter(Boolean).join(' · ');
}

function aggregateLabel(quality, t) {
  const scope = quality.locales && [...new Set(quality.locales.map(speechLanguage))].map(locale => t.languageLabel?.({value: locale, label: locale}) ?? locale).join(' / ');
  return scope ? t('{0} 合计').replace('{0}', scope) : quality.aggregateLabel ? t(quality.aggregateLabel) : '';
}

function engineSeconds(seconds, t) {
  if (!t) return format(seconds, t, 2) + ' s';
  if (!t.locale || t.locale.startsWith('zh')) return t('{0} 秒').replace('{0}', format(seconds, t, 2));
  return new Intl.NumberFormat(t.locale, {
    style: 'unit', unit: 'second', unitDisplay: 'short', maximumFractionDigits: 2,
  }).format(seconds);
}

// WebView2 may expose a definition list as just the terms. Name each
// entry from its own visible label and formatted value, including units.
function Metric({ field, label, children }) {
  const id = React.useId();
  return <div data-field={field}>
    <dt id={id} aria-labelledby={id + ' ' + id + '-value'}>{label}</dt>
    <dd id={id + '-value'} aria-hidden="true">{children}</dd>
  </div>;
}

function EngineMetrics({ engine, quality, language, languageLabel, t }) {
  const sample = engine.sampleLanguage === 'zh-CN' ? t('普通话音频')
    : engine.sampleLanguage === 'en' ? t('英语音频') : languageLabel(engine.sampleLanguage);
  const qualityScope = quality?.scope === 'aggregate' ? aggregateLabel(quality, t) : languageLabel(language);
  return <div className="engine-metrics">
    <div role="group" aria-label={sample} data-scope="performance">
      <span className="engine-sample">{sample}</span>
      <dl>
        <Metric field="first" label={t('首字延迟')}>{engineSeconds(engine.firstP50, t)}</Metric>
        <Metric field="commit" label={t('定稿延迟')}>{engine.commitP50 === 0
          ? t('段末已定稿') : engineSeconds(engine.commitP50, t)}</Metric>
        <Metric field="speed" label={t('计算速度')}><bdi dir="ltr">{format(engine.rate, t, 2)}×</bdi></Metric>
      </dl>
    </div>
    {hasQuality({ quality }) && <div role="group" aria-label={qualityScope} data-scope="quality">
      <span className="engine-sample">{qualityScope}</span>
      <dl><Metric field="quality"
        label={t(quality.metric === 'CER' ? '官方字错率' : quality.metric === 'WER' ? '官方词错率' : '错误率')}>
        <strong>{percent(quality.value, t)}</strong>
      </Metric></dl>
    </div>}
  </div>;
}

// The automatic recognizer has no forced-language selector. Keep its
// publisher's per-language scores discoverable inside the same model row.
function LanguageScores({ config, languageLabel, t }) {
  const rows = Object.entries(config.languages).flatMap(([code, entry]) => {
    const q = entry.quality;
    if (q?.metric !== 'WER' || q.locale !== code || !Number.isFinite(q.value) || !Number.isFinite(q.cer)) return [];
    return [{ code, label: languageLabel(code), wer: q.value, cer: q.cer }];
  }).sort((a, b) => a.label.localeCompare(b.label, t.locale));
  if (rows.length < 2) return null;
  return <details className="live-language-scores">
    <summary>{t('按语言查看')}<AppIcon icon={ChevronDown} /></summary>
    <p>{t('原版模型 · 离线')}</p>
    <div className="language-score-list" tabIndex={0} role="table" aria-label={t('按语言查看')}>
      <div role="row">
        <span role="columnheader">{t('源语言')}</span>
        <span role="columnheader">{t('官方词错率')}</span>
        <span role="columnheader">{t('官方字错率')}</span>
      </div>
      {rows.map(({ code, label, wer, cer }) => <div role="row" key={code} data-language={code}>
        <span role="rowheader">{label}</span>
        <span role="cell">{percent(wer, t)}</span>
        <span role="cell">{percent(cer, t)}</span>
      </div>)}
    </div>
  </details>;
}

function EngineNotes({ t }) {
  return <details className="metric-notes">
    <summary>{t('指标说明')}<AppIcon icon={ChevronDown} /></summary>
    <p>{t('首字延迟从语音片段开始计，定稿延迟从片段结束计。')}</p>
    <p>{t('计算速度为音频时长与累计计算时间之比。')}</p>
    <p>{t('字错率按字符统计，词错率按单词统计。两者不可直接比较。')}</p>
  </details>;
}

// Recommendations are not a cross-corpus ranking. First require a real
// route. Prefer observed 1x pace, then complete real-time engine coverage.
// Only compare latency numbers within the same workload and clock.
export function recommendLiveModel(models, language, device, scenario) {
  const candidates = [];
  for (const model of models) {
    const native = resolveModelLanguage(model, language);
    if (!native || !model.devices.includes(device) || model.supportsMicrophone === false) continue;
    const config = catalogue.get(model.id);
    const precision = model.precision ?? model.name?.match(/\b(INT8|BF16|Q8_0)\b/i)?.[0]?.toUpperCase();
    if (!config || (precision && config.precision && precision !== config.precision)) continue;
    const timing = visibleTiming(config.languages?.[language] ?? config.languages?.[native], scenario);
    const host = hasPace({timing});
    if ((host && !keepsUp({timing})) || timing?.eofOnlyFinalization ||
        timing?.backlogGrowing || timing?.tailComplete === false || timing?.immutableCommit === false) continue;
    const engine = engineReading(reference, config, device);
    if (!host && (!engine || engine.rate < 1)) continue;
    const full = engine && engine.firstCount === config.engineFixture.segments &&
      engine.commitCount === config.engineFixture.segments;
    const sameLanguage = engine && speechLanguage(engine.sampleLanguage) === language;
    const evidence = host ? 0 : sameLanguage ? (full ? 1 : 2) : full ? 3 : 4;
    const quality = qualityFor(config, language, native);
    candidates.push({ id: model.id, evidence, hasQuality: hasQuality({quality}),
      group: host ? timing.group : engine.group,
      final: host ? timing.commitP90 : engine.commitP50,
      first: host ? timing.shownP90 : engine.firstP50, rate: engine?.rate ?? 0 });
  }
  if (!candidates.length) return '';
  // When several incomparable fixtures qualify, prefer a group that
  // actually offers a comparison. Never let native enumeration order decide.
  const comparable = candidate => candidates.filter(row => row.evidence === candidate.evidence &&
    row.hasQuality === candidate.hasQuality && row.group === candidate.group).length;
  const best = [...candidates].sort((a,b) => a.evidence-b.evidence ||
    Number(b.hasQuality)-Number(a.hasQuality) || comparable(b)-comparable(a) ||
    a.group.localeCompare(b.group))[0];
  const peers = candidates.filter(item => item.group === best.group && item.evidence === best.evidence &&
    item.hasQuality === best.hasQuality);
  return peers.sort((a,b) => a.final-b.final || a.first-b.first || b.rate-a.rate || a.id.localeCompare(b.id))[0].id;
}

export function StreamingModelRows({ scenario, language, device, models, activeModel, recommendedModel, languageLabel = value => t.languageLabel({ value, label: value }), t }) {
  const [order, setOrder] = useState('realtime');
  const options = models.map(model => {
    const registered = catalogue.get(model.id);
    const precision = model.precision ?? model.name?.match(/\b(INT8|BF16|Q8_0)\b/i)?.[0]?.toUpperCase();
    const config = registered?.precision && precision && registered.precision !== precision ? undefined : registered;
    const entry = config?.languages?.[language];
    const resolved = resolveModelLanguage(model, language);
    const nativeLocale = resolved ?? language;
    const engine = engineReading(reference, config, device);
    return { ...model, engine, quality: displayQuality(config, language, resolved), qualityLocale: nativeLocale,
      timing: visibleTiming(entry, scenario) };
  });
  const { available, selectedOrder, rows } = compareModelRows(options, order, language, t);
  useEffect(() => { if (order !== selectedOrder) setOrder('catalogue'); }, [order, selectedOrder]);
  if (!rows.length) return null;
  // Resource selection stays usable independently of the release evidence gate.
  // Do not create empty metric cells or substitute a different precision's results.
  const showPace = rows.every(hasPace);
  const showShown = rows.every(hasFirstText);
  const showEngine = rows.some(row => row.engine);
  const showQuality = !showEngine && rows.every(hasQuality);

  return <details className="live-models">
    <summary><AppIcon icon={Layers} />{t('模型对比')}<AppIcon icon={ChevronDown} /></summary>
    <div className="live-models-heading">
      {Object.values(available).some(Boolean) && <label className="live-rank-control">{t('排序')}
        <select value={selectedOrder} onChange={event => setOrder(event.target.value)}>
          <option value="catalogue">{t('默认顺序')}</option>
          {available.realtime && <option value="realtime">{t('实时性')}</option>}
          {available.shownP90 && <option value="shownP90">{t('首条字幕')}</option>}
          {available.first && <option value="first">{t('首字延迟')}</option>}
          {available.final && <option value="final">{t('定稿延迟')}</option>}
          {available.speed && <option value="speed">{t('计算速度')}</option>}
          {available.quality && <option value="quality">{t('错误率')}</option>}
        </select>
      </label>}
    </div>
    {showEngine && <div className="engine-info"><EngineNotes t={t} /></div>}
    <div className="streaming-model-table live-model-list" role="region" aria-label={t('模型对比')}>
      <table>
        <thead className={showEngine && !showShown && !showPace ? "live-visually-hidden" : undefined}><tr>
          <th scope="col">{t('模型')}</th>
          {showPace && <th scope="col">{t('实时性')}</th>}
          {showShown && <th scope="col">{t('首字延迟')}</th>}
          {showQuality && <th scope="col">{t('错误率')}</th>}
        </tr></thead>
        <tbody>{rows.map(({ id, name, precision, engine, quality, timing, rank, comparisonGroup, groupTitle }) => {
          const row = { quality, timing };
          const pace = hasPace(row) && keepsUp(row);
          const recommended = id === recommendedModel;
          return <React.Fragment key={id}>
          {groupTitle && <tr className="live-model-group"><th colSpan={1 + Number(showPace) + Number(showShown) + Number(showQuality)}>{t(groupTitle)}</th></tr>}
          <tr data-model-id={id} data-rank={rank} data-comparison-group={comparisonGroup} data-current={id === activeModel}>
            <th scope="row">
              <div className="live-model-identity">
                {rank && <span className="live-model-rank" aria-label={t('第 {0} 名').replace('{0}', format(rank, t))}>{format(rank, t)}</span>}
                <div className="live-model-body"><span className="live-model-name">{name}</span>
                  {id === activeModel && <span className="live-selected-mark"><AppIcon icon={Check} /><span className="live-visually-hidden">{t('已选择')}</span></span>}
                  {precision && !name?.endsWith(precision) && <span className="live-precision">{precision}</span>}
                  {engine && <EngineMetrics engine={engine} quality={quality} language={language} languageLabel={languageLabel} t={t} />}
                  {language === 'auto' && quality?.scope === 'aggregate' && quality.protocol &&
                    <LanguageScores config={catalogue.get(id)} languageLabel={languageLabel} t={t} />}
                  {!engine && !showQuality && hasQuality(row) && <small>{qualityDescription(quality, t)}</small>}
                  {!showPace && hasPace(row) && <small>
                    {t(pace ? '实时' : '存在积压')}
                  </small>}
                  {!showShown && hasFirstText(row) && <small>{delay(timing.shownP90, t, scenario)}</small>}
                  {recommended && <small>{t('推荐')}</small>}
                </div>
              </div>
            </th>
            {showPace && <td data-field="realtime" data-label={t('实时性')}>
              <strong className={pace ? 'live-pace-ok' : 'live-pace-slow'}>
                {t(pace ? '实时' : '存在积压')}
              </strong>
            </td>}
            {showShown && <td data-field="shown" data-label={t('首字延迟')}>
              <strong>{delay(timing.shownP90, t, scenario)}</strong>
              {Number.isFinite(timing.commitP50) && <small>{t('约 {0} 秒定稿').replace('{0}', format(timing.commitP50, t))}</small>}
            </td>}
            {showQuality && <td data-field="quality" data-label={t('错误率')}>
              <strong>{qualityDescription(quality, t)}</strong>
            </td>}
          </tr></React.Fragment>;
        })}</tbody>
      </table>
    </div>
  </details>;
}
