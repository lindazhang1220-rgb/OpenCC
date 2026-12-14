import React, { useCallback, useEffect, useRef, useState } from 'react';
import { listen } from '@tauri-apps/api/event';

const preference = 'opencc.live.dictation.shortcut.v1';
const invoke = (command, args) => window.__TAURI_INTERNALS__.invoke(command, args);
const accessMessage = '请在系统设置的“辅助功能”中允许 OpenCC 输入文字。';
const conflict = '此快捷键不可用，请更换组合。';
const shortcutError = cause => String(cause) === 'dictation_access' ? accessMessage : conflict;
const keyName = (s, mac) => s && (mac
  ? [s.modifiers & 2 ? '⌃' : '', s.modifiers & 1 ? '⌥' : '', s.modifiers & 4 ? '⇧' : '',
    s.modifiers & 8 ? '⌘' : '', String.fromCharCode(s.key)].join('')
  : [s.modifiers & 2 ? 'Ctrl' : '', s.modifiers & 1 ? 'Alt' : '',
  s.modifiers & 4 ? 'Shift' : '', String.fromCharCode(s.key)].filter(Boolean).join(' + '));

// Alt release can move focus from a Windows document into its menu.
// These are opt-in suggestions. Never rewrite a configured shortcut.
const windowsSuggestion = { modifiers: 6, key: 89 }; // Ctrl + Shift + Y
const macSuggestion = { modifiers: 7, key: 68 };
const validModifiers = (bits, mac) => Number.isInteger(bits) && bits > 0 && bits <= (mac ? 15 : 7)
  && (bits & (bits - 1)) !== 0;
function readShortcut(mac) {
  try {
    const s = JSON.parse(localStorage.getItem(preference));
    if (s && validModifiers(s.modifiers, mac) && Number.isInteger(s.key)
      && s.key >= 65 && s.key <= 90 && typeof s.hold === 'boolean'
      && (s.record === undefined || typeof s.record === 'boolean')) return s;
  } catch {}
  return null;
}

export function useDictationPreference(enabled, mac) {
  return useState(() => enabled ? readShortcut(mac) : null);
}

