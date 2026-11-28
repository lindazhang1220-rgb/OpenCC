import React, {useLayoutEffect, useRef, useState} from 'react';
import {PREVIEW_PAGE_SIZE, findPreviewCue, formatPreviewTimestamp, parsePreviewPosition} from './preview-timeline.mjs';

export function ResultPreview({rows = [], t}) {
  const [selection, setSelection] = useState({page: 0, cue: null});
  const [position, setPosition] = useState('');
  const [invalidPosition, setInvalidPosition] = useState(false);
  const viewport = useRef(null);
  const activeCue = useRef(null);
  const pageCount = Math.max(1, Math.ceil(rows.length / PREVIEW_PAGE_SIZE));
  const page = Math.min(selection.page, pageCount - 1);
  const first = page * PREVIEW_PAGE_SIZE;
  const last = Math.min(first + PREVIEW_PAGE_SIZE, rows.length);

  useLayoutEffect(() => {
    if (viewport.current) viewport.current.scrollTop = activeCue.current?.offsetTop ?? 0;
  }, [selection, page]);

  function changePage(next) {
    setInvalidPosition(false);
    setSelection({page: next, cue: null});
  }

  function jumpToTime(event) {
    event.preventDefault();
    const target = parsePreviewPosition(position);
    const cue = target === null ? null : findPreviewCue(rows, target);
    setInvalidPosition(cue === null);
    if (cue !== null) setSelection({page: Math.floor(cue / PREVIEW_PAGE_SIZE), cue});
  }

  if (!rows.length) return null;
  return <div className="result-preview">
    {pageCount > 1 && <div className="result-preview-controls">
      <div className="result-preview-pages">
        <button type="button" className="secondary" disabled={page === 0} onClick={() => changePage(page - 1)}>{t('上一页')}</button>
        <p role="status" className="note">{t(`第 ${first + 1}–${last} 条，共 ${rows.length} 条`)}</p>
        <button type="button" className="secondary" disabled={page + 1 === pageCount} onClick={() => changePage(page + 1)}>{t('下一页')}</button>
      </div>
      <form className="result-preview-jump" onSubmit={jumpToTime}>
        <label>
          <span>{t('跳到时间')}</span>
          <input type="text" value={position} placeholder="01:23:45" dir="ltr"
            aria-invalid={invalidPosition || undefined}
            aria-describedby={invalidPosition ? 'result-preview-time-error' : undefined}
            onChange={event => {setPosition(event.target.value);setInvalidPosition(false);}} />
        </label>
        <button type="submit" className="secondary">{t('跳转')}</button>
        {invalidPosition && <p id="result-preview-time-error" role="alert">{t('请输入有效时间')}</p>}
      </form>
    </div>}
    <div className="result-preview-scroll" ref={viewport} tabIndex={0} aria-labelledby="held-result-title" role="region">
      <ol start={first + 1}>
        {rows.slice(first, last).map((cue, offset) => {
          const index = first + offset;
          const selected = index === selection.cue;
          return <li key={index} ref={selected ? activeCue : undefined} aria-current={selected ? 'true' : undefined}>
            <span className="preview-time" dir="ltr">{formatPreviewTimestamp(cue.start)}–{formatPreviewTimestamp(cue.end)}</span>
            <div className="preview-text" dir="auto">{cue.text}</div>
          </li>;
        })}
      </ol>
    </div>
  </div>;
}
