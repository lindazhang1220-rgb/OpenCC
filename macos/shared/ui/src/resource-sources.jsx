import React, { useCallback, useEffect, useState } from 'react';
import { AppIcon, Download } from '../../../../windows/shared/ui/src/app-icons.jsx';

export function ResourceSources({ t = value=>value, busy }) {
  const [status, setStatus] = useState(null),[loading, setLoading] = useState(false),[error, setError] = useState('');
  const request = useCallback(async (mode) => {
    setLoading(true);
    setError('');
    try {
      const value = await window.__TAURI_INTERNALS__.invoke('resource_sources', { mode });
      setStatus(value.legacy ? { legacy: true } : value.status);
    } catch (error) {
      setError(String(error));
    } finally {
      setLoading(false);
    }
  }, []);
  useEffect(() => { void request('read'); }, [request]);
  return <section><h2><AppIcon icon={Download} />{t("\u6A21\u578B\u4E0B\u8F7D\u6765\u6E90")}</h2>{!status ? <button className="secondary" disabled={busy || loading} onClick={() => request('read')}>{t("\u67E5\u770B\u4E0B\u8F7D\u6E90\u8BBE\u7F6E")}</button> : status.legacy ? <p>{t("\u5F53\u524D\u8D44\u6E90\u5305\u6CA1\u6709\u53EF\u914D\u7F6E\u7684\u53CC\u6E90\u8BBE\u7F6E\u3002")}</p> : <label>{t("\u4E0B\u8F7D\u6765\u6E90")}<select value={status.mode} disabled={busy || loading} onChange={(e) => request(e.target.value)}><option value="auto">{t("\u81EA\u52A8")}</option><option value="huggingface">Hugging Face</option><option value="modelscope">ModelScope</option></select></label>}{error && <p role="alert">{error}</p>}</section>;
}