export function useDictation({ enabled, mac, shortcut, setShortcut, mic, blocked, prepare, start, stop, cancel, error }) {
  const label = s => keyName(s, mac);
  const [failure, setFailure] = useState(false);
  const [unavailable, setUnavailable] = useState(null);
  const [binding, setBinding] = useState(false);
  const [working, setWorking] = useState(false);
  const [editing, setEditing] = useState(false);
  const current = useRef(null);
  const running = useRef(null);
  const [registered, setRegistered] = useState(null);
  const attempted = useRef(null);
  const pendingAccess = useRef(null);
  const leaveSettings = useCallback(() => {
    pendingAccess.current = null;
    setEditing(false);
    setFailure(false);
  }, []);
  const active = enabled && mic && !binding && !unavailable && registered === shortcut ? registered : null;
  current.current = { mic, blocked, prepare, start, stop, cancel, error, editing: editing || working, active };

  useEffect(() => {
    if (!enabled) return;
    let alive = true, dispose;
    listen('opencc-live-dictation', async ({ payload: { event, session } }) => {
      if (!alive) return;
      const ui = current.current;
      if (event === 'access') {
        if (ui.mic) setUnavailable(accessMessage);
        return;
      }
      if (event === 'unavailable') {
        if (!ui.editing && ui.mic && !ui.blocked) ui.error('请将光标放在可编辑的文本框内。');
        return;
      }
      if (event === 'stopping' || event === 'cancel') {
        if (running.current === session) {
          if (event === 'cancel') ui.cancel(session);
          else ui.stop(session);
        }
        return;
      }
      if (event !== 'start') return;
      const dismiss = () => invoke('dismiss_live_dictation', { session }).catch(() => {});
      if (!ui.active || ui.editing || ui.blocked || running.current ||
          globalThis.document?.querySelector?.('dialog[open]')) return dismiss();
      running.current = session;
      if (ui.prepare) {
        // The first press can prepare a missing model, never reserve a
        // destination or an audio grant for the duration of a transfer.
        try {
          await invoke('dismiss_live_dictation', { session });
          if (alive && current.current.active === ui.active && !current.current.blocked) {
            await ui.prepare();
          }
        } catch {
          if (alive) ui.error('模型准备失败。');
        } finally {
          if (running.current === session) running.current = null;
        }
        return;
      }
      let started = false;
      try { started = await ui.start(session, ui.active.record === true); }
      finally {
        if (!started && running.current === session) { running.current = null; await dismiss(); }
      }
    }).then(fn => { if (alive) dispose = fn; else fn(); });
    return () => {
      alive = false;
      dispose?.();
      if (attempted.current?.value) void invoke('set_live_shortcut', { shortcut: null }).catch(() => {});
      attempted.current = null;
    };
  }, [enabled]);

  // Unregister when another source is selected. Never map a keyboard action
  // to desktop audio or to another input while the selected endpoint is absent.
  useEffect(() => {
    if (!enabled || working) return;
    const requested = mic ? shortcut : null;
    const previous = attempted.current;
    // An unsuccessful release may be retried when the outstanding session ends.
    // Returning to the input always requires a fresh registration acknowledgement.
    if (previous?.releaseFailed ? !requested && blocked : (previous?.value ?? null) === requested) return;
    const request = { value: requested };
    attempted.current = request;
    setBinding(true);
    setRegistered(null);
    setUnavailable(null);
    setFailure(false);
    invoke('set_live_shortcut', { shortcut: requested }).then(() => {
      if (attempted.current !== request) return;
      setRegistered(requested);
      setBinding(false);
    }).catch(cause => {
      if (attempted.current !== request) return;
      if (!requested) attempted.current = { value: previous?.value, releaseFailed: true };
      else setUnavailable(shortcutError(cause));
      setBinding(false);
    });
  }, [enabled, mic, shortcut, working, blocked]);

  // macOS returns from the accessibility prompt before the user has
  // changed Settings. On return only check the original choice, silently.
  useEffect(() => {
    if (!mac || !enabled || working || binding || editing ||
        (failure !== accessMessage && unavailable !== accessMessage)) return;
    const recheck = () => {
      if (running.current) return;
      const pending = pendingAccess.current;
      if (pending) void change(pending.value, false, pending);
      else if (mic && shortcut && unavailable === accessMessage) void change(shortcut, false);
    };
    window.addEventListener?.('focus', recheck);
    return () => window.removeEventListener?.('focus', recheck);
  }, [mac, enabled, working, binding, editing, failure, unavailable, mic, shortcut, registered]);

  async function change(value, ask = true, resume = null) {
    if (working || binding || attempted.current?.changing) return;
    if (ask) pendingAccess.current = mac && value ? { value } : null;
    const previous = attempted.current;
    setWorking(true);
    const request = { value, changing: true };
    attempted.current = request;
    let changed = false;
    try {
      // A conflict never changes the old binding or saved preference.
      await invoke('set_live_shortcut', { shortcut: value, ...(mac && value && ask ? { requestAccess: true } : {}) });
      changed = true;
      if (!mic && value) await invoke('set_live_shortcut', { shortcut: null });
      if (attempted.current !== request) return;
      if (resume && pendingAccess.current !== resume) {
        await invoke('set_live_shortcut', { shortcut: registered });
        attempted.current = previous;
        return;
      }
      pendingAccess.current = null;
      if (value !== shortcut) localStorage.setItem(preference, JSON.stringify(value));
      const binding = mic ? value : null;
      attempted.current = { value: binding };
      setRegistered(binding);
      setShortcut(value);
      setUnavailable(null);
      setFailure(false);
    } catch (cause) {
      if (attempted.current !== request) return;
      attempted.current = previous;
      if (resume && pendingAccess.current !== resume && !changed) return;
      if (String(cause) !== 'dictation_access') pendingAccess.current = null;
      if (changed) {
        try { await invoke('set_live_shortcut', { shortcut: registered }); }
        catch (rollbackError) {
          setRegistered(null);
          if (mic && shortcut) setUnavailable(shortcutError(rollbackError));
        }
      }
      if (mic && shortcut && (value === shortcut || String(cause) === 'dictation_access')) {
        setUnavailable(shortcutError(cause));
        setFailure(false);
      } else setFailure(shortcutError(cause));
    } finally { setEditing(false); setWorking(false); }
  }
  function captureKey(event) {
    if (!editing || event.key === 'Tab') return;
    event.preventDefault();
    event.stopPropagation();
    if (event.key === 'Escape') { setEditing(false); return; }
    if (event.repeat || ['Control', 'Alt', 'Shift', 'Meta'].includes(event.key)) return;
    const modifiers = (event.ctrlKey ? 2 : 0) | (event.altKey ? 1 : 0) | (event.shiftKey ? 4 : 0) | (event.metaKey ? 8 : 0);
    setEditing(false);
    if (event.isComposing || !validModifiers(modifiers, mac) || !/^Key[A-Z]$/.test(event.code)) {
      setFailure(conflict);
      return;
    }
    return change({ modifiers, key: event.code.charCodeAt(3), hold: shortcut?.hold ?? false, record: shortcut?.record === true });
  }
  return { shortcut, label, suggestion: mac ? macSuggestion : windowsSuggestion,
    failure: failure || unavailable, unavailable, editing, working: working || binding,
    retry: mic && shortcut && unavailable ? () => change(shortcut) : null,
    setEditing, leaveSettings, change, captureKey,
    active: running, key: label(active) || '' };
}

