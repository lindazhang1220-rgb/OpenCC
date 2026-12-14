import React from 'react';
import { Captions, Check, AudioLines, TextCursorInput } from './app-icons.jsx';

export const scenes = {
  video: ['听看音视频', '为应用或系统声音显示实时字幕', Captions],
  dictation: ['光标听写', '用快捷键听写，结束后在光标处输入', TextCursorInput],
  meeting: ['会议录音实时转录', '实时转录，停止后可保存录音和字幕', AudioLines],
};
const key = 'opencc.live.scenes.v1';

export function acceptsSource(scene, source, mac) {
  if (!Object.hasOwn(scenes, scene) || typeof source !== 'string') return false;
  if (source === 'auto') return true;
  if (/^(app|render):.+/.test(source)) return scene !== 'dictation';
  if (scene === 'video') return false;
  return (mac ? /^(default$|(?:mic|default):input:.+)/ : /^(default$|(?:mic|default):.+)/).test(source);
}

// Process identities and consent never outlive a session. The old single
// input preference does not tell us whether the user meant to record or type.
export function readScenes(mac) {
  const sources = { video: 'auto', dictation: 'auto', meeting: 'auto' };
  // The application launcher already selected the workspace. Mount the
  // usable form immediately, with no microphone or capture permission.
  let selected = 'video';
  try {
    const saved = JSON.parse(localStorage.getItem(key));
    if (Object.hasOwn(scenes, saved?.selected)) selected = saved.selected;
    for (const name of Object.keys(sources)) {
      const value = saved?.sources?.[name] ?? (name === 'video' ? localStorage.getItem('opencc.live.source.v1') : null);
      if (acceptsSource(name, value, mac) && !value.startsWith('app:')) sources[name] = value;
    }
  } catch { /* A fresh choice is safe. */ }
  return { selected, sources };
}

export function saveScenes(selected, sources) {
  const safe = Object.fromEntries(Object.entries(sources).map(([name, value]) =>
    [name, value.startsWith('app:') ? 'auto' : value]));
  try { localStorage.setItem(key, JSON.stringify({ selected, sources: safe })); }
  catch { /* Retain this window's selection. */ }
}

export function SceneCards({ scene, t, disabled, onChoose, notices = {} }) {
  return <div role="group" aria-label={t('使用场景')} className="live-scenes">
    {Object.entries(scenes).map(([id, [name, detail, Icon]]) =>
      <button type="button" className="secondary live-scene" key={id} data-scene={id}
        aria-pressed={id === scene} aria-labelledby={'scene-name-' + id}
        aria-describedby={notices[id] ? 'scene-unsaved-' + id : undefined}
        aria-description={t(detail)} disabled={disabled}
        onClick={() => { if (scene !== id && !disabled) onChoose(id); }}>
        <span className="live-scene-icon" aria-hidden="true"><Icon size={21} strokeWidth={1.8} /></span>
        <span>
          <span id={'scene-name-' + id}>{t(name)}</span>
          {notices[id] && <small id={'scene-unsaved-' + id}>{t(notices[id])}</small>}
        </span>
        {scene === id && <Check size={16} aria-hidden="true" />}
      </button>)}
  </div>;
}
