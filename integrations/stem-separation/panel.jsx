import React from 'react';

const english = {
  '质量': 'Quality', '速度': 'Speed', '设备': 'Device', '暂无可用设备': 'No devices available',
  '接收宿主': 'Destination', '选择宿主': 'Choose a host', '扫描宿主': 'Scan for hosts',
  '发送到宿主': 'Send to host', '查看发送状态': 'Check delivery status',
  '未检测到可接收分轨的宿主。': 'No open hosts can receive stems.',
  '正在发送分轨…': 'Sending stems…', '正在等待宿主确认。': 'Waiting for the host to confirm.',
  '分轨已送到所选宿主。': 'Stems sent to the selected host.',
  '宿主未接收分轨，请重新打开宿主后再试。': 'The host did not receive the stems. Reopen the host and try again.',
  '所选宿主已关闭或当前项目已更改，请重新选择。': 'The selected host has closed or the project has changed. Choose a destination again.',
  '宿主未能导入分轨。你仍可保存 WAV 文件。': 'The host could not import the stems. You can still save the WAV files.',
  '无法发送分轨。你仍可保存 WAV 文件。': 'Could not send the stems. You can still save the WAV files.',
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
  const activeModel = models.find(item => item.id === model);
  const device = activeModel?.backend ?? models[0]?.backend ?? '';
  const devices = [...new Set(models.map(item => item.backend))];
  const deviceModels = models.filter(item => item.backend === device);
  const deviceLabel = backend => ({ CPU: 'CPU', CUDA: 'GPU (CUDA)', Metal: 'GPU (Metal)' }[backend] ?? backend);
  const score = value => Number.isFinite(value) ? value.toFixed(2) : '—';
  const changeDevice = backend => {
    const matching = models.filter(item => item.backend === backend);
    const sameModel = matching.find(item => item.modelKey === activeModel?.modelKey);
    setModel(sameModel?.id ?? matching[0]?.id ?? '');
  };
  return <>
    <div className="fields">
      <label>{t('设备')}
        <select value={device} onChange={event => changeDevice(event.target.value)} disabled={busy || !devices.length}>
          {!devices.length && <option value="">{t('暂无可用设备')}</option>}
          {devices.map(backend => <option key={backend} value={backend}>{deviceLabel(backend)}</option>)}
        </select>
      </label>
      <label>{t('分离模型')}
        <select value={model} onChange={event => setModel(event.target.value)} disabled={busy || !deviceModels.length}
          aria-describedby={activeModel ? 'stem-model-scores' : undefined}>
          {!deviceModels.length && <option value="">{t('暂无可用分离模型')}</option>}
          {deviceModels.map(item => <option value={item.id} key={item.id}>
            {`${item.label} · ${t('质量')} ${score(item.accuracy)} · ${t('速度')} ${score(item.speed)}`}
          </option>)}
        </select>
        {activeModel && <span id="stem-model-scores" className="note">
          {`${t('质量')} ${score(activeModel.accuracy)} · ${t('速度')} ${score(activeModel.speed)}`}
        </span>}
      </label>
    </div>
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


function StemDelivery({ t, result, busy, onBusyChange }) {
  const [targets, setTargets] = React.useState([]);
  const [selected, setSelected] = React.useState('');
  const [pending, setPending] = React.useState(null);
  const [status, setStatus] = React.useState('');
  const invoke = window.__TAURI_INTERNALS__.invoke;
  const key = item => JSON.stringify([item.host, item.id, item.session, item.revision]);
  const target = targets.find(item => key(item) === selected);

  const scan = React.useCallback(async () => {
    try {
      const found = await invoke('list_stem_targets');
      setTargets(found);
      setSelected(current => found.some(item => key(item) === current) ? current : '');
      setStatus(current => found.length && current === '未检测到可接收分轨的宿主。' ? '' : current);
    } catch {
      setTargets([]);
      setSelected('');
    }
  }, [invoke]);

  React.useEffect(() => {
    void scan();
    const timer = setInterval(scan, 3000);
    return () => clearInterval(timer);
  }, [scan]);

  async function send() {
    const destination = pending ?? target;
    if (!destination) return;
    onBusyChange(true);
    setStatus('正在发送分轨…');
    try {
      const state = await invoke('send_stem_result', { requestId: result.id, target: destination });
      setPending(state === 'pending' ? destination : null);
      setStatus({
        applied: '分轨已送到所选宿主。',
        pending: '正在等待宿主确认。',
        expired: '宿主未接收分轨，请重新打开宿主后再试。',
        targetChanged: '所选宿主已关闭或当前项目已更改，请重新选择。',
        rejected: '宿主未能导入分轨。你仍可保存 WAV 文件。',
      }[state] ?? '无法发送分轨。你仍可保存 WAV 文件。');
      if (state === 'targetChanged' || state === 'expired') await scan();
    } catch {
      setStatus('无法发送分轨。你仍可保存 WAV 文件。');
    } finally {
      onBusyChange(false);
    }
  }

  return <>
    <div className="actions">
      <label>{t('接收宿主')}
        <select disabled={busy || !!pending || !targets.length} value={selected} onChange={event => {
          setSelected(event.target.value);
          setStatus('');
        }}>
          <option value="">{t(targets.length ? '选择宿主' : '未检测到可接收分轨的宿主。')}</option>
          {targets.map(item => <option value={key(item)} key={key(item)}>{item.host} · {item.title}</option>)}
        </select>
      </label>
      <button className="secondary" disabled={busy} onClick={scan}>{t('扫描宿主')}</button>
      <button disabled={busy || (!pending && !target) || result.needsOriginalConfirmation} onClick={send}>
        {t(pending ? '查看发送状态' : '发送到宿主')}
      </button>
    </div>
    {status && <p role="status">{t(status)}</p>}
  </>;
}

export function StemPreview({ t, result, saving, blocked, savedPath, onSave, onClose, onKeepOriginal }) {
  const [sending, setSending] = React.useState(false);
  const names = Object.fromEntries([...namedStems, ['other', '其他（Other）']]);
  const base = window.__TAURI_INTERNALS__.convertFileSrc(result.id, 'opencc-stem');
  return <section className="stem-preview" aria-label={t('分离结果')}>
    <div className="stem-preview-heading">
      <h2>{t('分离结果')}</h2>
      <span>{result.tracks.length} {t('轨')} · {result.audio.sampleRate / 1000} kHz</span>
    </div>
    <div className="stem-track-list">
      {result.tracks.map(track => <React.Fragment key={track.id}>
        <strong>{t(names[track.id] ?? track.id)}</strong>
        <audio key={result.id + track.id} aria-label={t(names[track.id] ?? track.id)}
          controls preload="metadata" src={base + '/' + track.id} />
      </React.Fragment>)}
    </div>
    {result.needsOriginalConfirmation && <p role="alert">{t('48 kHz 超分失败。所有分轨仍以原始 44.1 kHz 保留。')}</p>}
    <StemDelivery key={result.id} t={t} result={result} busy={blocked || sending} onBusyChange={setSending} />
    <div className="actions">
      {result.needsOriginalConfirmation && <button disabled={blocked} onClick={onKeepOriginal}>{t('保留 44.1 kHz 分轨')}</button>}
      <button disabled={blocked || saving || result.needsOriginalConfirmation} onClick={onSave}>{t('保存 WAV 分轨')}</button>
      <button className="secondary" disabled={blocked || saving || sending} onClick={onClose}>{t('关闭分离结果')}</button>
    </div>
    {savedPath && <p role="status"><bdi>{savedPath}</bdi></p>}
  </section>;
}
