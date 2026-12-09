import {availableProcessingBackends} from '../../../../integrations/processing-device.mjs';
import React from 'react';
import { languages, patchSettings, policy, translationScopes, selectedTranslationAvailability, usesWhisperNativeTimestamps,
  sameTranslationLanguage, sameTranslationLanguageMessage } from './settings-selection.mjs';
const formatScore = score => Number.isFinite(score) ? score.toFixed(2) : '—';
const rating = (name, score) => Number.isFinite(score) ? ` · ${name} ${formatScore(score)}` : '';
const modelRatingDetail=(m,t)=>`${m.label}${rating(t('质量'),m.accuracy)}${rating(t('速度'),m.speed)} · ${t('质量与速度使用原目录的参考评分。模型首次使用时按已配置的资源路径准备。')}${Number.isFinite(m.speedBasis?.rtf) ? ` · ${m.speedBasis.platform} · RTF ${m.speedBasis.rtf.toFixed(6)}` : ''}`;
const modelRatingAccessible=(m,t)=>`${m.label}, ${t('质量')}: ${formatScore(m.accuracy)}, ${t('速度')}: ${formatScore(m.speed)}`;
const modelLabel = (m, t, hint) => {
  const unavailable = m.state === 'unavailable' || m.eligible === false;
  const availability = unavailable ? (hint ? ` · ${hint}` : t(' · 不可用')) : '';
  return `${m.label}${rating(t('质量'), m.accuracy)}${rating(t('速度'), m.speed)}${availability}`;
};

function cudaSourceLanguageHint(model, language, deliveredModels) {
  const route = model.asrRoute;
  if (model.eligible !== false || model.state === 'unavailable' || route?.backend !== 'cuda'
    || !deliveredModels.has(model.id) || !route.subtitleSources.length) return '';
  if (language === 'auto') return route.autoSubtitle ? '' : '请手动选择支持的源语言';
  return route.subtitleSources.includes(language) ? '' : '所选源语言不支持字幕';
}

const unavailableSelection = 'unavailable-model';
const pickerValue = (modelId, output) =>
  modelId && output && !output.models.some(model => model.id === modelId) ? unavailableSelection : modelId;

