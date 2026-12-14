import React, { useEffect, useRef, useState } from 'react';
import { AppIcon, Settings, X, Languages, Folder, FolderOpen, FolderSearch, RotateCcw, Blocks, ScanSearch } from './app-icons.jsx';
import { ResourceSources } from './resource-sources.jsx';
import { uiLocaleOptions } from './ui-locale.mjs';
import { version } from '../src-tauri/tauri.conf.json';

// The Live main page and its settings dialog share the same native snapshot.
// The offline dialog still loads its own folders only when opened.
export function useFolderPreferences(enabled = true) {
  const [folders, setFolders] = useState(null);
  const [working, setWorking] = useState(false);
  const [error, setError] = useState('');

  const [failedKind, setFailedKind] = useState('');
  useEffect(() => {
    if (!enabled) return;
    let active = true;
    window.__TAURI_INTERNALS__.invoke('folder_preferences').then(
      value => { if (active) setFolders(value); },
      failure => { if (active) setError(String(failure)); },
    );
    return () => { active = false; };
  }, [enabled]);

  async function update(command, options) {
    setWorking(true);
    setError('');
    setFailedKind('');
    try {
      setFolders(await window.__TAURI_INTERNALS__.invoke(command, options));
    } catch (failure) {
      setFailedKind(options.kind);
      setError(options.kind !== 'recordings' ? String(failure)
        : command === 'open_folder_preference' ? '无法打开文件夹' : '请选择可写的文件夹。');
    } finally {
      setWorking(false);
    }
  }

  function invalidateRecording() {
    setFolders(current => current?.recording
      ? { ...current, recording: { ...current.recording, available: false } } : current);
  }
  return { folders, working, error, failedKind, update, invalidateRecording };
}

export function RecordingLocation({ t, preferences, busy }) {
  const { folders, working, error, failedKind, update } = preferences;
  const recording = folders?.recording;
  const problem = failedKind === 'recordings' && error ? error
    : !recording?.available && (folders || error) ? '请选择可写的文件夹。' : '';
  const title = t('录音与字幕文件夹');
  return <div className="live-recording-location">
    <span id="recording-location"><AppIcon icon={Folder} />{title}
      {recording?.directory && <bdi>{recording.directory}</bdi>}
    </span>
    <button type="button" className="secondary" disabled={busy || working || (!folders && !error)}
      aria-describedby="recording-location"
      onClick={() => update('choose_folder_preference', { kind: 'recordings', title })}>
      <AppIcon icon={FolderSearch} />{t(recording?.directory ? '更改' : '选择文件夹…')}
    </button>
    {problem && <p role="alert">{t(problem)}</p>}
  </div>;
}

