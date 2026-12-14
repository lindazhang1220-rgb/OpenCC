import React, { useCallback, useEffect, useRef, useState } from 'react';
import { AppIcon, Download } from './app-icons.jsx';

export function ResourceSources({ t = value=>value, busy, live = false, folderPending = false, focusOnOpen = false, onSourceChange, sourcePending, onSourcePending }) {
  const [status, setStatus] = useState(null),[loading, setLoading] = useState(true),[error, setError] = useState('');
  const request = useCallback(async (mode) => {
    const writing = live && mode !== 'read';
    if (writing) onSourcePending?.(mode);
    setLoading(true);
    setError('');
    try {
      const value = await window.__TAURI_INTERNALS__.invoke('resource_sources', { mode });
      if (writing && !value.legacy && !value.unavailable && value.status?.mode !== mode) throw Error();
      setStatus(value.unavailable ? { unavailable: true } : value.legacy ? { legacy: true } : value.status);
      if (mode !== 'read' && value.status?.mode === mode) onSourceChange?.();
    } catch (reason) {
      setError(live && reason === 'LIVE_SOURCE_REOPEN_REQUIRED' ? 'reopen'
        : live && reason === 'LIVE_SOURCE_UPDATE_REQUIRED' ? 'update' : mode);
    } finally {
      setLoading(false);
      if (writing) onSourcePending?.(null);
    }
  }, [live, onSourceChange, onSourcePending]);
  useEffect(() => { void request('read'); }, [request]);
  useEffect(() => {
    if (!folderPending) setError(previous => previous === 'reopen' ? '' : previous);
  }, [folderPending]);
  const picker = useRef(null);
  const focusPending = useRef(focusOnOpen);
  useEffect(() => {
    if (loading || !focusPending.current) return;
    focusPending.current = false;
    const control = picker.current;
    const active = control?.ownerDocument?.activeElement;
    // Do not steal focus after the user has already moved into another field.
    if (!active || active.matches('dialog, .app-settings-close')) {
      (control?.disabled ? control.closest('section')?.querySelector('button:enabled') : control)?.focus();
    }
  }, [loading]);
  const mode = status?.mode ?? '';
  const unavailable = status?.unavailable || status?.legacy;
  const updateRequired = error === 'update';
  const reopen = live && (folderPending || error === 'reopen');
  return <section aria-labelledby="model-download-source-title">
    <label id="model-download-source-title">{t('模型下载来源')}<AppIcon icon={Download} />
    <select ref={picker} value={sourcePending || mode} aria-busy={sourcePending ? true : undefined}
      aria-describedby={reopen ? 'live-model-folder-reopen' : sourcePending ? 'live-source-pending' : undefined}
      disabled={busy || loading || !mode || unavailable || updateRequired || reopen}
      onChange={event => { if (!reopen) void request(event.target.value); }}>
      {!mode && <option value="">{t(loading ? '正在读取下载来源…' : '下载来源不可用')}</option>}
      <option value="auto">{t('自动')}</option>
      <option value="modelscope">ModelScope</option>
      <option value="huggingface">Hugging Face</option>
    </select>
    </label>
    {sourcePending && <p role="status" id="live-source-pending">{t('正在保存…')}</p>}
    {reopen && <p role="status" id="live-model-folder-reopen">
      {t('重新打开 OpenCC 后，再为新模型文件夹选择下载来源。')}
    </p>}
    {!reopen && unavailable && <p role="status">{t('模型下载组件不可用。请使用 OpenCC Setup 修复安装。')}</p>}
    {!reopen && updateRequired && <p role="alert" className="live-instruction">{t('请更新 OpenCC 后再更改下载来源。')}</p>}
    {!reopen && error && !updateRequired && <p role="alert" className={live ? 'live-instruction' : undefined}>
      {t(live ? (error === 'read' ? '无法读取下载来源。' : '下载来源未更改。')
        : (mode ? '下载来源未更改，请重试。' : '暂时无法读取下载来源，请重新打开设置。'))}
      {live && <button type="button" className="secondary" disabled={busy || loading}
        onClick={() => void request(error)}>{t('重试')}</button>}
    </p>}
  </section>;
}