export function SettingsPanel({ t = value=>value, runtime, settings, setSettings, plan, busy, mode, setMode, hostSnapshot, scope, setScope, source, stemSettings, stemModeLabel = "Stem Separation" }) {
  const update = (key, value) => setSettings((s) => patchSettings(s, key, value));
  const matchingSourceAndTarget = sameTranslationLanguage(settings);
  const choice = (key, value) => update(key, value ? policy({ kind: 'choice', action: 'manual', modelId: value }) : { modelId: null, origin: 'automatic' });
  const deliveredCudaAsr = new Set((runtime?.profiles ?? []).filter(profile => profile.task === 'asr'
    && profile.backend === 'cuda' && profile.accepted === true && profile.delivery_ready === true
    && profile.product_available !== false).map(profile => profile.model_id));
  const selectModel = (label, key, output) => {
    const deviceHint = key === 'asrChoice' ? plan.asrDeviceHint : null;
    const savedId = (output?.resolution?.eligible && output.resolution.origin === 'automatic') || settings[key]?.origin === 'automatic' ? '' : settings[key]?.modelId ?? '';
    const value = pickerValue(savedId, output);
    const selected = output?.models.find(model => model.id === (value || output.resolution?.modelId || output.defaultId));
    const activeRatings = [['质量', selected?.accuracy], ['速度', selected?.speed]]
      .filter(([, score]) => Number.isFinite(score));
    const languageHints = new Map();
    if (key === 'asrChoice') {
      for (const model of output?.models ?? []) {
        const reason = cudaSourceLanguageHint(model, settings.language, deliveredCudaAsr);
        if (reason) languageHints.set(model, reason);
      }
    }
    const automaticSource = settings.language === 'auto';
    const hintedModels = automaticSource ? [...languageHints.keys()] : selected && languageHints.has(selected) ? [selected] : [];
    const hintId = deviceHint ? 'asr-device-hint' : hintedModels.length ? 'asr-source-language-hint' : undefined;
    return <div>
      <label>{t(label)}<select value={value} onChange={e => choice(key, e.target.value)} disabled={busy || !output} aria-describedby={hintId}>
        <option value="">{t('推荐（')}{output?.defaultId ?? t('尚无可用推荐')}）</option>
        {value === unavailableSelection && <option value={unavailableSelection} disabled>
          {t(key === 'asrChoice' ? '请选择当前语言和设备可用的识别模型' : '请选择当前语言组合和设备可用的翻译模型')}
        </option>}
        {output?.models.map(model => {
          const reason = languageHints.get(model);
          const hint = reason ? t(reason) : '';
          const detail = hint ? ` · ${hint}` : '';
          return <option key={model.id} value={model.id} disabled={model.state === 'unavailable' || model.eligible === false}
            title={modelRatingDetail(model, t) + detail} aria-label={modelRatingAccessible(model, t) + detail}>
            {modelLabel(model, t, hint)}
          </option>;
        })}
      </select></label>
      {deviceHint && <p id={hintId} className="note" role="status">{t(deviceHint.reason)}</p>}
      {!deviceHint && hintId && <p id={hintId} className="note" role="status">
        <span>{hintedModels.map(model => model.label).join(', ')}</span>
        {' · '}{t(automaticSource ? '需要指定源语言' : '所选源语言不支持字幕')}
        {' · '}{t('请手动选择支持的源语言')}
      </p>}
      {activeRatings.length > 0 && <div className="model-ratings" role="group" aria-label={modelRatingAccessible(selected, t)}>
        {activeRatings.map(([name, score]) => <span key={name} aria-hidden="true">{t(name)} {formatScore(score)}</span>)}
      </div>}
    </div>;
  };
  const backends = availableProcessingBackends(runtime, mode === 'existing' ? 'mt' : 'asr');
  const scopes = translationScopes(hostSnapshot);
  const nativeWhisperTiming = mode === 'generate' && settings.enableGpu
    && usesWhisperNativeTimestamps(runtime, plan.asr);
  const selectedAvailability = selectedTranslationAvailability(hostSnapshot, source);
  const diarValue = pickerValue(settings.auxiliaryChoices.diar.origin === 'automatic' ? '' : settings.auxiliaryChoices.diar.modelId ?? '', plan.diar);
  const taskSelect = <label>{t("\u5904\u7406\u65B9\u5F0F")}<select value={mode === 'stems' ? 'stems' : mode === 'existing' ? 'existing' : settings.translate ? 'both' : 'asr'} onChange={(e) => {if (e.target.value === 'stems') setMode('stems');else if (e.target.value === 'existing') setMode('existing');else {setMode('generate');update('translate', e.target.value === 'both');}}} disabled={busy}>
      <option value="asr">{t("\u4EC5\u8BC6\u522B")}</option><option value="both">{t("\u8BC6\u522B\u540E\u7FFB\u8BD1")}</option>{source !== 'Buzz' && <option value="existing" disabled={!hostSnapshot?.capabilities?.translate}>{t("\u7FFB\u8BD1\u5DF2\u6709\u5B57\u5E55")}{!hostSnapshot?.capabilities?.translate ? t("\uFF08\u5F53\u524D\u6587\u6863\u4E0D\u53EF\u7528\uFF09") : source === 'AutoSubs' ? t("\uFF08\u521B\u5EFA\u65B0\u6587\u6863\uFF0C\u539F\u6587\u6863\u4FDD\u7559\uFF09") : ''}</option>}
      <option value="stems">{stemModeLabel}</option>
    </select></label>;
  if (mode === 'stems') return <section className="settings"><div className="fields">{taskSelect}</div>{stemSettings}</section>;
  return <section className="settings"><h2>{t("\u6A21\u578B\u4E0E\u5904\u7406\u8BBE\u7F6E")}</h2><div className="fields">
    {taskSelect}
    {mode === 'existing' && <div><label>{t("\u7FFB\u8BD1\u8303\u56F4")}<select value={scope} onChange={(e) => setScope(e.target.value)} disabled={busy} aria-describedby={selectedAvailability === 'selection-required' ? 'selected-translation-guidance' : undefined}><option value="all" disabled={!scopes.includes('all')}>{t("\u5168\u90E8\u5B57\u5E55")}</option><option value="selected" disabled={selectedAvailability !== 'available'}>{t("\u9009\u4E2D\u5B57\u5E55")}{selectedAvailability !== 'unsupported' ? '' : t("\uFF08\u5F53\u524D\u5BBF\u4E3B\u4E0D\u652F\u6301\uFF09")}</option></select></label>
      {selectedAvailability === 'selection-required' && <p id="selected-translation-guidance" className="note" role="status">{t('请先在编辑器中选择要翻译的正文字幕行。')}</p>}
    </div>}
    <label>{t("\u8BBE\u5907")}<select value={settings.enableGpu ? 'gpu' : 'cpu'} onChange={(e) => update('enableGpu', e.target.value === 'gpu')} disabled={busy || !runtime}>
      <option value="cpu" disabled={!backends.includes('cpu')}>CPU</option><option value="gpu" disabled={!backends.some((x) => x !== 'cpu')}>GPU{backends.some((x) => x !== 'cpu') ? ` (${backends.filter((x) => x !== 'cpu').join(', ')})` : t("\uFF08\u4E0D\u53EF\u7528\uFF09")}</option>
    </select></label>
    <label>{t("\u6E90\u8BED\u8A00")}<select value={settings.language} onChange={(e) => update('language', e.target.value)} disabled={busy}>{languages.source.map((l) => <option key={l.value} value={l.value}>{t.languageLabel?t.languageLabel(l):l.label}</option>)}</select></label>
    {mode === 'generate' && selectModel(t("\u8BC6\u522B\u6A21\u578B"), 'asrChoice', plan.asr)}
    {(mode === 'existing' || settings.translate) && <>
      <label>{t('目标语言')}<select value={settings.targetLanguage} onChange={(e) => update('targetLanguage', e.target.value)}
        disabled={busy} aria-describedby={matchingSourceAndTarget ? 'translation-language-guidance' : undefined}>
        {languages.target.map((language) => <option key={language.value} value={language.value}
          disabled={language.value === settings.language}>
          {t.languageLabel ? t.languageLabel(language) : language.label}
        </option>)}
      </select></label>
      {matchingSourceAndTarget
        ? <p id="translation-language-guidance" className="note" role="status">{t(sameTranslationLanguageMessage)}</p>
        : !plan.speechTranslation && selectModel(t('翻译模型'), 'translationChoice', plan.mt)}
    </>}
    {mode === 'generate' && <>
    <label>{t("\u5B57\u5E55\u5BC6\u5EA6")}<select value={settings.textDensity} onChange={(e) => update('textDensity', e.target.value)} disabled={busy}>{[['less', t("\u8F83\u5C11")], ['standard', t("\u6807\u51C6")], ['more', t("\u8F83\u591A")], ['single', t("\u5355\u8BCD")], ['custom', t("\u81EA\u5B9A\u4E49")]].map(([v, n]) => <option key={v} value={v}>{t(n)}</option>)}</select></label>
    <label>{t("\u6BCF\u6761\u5B57\u5E55\u6700\u591A\u884C\u6570")}<input type="number" min="1" max="4" value={settings.maxLinesPerSubtitle} onChange={(e) => update('maxLinesPerSubtitle', Number(e.target.value))} disabled={busy} /></label>
    {settings.textDensity === 'custom' && <><label>{t("\u81EA\u5B9A\u4E49\u5355\u4F4D")}<select value={settings.customDensityUnit} onChange={(e) => update('customDensityUnit', e.target.value)} disabled={busy}><option value="words">{t("\u8BCD")}</option><option value="chars">{t("\u5B57\u7B26")}</option></select></label><label>{t("\u6BCF\u884C\u4E0A\u9650")}<input type="number" min="1" max="200" value={settings.customDensityUnit === 'chars' ? settings.customMaxCharsPerLine : settings.customMaxWordsPerLine} onChange={(e) => update(settings.customDensityUnit === 'chars' ? 'customMaxCharsPerLine' : 'customMaxWordsPerLine', Number(e.target.value))} disabled={busy} /></label></>}
    <label>{t("\u6587\u5B57\u5927\u5C0F\u5199")}<select value={settings.textCase} onChange={(e) => update('textCase', e.target.value)} disabled={busy}><option value="none">{t("\u4FDD\u6301\u539F\u6837")}</option><option value="uppercase">{t("\u5927\u5199")}</option><option value="lowercase">{t("\u5C0F\u5199")}</option><option value="titlecase">{t("\u6807\u9898\u5F0F")}</option></select></label>
    <label className="check"><input type="checkbox" checked={settings.enableVad} onChange={(e) => update('enableVad', e.target.checked)} disabled={busy} />{t("\u8BED\u97F3\u6D3B\u52A8\u68C0\u6D4B")}</label>
    {plan.subtitleAlignmentRequired ? <p className="note" id="required-subtitle-alignment" role="status">
      {t('强制对齐')}{' · '}{t('当前路线需要此步骤，首次使用可能下载资源。')}
    </p> : <label className="check"><input type="checkbox" checked={!nativeWhisperTiming && settings.enableForcedAlignment}
      onChange={nativeWhisperTiming ? undefined : (e) => update('enableForcedAlignment', e.target.checked)}
      disabled={busy || nativeWhisperTiming} aria-describedby={nativeWhisperTiming ? 'whisper-native-timing' : undefined} />{t('强制对齐')}</label>}
    {nativeWhisperTiming && !plan.subtitleAlignmentRequired && <p id="whisper-native-timing" className="note" role="status">{t('此配置使用 Whisper 原生时间戳。')}</p>}
    <label className="check"><input type="checkbox" checked={settings.enableDiarize} onChange={(e) => update('enableDiarize', e.target.checked)} disabled={busy || !hostSnapshot?.capabilities?.diarization && !settings.enableDiarize} />{t("\u8BF4\u8BDD\u4EBA\u5206\u79BB")}{hostSnapshot?.capabilities?.diarization ? '' : t("\uFF08\u5F53\u524D\u5BBF\u4E3B\u4E0D\u53EF\u7528\uFF09")}</label>
    {settings.enableDiarize && <><label>{t("\u8BF4\u8BDD\u4EBA\u6A21\u578B")}<select value={diarValue} onChange={(e) => update('auxiliaryChoices', { ...settings.auxiliaryChoices, diar: e.target.value ? policy({ kind: 'choice', action: 'manual', modelId: e.target.value }) : { modelId: null, origin: 'automatic' } })} disabled={busy || !plan.diar}><option value="">{t("\u63A8\u8350\uFF08")}{plan.diar?.defaultId ?? t("\u6682\u4E0D\u53EF\u7528")}）</option>{diarValue === unavailableSelection && <option value={unavailableSelection} disabled>{t('请选择当前设备可用的说话人模型')}</option>}{plan.diar?.models.map((m) => <option key={m.id} value={m.id} disabled={m.state === 'unavailable'} title={modelRatingDetail(m,t)} aria-label={modelRatingAccessible(m,t)}>{modelLabel(m,t)}</option>)}</select></label><label>{t("\u6700\u591A\u8BF4\u8BDD\u4EBA\u6570\uFF080 \u4E3A\u81EA\u52A8\uFF09")}<input type="number" min="0" max="20" value={settings.maxSpeakers ?? 0} onChange={(e) => update('maxSpeakers', Number(e.target.value) || null)} disabled={busy} /></label></>}
    <label className="check"><input type="checkbox" checked={settings.removePunctuation} onChange={(e) => update('removePunctuation', e.target.checked)} disabled={busy} />{t("\u79FB\u9664\u6807\u70B9")}</label>
    <label className="check"><input type="checkbox" checked={settings.enableCensor} onChange={(e) => update('enableCensor', e.target.checked)} disabled={busy} />{t("\u5C4F\u853D\u6307\u5B9A\u8BCD")}</label>
    {settings.enableCensor && <label>{t("\u5C4F\u853D\u8BCD\uFF08\u6BCF\u884C\u4E00\u4E2A\uFF09")}<textarea rows="3" value={(settings.censoredWords ?? []).join('\n')} onChange={(e) => update('censoredWords', e.target.value.split('\n'))} disabled={busy} /></label>}
    <label>{t("\u8BC6\u522B\u63D0\u793A\u8BCD")}<input value={settings.customPrompt} onChange={(e) => update('customPrompt', e.target.value)} disabled={busy} /></label></>}
    </div><p className="note">{t("\u8D28\u91CF\u4E0E\u901F\u5EA6\u4F7F\u7528\u539F\u76EE\u5F55\u7684\u53C2\u8003\u8BC4\u5206\u3002\u6A21\u578B\u9996\u6B21\u4F7F\u7528\u65F6\u6309\u5DF2\u914D\u7F6E\u7684\u8D44\u6E90\u8DEF\u5F84\u51C6\u5907\u3002")}{mode === 'existing' && source === 'AutoSubs' ? t("\u8BD1\u6587\u4F1A\u4FDD\u5B58\u4E3A\u65B0\u6587\u6863\uFF0C\u539F\u6587\u6863\u4FDD\u7559\u5728\u5386\u53F2\uFF1B\u8BCD\u7EA7\u65F6\u95F4\u6839\u636E\u539F\u5B57\u5E55\u533A\u95F4\u63D2\u503C\u3002") : ''}</p>
    {[...(plan.asr?.models ?? []).filter((m) => m.eligible), ...(plan.mt?.models ?? []).filter((m) => m.state !== 'unavailable')].some((m) => m.accuracy == null || m.speed == null) && <p role="alert">{t("\u90E8\u5206\u53EF\u7528\u6A21\u578B\u7F3A\u5C11\u5DF2\u7ED1\u5B9A\u7684\u8D28\u91CF\u6216\u901F\u5EA6\u53C2\u8003\uFF0C\u9700\u8865\u9F50\u76EE\u5F55\u4F9D\u636E\u3002")}</p>}
    {plan.error && !plan.asrDeviceHint && <p role="status">{t(plan.error)}</p>}</section>;
}