function StorageFolders({ t, busy, live = false, preferences }) {
  const local = useFolderPreferences(!preferences);
  const { folders, working, error, update } = preferences ?? local;
  function folder(kind, label, directory, custom) {
    const title = t(label);
    const unavailable = kind === 'recordings' && folders && !folders.recording?.available;
    return <section aria-labelledby={`folder-${kind}`}>
      <h2 id={`folder-${kind}`}><AppIcon icon={Folder} />{title}</h2>
      {folders && (!unavailable || directory) && <p className="app-settings-path">
        {directory ? <bdi>{directory}</bdi> : t('默认文件夹')}
      </p>}
      {unavailable && !error && <p role="status">{t('请选择可写的文件夹。')}</p>}
      <div className="app-settings-actions">
        <button type="button" className="secondary" disabled={busy || working || (!folders && !error)}
          aria-describedby={`folder-${kind}`}
          onClick={() => update('choose_folder_preference', { kind, title })}><AppIcon icon={FolderSearch} />{t('选择文件夹…')}</button>
        <button type="button" className="secondary" disabled={working || !directory || !!unavailable}
          aria-describedby={`folder-${kind}`}
          onClick={() => update('open_folder_preference', { kind })}><AppIcon icon={FolderOpen} />{t('打开文件夹')}</button>
        {custom && <button type="button" className="secondary" disabled={busy || working}
          aria-describedby={`folder-${kind}`}
          onClick={() => update('reset_folder_preference', { kind })}><AppIcon icon={RotateCcw} />{t('恢复默认')}</button>}
      </div>
      {!live && kind === 'models' && folders?.modelRestartRequired &&
        <p role="status">{t('重新打开 OpenCC 后使用新模型文件夹。原有模型文件保留在原处。')}</p>}
    </section>;
  }

  return <>
    {live && folder('recordings', '录音与字幕文件夹', folders?.recording?.directory, folders?.recording?.custom)}
    {folder('models', '模型存放文件夹', folders?.modelDirectory, folders?.customModelDirectory)}
    {!live && folder('subtitles', '字幕默认保存文件夹', folders?.subtitleDirectory, folders?.customSubtitleDirectory)}
    {!live && folder('downloads', '音视频下载文件夹', folders?.downloadDirectory, folders?.customDownloadDirectory)}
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
    <h2 id="host-integrations-title"><AppIcon icon={Blocks} />{t("宿主接入")}</h2>
    <button type="button" className="secondary" disabled={busy || !!action} onClick={() => run()}>
      <AppIcon icon={ScanSearch} />{t(action === "scan" ? "正在扫描已安装宿主…" : "扫描已安装宿主")}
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

export function AppSettings({
  t, busy, uiLocale, onUiLocaleChange, onResourceSourceChange, live = false, liveFolders, dictationSettings, captionSettings, openDictation, openSourceSettings,
  appVersion = version, locales = uiLocaleOptions, OfflineSources = ResourceSources, sourcePending, onSourcePending,
}) {
  const Sources = live ? ResourceSources : OfflineSources;
  const dialog = useRef(null);
  const trigger = useRef(null);
  const [open, setOpen] = useState(false);

  const origin = useRef(null);
  const focusProvider = useRef(false);
  function showSettings(event, provider = false) {
    if (!dialog.current || dialog.current.open) return;
    origin.current = event?.currentTarget || trigger.current;
    focusProvider.current = provider;
    dialog.current.showModal();
    setOpen(true);
  }

  useEffect(() => {
    if (!live || !openDictation) return;
    openDictation.current = event => {
      showSettings(event);
      requestAnimationFrame(() => dialog.current?.querySelector?.('.live-shortcut button')?.focus());
    };
    return () => { openDictation.current = null; };
  }, [live, openDictation]);

  useEffect(() => {
    if (!live || !openSourceSettings) return;
    openSourceSettings.current = event => showSettings(event, true);
    return () => { openSourceSettings.current = null; };
  }, [live, openSourceSettings]);

  return <>
    <button ref={trigger} type="button" className="secondary app-settings-trigger"
      aria-label={t('设置')} title={t('设置')} aria-haspopup="dialog" aria-expanded={open} onClick={showSettings}>
      <AppIcon icon={Settings} />
    </button>
    <dialog ref={dialog} className="app-settings-dialog" aria-labelledby="app-settings-title" onClose={() => {
      setOpen(false);
      // Changing provider can remove the model's recovery button.
      const back = origin.current?.isConnected === false ? trigger.current : origin.current;
      (back || trigger.current)?.focus?.({ preventScroll: true });
      origin.current = null;
    }}>
      <div className="app-settings-heading">
        <div>
          <h2 id="app-settings-title">{t('设置')}</h2>
          <p className="app-settings-version">{live ? 'OpenCC Live' : 'OpenCC'} {appVersion}</p>
        </div>
        <button type="button" className="secondary app-settings-close" aria-label={t('关闭')}
          title={t('关闭')} onClick={() => dialog.current?.close()}>
          <AppIcon icon={X} />
        </button>
      </div>
      <label className="app-settings-language">
        {t('界面语言')}<AppIcon icon={Languages} />
        <select value={uiLocale} onChange={event => onUiLocaleChange(event.target.value)}>
          <option value="auto">{t('跟随宿主或系统')}</option>
          {locales.map(({ value, label }) => <option key={value} value={value} lang={value}>{label}</option>)}
        </select>
      </label>
      {open && <>
        {live && dictationSettings}
        {live && !busy && captionSettings}
        <StorageFolders t={t} busy={busy || Boolean(sourcePending)} live={live} preferences={liveFolders} />
      </>}
      {/* A close/reopen during the provider check must not issue a second read. */}
      {(open || (live && sourcePending)) && <Sources t={t} busy={busy || (live && liveFolders?.working)} live={live}
        focusOnOpen={live && focusProvider.current} folderPending={live && liveFolders?.folders?.modelRestartRequired}
        sourcePending={sourcePending} onSourcePending={onSourcePending} onSourceChange={onResourceSourceChange} />}
      {open && !live && <HostIntegrations t={t} busy={busy} />}
    </dialog>
  </>;
}
