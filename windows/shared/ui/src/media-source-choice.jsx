import React from 'react';
import { AppIcon, Link2, Upload } from './app-icons.jsx';

// The two source segments follow AutoSubs' SourceSection. Native radio
// semantics give us arrow-key selection, one tab stop and a stable value.
export function MediaSourceChoice({ t, value, disabled, onSelect }) {
  return <div className="media-source-choice" role="radiogroup" aria-label={t('输入文件')}>
    {['file', 'url'].map(source => <label key={source}>
      <input type="radio" name="media-source" value={source} checked={value === source}
        disabled={disabled} onChange={() => onSelect(source)} />
      <span><AppIcon icon={source === 'file' ? Upload : Link2} />
        {source === 'file' ? t('本地文件') : t('视频 URL')}
      </span>
    </label>)}
  </div>;
}
