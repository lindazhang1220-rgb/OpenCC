import React, { useEffect, useRef, useState } from 'react';
import messages from '../../../../integrations/file-host/workspace-strings.json' with {type:'json'};
import { listen } from '@tauri-apps/api/event';
import { AppIcon, House, FileVideo, AudioLines, ArrowRight } from './app-icons.jsx';
import { createUiTranslator, readUiLocalePreference } from './ui-locale.mjs';

const workspace = value => value === 'offline' || value === 'live';
const Navigation = React.createContext(null);

export function WorkspaceHomeButton({ locale, disabled, beforeHome }) {
  const nav = React.useContext(Navigation);
  if (!nav) return null;
  const copy = entryText(locale);
  return <button type="button" className="secondary workspace-back"
    disabled={disabled || nav.busy} title={disabled ? copy.finish : copy.home}
    aria-label={copy.home} onClick={() => beforeHome ? beforeHome(nav.back) : nav.back()}>
    <AppIcon icon={House} /><span>{copy.home}</span>
  </button>;
}

// Report only the resolved language of the visible window. No settings
// are written here. The active page keeps its own original preference.
export function useWorkspaceLanguage(locale, dir) {
  useEffect(() => {
    if (typeof document !== 'undefined') {
      document.documentElement.lang = locale;
      document.documentElement.dir = dir;
    }
    const native = globalThis.window?.__TAURI_INTERNALS__;
    if (native?.invoke) void native.invoke('workspace_language', { locale }).catch(() => {});
  }, [locale, dir]);
}

function entryText(locale) {
  const language = new Intl.Locale(locale);
  if (messages[locale]) return messages[locale];
  if (language.language === 'zh') return messages['zh-' + language.maximize().script] ?? messages['zh-Hans'];
  return messages[Object.keys(messages).find(id => id.split('-')[0] === language.language)] ?? messages.en;
}

// The native window owns the selection. Do not mount either workspace (and
// consequently its settings, model queries or input discovery) before entry.
export function WorkspaceEntry({ offline, live, menu = false }) {
  const [page, setPage] = useState(null);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const [canReturn, setCanReturn] = useState(false);
  const origin = useRef(null);
  const pending = useRef(false);
  const { locale, dir } = createUiTranslator(null, readUiLocalePreference(), globalThis.navigator?.languages);
  useEffect(() => {
    let active = true, unsubscribe;
    const receive = value => {
      if (active && (workspace(value) || value === 'home')) {
        setPage(current => workspace(current) ? current : value);
        setError('');
      }
    };
    async function start() {
      if (menu) {
        try {
          const dispose = await listen('opencc-workspace', event => receive(event.payload));
          if (!active) { dispose(); return; }
          unsubscribe = dispose;
        } catch { /* The ordinary entry buttons remain available. */ }
      }
      try {
        const state = await window.__TAURI_INTERNALS__.invoke('current_workspace', { navigation: true });
        const value = state?.page ?? state;
        if (active) setCanReturn(state?.home === true);
        if (value !== 'home' && !workspace(value)) throw Error();
        receive(value);
      } catch { if (active) setError('unavailable'); }
    }
    void start();
    return () => { active = false; unsubscribe?.(); };
  }, [menu]);

  useEffect(() => {
    if (page === 'home' && origin.current) {
      document.querySelector?.('.workspace-choice.' + origin.current)?.focus();
      origin.current = null;
    }
  }, [page]);

  async function back() {
    if (!canReturn || pending.current || !workspace(page)) return;
    pending.current = true;
    setBusy(true);
    setError('');
    try {
      const result = await window.__TAURI_INTERNALS__.invoke('select_workspace', { page: 'home', from: page });
      if (result !== 'home') throw Error();
      origin.current = page;
      setPage(result);
    } catch (reason) {
      setError(reason === 'busy' ? 'finish' : 'retry');
    } finally {
      pending.current = false;
      setBusy(false);
    }
  }

  async function open(target) {
    if (pending.current || workspace(page)) return;
    pending.current = true;
    setBusy(true);
    setError('');
    try {
      const result = await window.__TAURI_INTERNALS__.invoke('select_workspace', { page: target });
      if (result !== target) throw Error();
      setPage(result);
    } catch (reason) {
      setError(workspace(reason) ? reason : 'unavailable');
    } finally {
      pending.current = false;
      setBusy(false);
    }
  }
  if (workspace(page)) return <Navigation.Provider value={canReturn ? { back, busy } : null}>
    {error && <p className="workspace-alert" role="alert">{entryText(locale)[error]}</p>}
    {page === 'live' ? live : offline}
  </Navigation.Provider>;
  if (!page && !error) return null;
  const copy = entryText(locale);
  const name = value => dir === 'rtl' ? '\u2066' + value + '\u2069' : value;
  const blocked = error === 'live' ? [name('OpenCC Live'), name('OpenCC')] : [name('OpenCC'), name('OpenCC Live')];
  return <main className="workspace-home" lang={locale} dir={dir}>
    <div className="workspace-inner">
      <header><div className="mark" aria-hidden="true">O</div><h1>OpenCC</h1></header>
      <div className="workspace-choices" aria-busy={busy}>
        {[
          ['offline', FileVideo, 'OpenCC', copy.offline],
          ['live', AudioLines, 'OpenCC Live', copy.live],
        ].map(([id, Icon, name, detail]) =>
          <button key={id} type="button" className={'secondary workspace-choice ' + id}
            disabled={busy} onClick={() => open(id)} aria-labelledby={'name-' + id} aria-describedby={'detail-' + id}>
            <span className="workspace-icon"><Icon size={28} strokeWidth={1.8} aria-hidden="true" /></span>
            <span className="workspace-name" dir="ltr" id={'name-' + id}>{name}</span>
            <span className="workspace-detail" id={'detail-' + id}>{detail}</span>
            <ArrowRight size={18} strokeWidth={2} aria-hidden="true" />
          </button>)}
      </div>
      {error && <p className="workspace-alert" role="alert">{workspace(error)
        ? copy.close.replace('{0}', blocked[0]).replace('{1}', blocked[1]) : copy.retry}</p>}
    </div>
  </main>;
}
