import React from 'react';
import {translateUiMessage} from './ui-message.mjs';
import { elapsedText, processingCounters, processingLabel, processingDetail } from './processing-progress.mjs';
export function ProcessingMeter({ t, metric }) {
  return <div className="processing-meter">
      {metric ? <><label>{t(metric.label)} {metric.estimated && t("约")} {Math.floor(metric.percent)}%</label><progress max={metric.total} value={metric.done} aria-label={t(metric.label)} /></> : <progress aria-label={t("当前阶段")} />}
  </div>;
}

export function ProcessingPanel({ t = value=>value, status, busy, progress, elapsedMs, elapsedLabel = '本次操作耗时', onCancel, cancelling, onCancelTool }) {
  if (!status && !busy) return null;
  const counters = processingCounters(progress,t),detail=processingDetail(progress,t);
  const stage=progress&&status===progress.label+'…'?processingLabel(progress,t)+'…':translateUiMessage(status,t);
  return <section className="processing-progress" aria-label={t("处理进度")} aria-busy={busy}>
    <div className="processing-heading"><h2>{t("\u5904\u7406\u8FDB\u5EA6")}</h2><span className="elapsed" aria-live="off">{t(elapsedLabel)} {elapsedText(elapsedMs)}</span></div>
    <p className="processing-stage" role="status" aria-live="polite">{stage || t("\u6B63\u5728\u5904\u7406\u2026")}</p>
    {busy && detail && <p className="processing-detail">{detail}</p>}
    {busy && counters && counters !== detail && <p className="processing-counts">{counters}</p>}
    {busy && <ProcessingMeter t={t} metric={progress?.metric} />}
    {busy && !progress?.metric && <p className="processing-wait">{cancelling ? t("\u7B49\u5F85\u5F53\u524D\u6B65\u9AA4\u5B89\u5168\u7ED3\u675F\u2026") : t("\u6B63\u5728\u5904\u7406\uFF0C\u5DF2\u7528\u65F6\u95F4\u6301\u7EED\u66F4\u65B0\u3002")}</p>}
    {(onCancel || onCancelTool) && <div className="processing-cancel" role="group" aria-label={t("取消当前处理")}>{onCancelTool && <button className="secondary" onClick={onCancelTool}>{t("\u53D6\u6D88\u5A92\u4F53\u51C6\u5907")}</button>}{onCancel && <button className="secondary" disabled={cancelling} onClick={onCancel}>{cancelling ? t("\u6B63\u5728\u53D6\u6D88\u2026") : t("\u53D6\u6D88\u5904\u7406")}</button>}</div>}
  </section>;
}