export function DictationShortcut({ controls, busy, t }) {
  const { shortcut, label, suggestion, failure, editing, working, setEditing, change, captureKey } = controls;
  const disabled = busy || working;
  useEffect(() => controls.leaveSettings, [controls.leaveSettings]);
  return <section className="live-shortcut">
    <h2>{t('听写快捷键')}</h2>
    <div className="live-result-actions">
      <button type="button" className="secondary" disabled={disabled} aria-pressed={editing}
        onClick={() => { controls.leaveSettings(); setEditing(true); }} onBlur={() => setEditing(false)}
        onKeyDown={captureKey}>{editing ? t('按下组合键') : shortcut ? <bdi dir="ltr">{label(shortcut)}</bdi> : t('设置快捷键')}</button>
      {label(shortcut) !== label(suggestion) && <button type="button" className="secondary" disabled={disabled}
        onClick={() => change({ ...suggestion, hold: shortcut?.hold ?? false, record: shortcut?.record === true })}>
        {t('使用建议快捷键')} <bdi dir="ltr">{label(suggestion)}</bdi>
      </button>}
      {shortcut && <button className="secondary" type="button" disabled={disabled}
        onClick={() => void change(null)}>{t('清除')}</button>}
    </div>
    {shortcut && <label><select aria-label={t('实时听写')} disabled={disabled}
      value={shortcut.hold ? 'hold' : 'toggle'} onChange={e => void change({ ...shortcut, hold: e.target.value === 'hold' })}>
      <option value="toggle">{t('按一次开始，再按一次停止')}</option>
      <option value="hold">{t('按住说话')}</option>
    </select></label>}
    {shortcut && <label className="live-shortcut-record">
      <input type="checkbox" disabled={disabled} checked={shortcut.record === true}
        onChange={e => void change({ ...shortcut, record: e.target.checked })} />
      {t('快捷键听写时同步录音')}
    </label>}
    {failure && <p role="alert">{t(failure)}{controls.retry && <>
      {' '}<button type="button" className="secondary" disabled={disabled} onClick={controls.retry}>{t('重试')}</button>
    </>}</p>}
  </section>;
}
