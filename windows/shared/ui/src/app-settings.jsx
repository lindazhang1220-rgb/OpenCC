import React, { useEffect, useRef, useState } from 'react';
import { ResourceSources } from './resource-sources.jsx';
import { uiLocaleOptions } from './ui-locale.mjs';
import { version } from '../src-tauri/tauri.conf.json';

function StorageFolders({ t, busy }) {
  const [folders, setFolders] = useState(null);
  const [working, setWorking] = useState(false);
  const [error, setError] = useState('');

  useEffect(() => {
    let active = true;
    window.__TAURI_INTERNALS__.invoke('folder_preferences').then(
      value => { if (active) setFolders(value); },
      failure => { if (active) setError(String(failure)); },
    );
    return () => { active = false; };
  }, []);

  async function update(command, options) {
    setWorking(true);
    setError('');
    try {
      setFolders(await window.__TAURI_INTERNALS__.invoke(command, options));
    } catch (failure) {
      setError(String(failure));
    } finally {
      setWorking(false);
    }
  }

  function folder(kind, label, directory, custom) {
    const title = t(label);
    return <section aria-labelledby={`folder-${kind}`}>
      <h2 id={`folder-${kind}`}>{title}</h2>
      {folders && <p className="app-settings-path">
        {directory ? <bdi>{directory}</bdi> : t('默认文件夹')}
      </p>}
      <div className="app-settings-actions">
        <button type="button" className="secondary" disabled={busy || working || (!folders && !error)}
          aria-describedby={`folder-${kind}`}
          onClick={() => update('choose_folder_preference', { kind, title })}>{t('选择文件夹…')}</button>
        <button type="button" className="secondary" disabled={working || !directory}
          aria-describedby={`folder-${kind}`}
          onClick={() => update('open_folder_preference', { kind })}>{t('打开文件夹')}</button>
        {custom && <button type="button" className="secondary" disabled={busy || working}
          aria-describedby={`folder-${kind}`}
          onClick={() => update('reset_folder_preference', { kind })}>{t('恢复默认')}</button>}
      </div>
      {kind === 'models' && folders?.modelRestartRequired &&
        <p role="status">{t('重新打开 OpenCC 后使用新模型文件夹。原有模型文件保留在原处。')}</p>}
    </section>;
  }

  return <>
    {folder('models', '模型存放文件夹', folders?.modelDirectory, folders?.customModelDirectory)}
    {folder('subtitles', '字幕默认保存文件夹', folders?.subtitleDirectory, folders?.customSubtitleDirectory)}
    {folder('downloads', '音视频下载文件夹', folders?.downloadDirectory, folders?.customDownloadDirectory)}
    {error && <p role="alert">{t(error)}</p>}
  </>;
}

function HostIntegrations({ t, busy }) {
  const [hosts, setHosts] = useState(null);
  const [action, setAction] = useState(null);
  const [error, setError] = useState("");

  async function run(host) {
    setAction(host?.id ?? "scan");
    setError("");
    try {
      const invoke = window.__TAURI_INTERNALS__.invoke;
      if (host) await invoke("install_host_integration", { host: host.id });
      setHosts(await invoke("scan_installed_hosts"));
    } catch (failure) {
      setError(t(String(failure)));
    } finally {
      setAction(null);
    }
  }

  return <section aria-labelledby="host-integrations-title">
    <h2 id="host-integrations-title">{t("宿主接入")}</h2>
    <button type="button" className="secondary" disabled={busy || !!action} onClick={() => run()}>
      {t(action === "scan" ? "正在扫描已安装宿主…" : "扫描已安装宿主")}
    </button>
    {error && <p role="alert">{error}</p>}
    {hosts?.length === 0 && <p role="status">{t("未发现已安装的宿主。")}</p>}
    {!!hosts?.length && <ul className="installed-hosts" aria-live="polite">{hosts.map(host => <li key={host.id}>
      <bdi>{host.name} {host.version}</bdi>
      {host.status === "connected" ? <span>{t("已安装")}</span> :
        <button type="button" className="secondary" disabled={busy || !!action}
          aria-label={t("安装") + " " + host.name} onClick={() => run(host)}>
          {t(action === host.id ? "正在安装…" : "安装")}
        </button>}
      {host.status === "ready" && host.running &&
        <small>{t("请先关闭宿主，再点击安装。")}</small>}
      {host.id === "Audacity" && host.status === "connected" &&
        <small>{t("在 Audacity 的偏好设置中打开模块，启用 mod-opencc-stems 后重启 Audacity。")}</small>}
    </li>)}</ul>}
  </section>;
}

export function AppSettings({ t, busy, uiLocale, onUiLocaleChange }) {
  const dialog = useRef(null);
  const [open, setOpen] = useState(false);

  function showSettings() {
    if (!dialog.current || dialog.current.open) return;
    dialog.current.showModal();
    setOpen(true);
  }

  return <>
    <button type="button" className="secondary app-settings-trigger"
      aria-label={t('设置')} title={t('设置')} aria-haspopup="dialog" onClick={showSettings}>
      <span aria-hidden="true">⚙</span>
    </button>
    <dialog ref={dialog} className="app-settings-dialog" aria-labelledby="app-settings-title" onClose={() => setOpen(false)}>
      <div className="app-settings-heading">
        <div>
          <h2 id="app-settings-title">{t('设置')}</h2>
          <p className="app-settings-version">OpenCC {version}</p>
        </div>
        <button type="button" className="secondary app-settings-close" aria-label={t('关闭')}
          title={t('关闭')} onClick={() => dialog.current?.close()}>
          <span aria-hidden="true">×</span>
        </button>
      </div>
      <label className="app-settings-language">
        {t('界面语言')}
        <select value={uiLocale} onChange={event => onUiLocaleChange(event.target.value)}>
          <option value="auto">{t('跟随宿主或系统')}</option>
          {uiLocaleOptions.map(({ value, label }) => <option key={value} value={value} lang={value}>{label}</option>)}
        </select>
      </label>
      {open && <><StorageFolders t={t} busy={busy} /><ResourceSources t={t} busy={busy} /><HostIntegrations t={t} busy={busy} /></>}
    </dialog>
  </>;
}
