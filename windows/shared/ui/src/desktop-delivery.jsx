import React, { useEffect, useRef, useState } from 'react';

export const ORIGINAL_RECEIVER = 'original';

export function DesktopDelivery({
  t, invoke, result, mediaPath, blocked, selection, onSelect,
  originalHost, originalActionLabel, originalActionClassName, canReturnOriginal, onReturnOriginal, allowOtherWindows, onDelivered, showScan,
}) {
  const [discovery, setDiscovery] = useState(null);
  const [scanId, setScanId] = useState(0);
  const requestedScan = useRef(null);
  const [sending, setSending] = useState(false);
  const [replacement, setReplacement] = useState(null);
  const dialog = useRef(null);
  useEffect(() => {
    if (replacement) dialog.current?.showModal();
  }, [replacement]);
  const [status, setStatus] = useState(null);
  const resultPath = result?.source?.visible?.media?.filePath;
  const path = result ? resultPath : mediaPath;
  const transcript = result?.variants?.[result.choice];
  const canDiscover = allowOtherWindows && Boolean(path) && !result?.attempted && !result?.applied;

  useEffect(() => {
    if (!canDiscover) return;
    let disposed = false;
    let pending = false;
    async function refresh() {
      if (pending) return;
      pending = true;
      let targets = [], failure;
      try { targets = await invoke('list_desktop_targets', { path }); } catch (error) { failure = error; }
      pending = false;
      if (disposed) return;
      setDiscovery({ path, targets });
      if (requestedScan.current === path) {
        requestedScan.current = null;
        setStatus(failure ? { path, text: String(failure) } : null);
      }
    }
    void refresh();
    const timer = setInterval(refresh, 1600);
    return () => { disposed = true; clearInterval(timer); };
  }, [canDiscover, invoke, path, scanId]);

  const alternatives = canDiscover && discovery?.path === path ? discovery.targets : [];
  const chosenId = selection && selection.path === path ? selection.id : null;
  const defaultId = originalHost ? ORIGINAL_RECEIVER : alternatives.length === 1 ? alternatives[0].id : '';
  const options = originalHost ? [{ id: ORIGINAL_RECEIVER, label: `${originalHost} · ${t('发起窗口')}` }] : [];
  for (const item of alternatives) {
    const duplicate = alternatives.some(other => other.id !== item.id && other.host === item.host && other.title === item.title);
    options.push({ ...item, label: `${item.host} · ${item.opensMedia ? t('在播放器打开当前媒体') : item.title}${duplicate ? ` · ${(item.window || item.id.slice(0, 6))}` : ''}` });
  }
  const target = options.find(item => item.id === (chosenId ?? defaultId));
  const alreadyDelivered = target && result?.deliveredTargets?.includes(target.id);
  const maySend = Boolean(target && !alreadyDelivered && transcript && !result?.applied && !result?.alignmentError && !blocked && !sending &&
    (target.id === ORIGINAL_RECEIVER ? canReturnOriginal : resultPath && !result.attempted));

  async function send(confirmed = null) {
    if (!maySend) return;
    if (confirmed && (confirmed.id !== target.id || confirmed.media !== target.replacesMedia ||
        confirmed.path !== resultPath || confirmed.request !== result.requestId)) return;
    if (target.replacesMedia && !confirmed) {
      setReplacement({ id: target.id, media: target.replacesMedia, label: target.label, path: resultPath, request: result.requestId });
      return;
    }
    if (target.id === ORIGINAL_RECEIVER) {
      await onReturnOriginal();
      return;
    }
    setSending(true);
    try {
      const sourceSha256 = result.preparedAudio?.sourceSha256 ?? transcript.inputIdentity?.normalizedSha256 ?? null;
      const translated = result.translated && result.choice === 'output';
      const reply = await invoke('send_desktop_result', {
        targetId: target.id, path: resultPath, transcript, sourceSha256, translated, preparedAudio: result.preparedAudio ?? null,
        confirmedMedia: confirmed?.media ?? null,
      });
      if (reply?.status !== 'loaded' && reply?.status !== 'sent') throw new Error(t('宿主未确认字幕已经载入。'));
      onDelivered(result.requestId, target.id);
      setStatus({ path, text: t(reply.host === 'Aegisub' ? '字幕已加入所选 Aegisub 文档。请保存文档以保留字幕。' : reply.status === 'sent' ? '字幕文件已发送到所选播放器。' : '字幕已载入所选宿主。') });
    } catch (error) {
      setStatus({ path, text: String(error) });
    } finally {
      setSending(false);
    }
  }

  function scanHosts() {
    if (!canDiscover) {
      setStatus(path ? null : { path, text: t('请先选择媒体文件') });
      return;
    }
    requestedScan.current = path;
    setStatus(null);
    setScanId(value => value + 1);
  }

  const useOriginalAction = result && canReturnOriginal && !result.applied && target?.id === ORIGINAL_RECEIVER;
  return <div className="desktop-delivery-controls result-preview-actions" role="group" aria-label={t('发送到宿主')}>
    <label>{t('接收窗口')}
      <select value={target?.id ?? ''} disabled={blocked || sending || options.length === 0}
        onChange={event => {
          const id = event.target.value || null;
          setStatus(null);
          onSelect({ path, id });
        }}>
        <option value="">{t('选择宿主窗口')}</option>
        {options.map(option => <option key={option.id} value={option.id}>{option.label}</option>)}
      </select>
    </label>
    {!options.length && path && !result?.applied && <p className="note">{t('当前没有可以接收此结果的宿主窗口。')}</p>}
    <div className="actions">
      <button className={target?.id === ORIGINAL_RECEIVER ? originalActionClassName : undefined}
        disabled={!maySend} onClick={() => send()}>
        {useOriginalAction ? originalActionLabel : t('发送到宿主')}
      </button>
      {showScan && <button className="secondary" disabled={blocked || sending} onClick={scanHosts}>{t('扫描宿主')}</button>}
    </div>
    {replacement && <dialog ref={dialog} aria-label={t('覆盖媒体和字幕？')} onCancel={() => setReplacement(null)}>
      <h2>{t('覆盖媒体和字幕？')}</h2>
      <p>{replacement.label}</p>
      <p>{t('宿主当前媒体')}<br />{replacement.media}</p>
      <p>{t('即将发送的媒体')}<br />{replacement.path}</p>
      <p>{t('覆盖将替换此窗口中的媒体和字幕。未保存的字幕更改可能丢失。')}</p>
      <div className="actions">
        <button autoFocus onClick={() => setReplacement(null)}>{t('取消')}</button>
        <button onClick={() => { setReplacement(null); void send(replacement); }}>{t('覆盖')}</button>
      </div>
    </dialog>}
    {status && status.path === path && <p role="status">{status.text}</p>}
  </div>;
}
