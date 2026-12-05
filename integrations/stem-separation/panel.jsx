import React from 'react';

const english = {
  '音轨分离': 'Stem Separation', '分离模型': 'Separation model', '暂无可用分离模型': 'No separation models available',
  '单独输出的声部': 'Export as separate tracks', '主唱': 'Lead vocals', '和声': 'Backing vocals',
  '吉他': 'Guitar', '鼓': 'Drums', '贝斯': 'Bass', '钢琴': 'Piano', '其他（Other）': 'Other',
  '未选声部自动合并到 Other。': 'Unchecked stems are combined in Other.',
  '分离结果': 'Separated stems', '轨': 'tracks', '关闭分离结果': 'Close stem results',
  '保存 WAV 分轨': 'Save WAV stems', '选择分轨保存文件夹': 'Choose a folder for the WAV stems',
  '开始分离': 'Separate', '输入音轨': 'Input audio track', '0：第一条音轨，保留左右声道': '0: First audio track with both channels',
  '正在准备分离资源…': 'Preparing separation resources…', '正在读取音轨…': 'Reading audio…',
  '正在分离音轨…': 'Separating stems…', '正在准备分轨文件…': 'Preparing stem files…',
  '已取消音轨分离。': 'Separation cancelled.', '分轨已完成。': 'Stem separation complete.',
  '48 kHz 超分': 'Enhance to 48 kHz',
  '正在执行 48 kHz 超分…': 'Enhancing stems to 48 kHz…',
  '48 kHz 超分失败。所有分轨仍以原始 44.1 kHz 保留。': '48 kHz enhancement could not finish. All original 44.1 kHz stems are still available.',
  '保留 44.1 kHz 分轨': 'Keep 44.1 kHz stems',
  '请选择分离模型与声部。': 'Choose a model and one or more stems.',
};

export function stemText(locale, text) {
  return String(locale).startsWith('zh') ? text : english[text] ?? text;
}

export const namedStems = [
  ['lead_vocals', '主唱'],
  ['backing_vocals', '和声'],
  ['guitar', '吉他'],
  ['drums', '鼓'],
  ['bass', '贝斯'],
  ['piano', '钢琴'],
];

export function StemSettings({ t, models, model, setModel, selected, setSelected, enhance, setEnhance, canEnhance, busy, error }) {
  return <>
    <label>{t('分离模型')}
      <select value={model} onChange={event => setModel(event.target.value)} disabled={busy || !models.length}>
        {!models.length && <option value="">{t('暂无可用分离模型')}</option>}
        {models.map(item => <option value={item.id} key={item.id}>
          {item.label} · {item.backend}
          {Number.isFinite(item.accuracy) ? ' · ' + t('质量') + ' ' + item.accuracy.toFixed(2) : ''}
          {Number.isFinite(item.speed) ? ' · ' + t('速度') + ' ' + item.speed.toFixed(2) : ''}
        </option>)}
      </select>
    </label>
    <label><input type="checkbox" checked={canEnhance && enhance} disabled={busy || !canEnhance}
      onChange={event => setEnhance(event.target.checked)} />{t('48 kHz 超分')}</label>
    {error && <p role="alert">{t(error)}</p>}
    <fieldset disabled={busy}>
      <legend>{t('单独输出的声部')}</legend>
      <div className="fields">
        {namedStems.map(([id, name]) => <label key={id}>
          <input type="checkbox" checked={selected.includes(id)} onChange={event =>
            setSelected(event.target.checked ? [...selected, id] : selected.filter(value => value !== id))} />
          {t(name)}
        </label>)}
      </div>
      <p>{t('未选声部自动合并到 Other。')}</p>
    </fieldset>
  </>;
}

export function StemPreview({ t, result, saving, savedPath, onSave, onClose, onKeepOriginal }) {
  const names = Object.fromEntries([...namedStems, ['other', '其他（Other）']]);
  const base = window.__TAURI_INTERNALS__.convertFileSrc(result.id, 'opencc-stem');
  return <section aria-label={t('分离结果')}>
    <h2>{t('分离结果')}</h2>
    <p>{result.tracks.length} {t('轨')} · {result.audio.sampleRate / 1000} kHz</p>
    {result.tracks.map(track => <div key={track.id}>
      <strong>{t(names[track.id] ?? track.id)}</strong>
      <audio key={result.id + track.id} aria-label={t(names[track.id] ?? track.id)}
        controls preload="none" src={base + '/' + track.id} />
    </div>)}
    {result.needsOriginalConfirmation && <p role="alert">{t('48 kHz 超分失败。所有分轨仍以原始 44.1 kHz 保留。')}</p>}
    <div className="actions">
      {result.needsOriginalConfirmation && <button onClick={onKeepOriginal}>{t('保留 44.1 kHz 分轨')}</button>}
      <button disabled={saving || result.needsOriginalConfirmation} onClick={onSave}>{t('保存 WAV 分轨')}</button>
      <button className="secondary" disabled={saving} onClick={onClose}>{t('关闭分离结果')}</button>
    </div>
    {savedPath && <p role="status"><bdi>{savedPath}</bdi></p>}
  </section>;
}
