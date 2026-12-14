import { WorkspaceEntry, WorkspaceHomeButton, useWorkspaceLanguage } from '../../../../windows/shared/ui/src/workspace-entry.jsx';
import { MediaSourceChoice } from '../../../../windows/shared/ui/src/media-source-choice.jsx';
import { AppIcon, FileVideo, Save, FolderOpen, ChevronDown, AudioWaveform, Captions, Send } from '../../../../windows/shared/ui/src/app-icons.jsx';
import { bilingualTranscript } from '../../../../integrations/bilingual-subtitles.mjs';
import {createUiTranslator, readUiLocalePreference, uiLocalePreferenceKey} from './ui-locale.mjs';
import { generationErrorMessage, retainedTranslationLanguageUiMessage, uiMessage} from './ui-message.mjs';
import {sourceSnapshotObservation,generatedSourceObservation,firstFillSourceObservation} from './source-guard-observation.mjs';
import React, { useCallback, useEffect, useRef, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { listen } from '@tauri-apps/api/event';
import { documentDigest } from '../../document/translate-transaction.mjs';
import { alignClipTranscript } from '../../document/align-clip-transcript.mjs';
import { parseMediaSelection } from './media-selection.mjs';
import { resultVariants } from './result-variants.mjs';
import { queryApplyState } from './query-apply.mjs';
import { hostName, describeApply, hostErrorDetail, generatedResultChoice, singleTrackChoice } from './apply-result.mjs';
import { undoOffer, undoSnapshotMatches, undoConfirmed } from './document-actions.mjs';
import { automaticGenerationTarget, generationTarget } from './generation-target.mjs';
import {createMediaPreparation,chooseAndPrepareInputMedia,prepareSelectedMedia,queryMediaPreparation} from './media-preparation.mjs';
import { SettingsPanel } from './settings-panel.jsx';
import { AppSettings } from './app-settings.jsx';
import { StreamingSettings } from '../../../../windows/shared/ui/src/streaming-settings.jsx';
import { formatWarnings, localizeFormatWarnings } from './format-warning.mjs';
import { restoreSettings, buildPlan, buildTextPlan, translationScopes, selectedTranslationAvailability } from './settings-selection.mjs';
import { createProcessingProgress, acceptProcessingFrame } from './processing-progress.mjs';
import { ProcessingPanel } from './processing-panel.jsx';
import {ResultPreview} from './result-preview.jsx';
import {DesktopDelivery, ORIGINAL_RECEIVER} from './desktop-delivery.jsx';
import { namedStems, StemSettings, StemPreview, stemText } from '../../../../integrations/stem-separation/panel.jsx';
import { resolveProcessingDevice, selectStemModel } from '../../../../integrations/processing-device.mjs';
import './style.css';

function resultSourceChanged(result, latest) {
  if (!result?.source || !latest || result.applied || result.attempted) return false;
  const differs = (before, after) => typeof before === 'string' && !!before &&
    typeof after === 'string' && !!after && before !== after;
  return differs(result.source.documentId, latest.documentId) ||
    differs(result.source.documentRevision, latest.documentRevision) ||
    differs(result.sourceSessionId, latest.sourceSessionId);
}

function isEmptySubtitleTrack(segments) {
  return Array.isArray(segments) && segments.every(cue => typeof cue?.text === 'string' && !cue.text.trim());
}

function newId() {
  if (typeof globalThis.crypto?.getRandomValues !== 'function') throw Error('安全随机源不可用');
  return [...globalThis.crypto.getRandomValues(new Uint8Array(16))].map((value) => value.toString(16).padStart(2, '0')).join('');
}
function cloneSettings(value) {return typeof globalThis.structuredClone === 'function' ? globalThis.structuredClone(value) : JSON.parse(JSON.stringify(value));}
function previewTime(value) {const seconds = Number(value);return Number.isFinite(seconds) ? (Math.round(seconds * 1000) / 1000).toFixed(3) : '—';}

const urlConnectionFailures = new Map([
  ['url_youtube_unreachable', '无法连接 YouTube。请检查网络连接后重试。'],
  ['url_process_timeout', '视频链接处理超时。请检查链接和网络连接后重新提交。'],
]);

export function App() {
  const [context, setContext] = useState(undefined);
  const mediaInput=useRef(createMediaPreparation());
  const [chosenMediaPath,setChosenMediaPath]=useState(null),[pendingMedia,setPendingMedia]=useState(false),[choosingMedia,setChoosingMedia]=useState(false);
  const [inputKind, setInputKind] = useState('file'), [videoUrl, setVideoUrl] = useState('');
  const [readyUrl, setReadyUrl] = useState(null);
  const [inputError, setInputError] = useState('');
  const [urlListener, setUrlListener] = useState({ status: 'pending', attempt: 0 });
  const activeUrl = useRef(null);
  const mediaChoiceActive = useRef(false), snapshotRefresh = useRef(null);
  const [runtime, setRuntime] = useState(null),[runtimeError, setRuntimeError] = useState('');
  const [mode, setMode] = useState('generate'),[scope, setScope] = useState('all'),[hostSnapshot, setHostSnapshot] = useState(null);
  const [stemModels, setStemModels] = useState([]), [stemModel, setStemModel] = useState('');
  const [stemSelected, setStemSelected] = useState(() => namedStems.map(([id]) => id));
  const [stemEnhance, setStemEnhance] = useState(false);
  const canEnhanceStems = stemModels.some(model => model.id === stemModel && model.canEnhance === true);
  const [stemError, setStemError] = useState('');
  const [stemResult, setStemResult] = useState(null);
  const [savingStems, setSavingStems] = useState(false), [savedStems, setSavedStems] = useState('');
  const stemMode = mode === 'stems';
  useEffect(() => {
    if (!stemMode) return;
    let current = true;
    invoke('list_stem_models').then(models => {
      if (!current) return;
      setStemModels(models);
      setStemModel(previous => selectStemModel(models, previous));
      setStemError('');
    }).catch(error => {
      if (!current) return;
      setStemModels([]);
      setStemModel('');
      setStemError(String(error));
    });
    return () => { current = false; };
  }, [stemMode]);

  async function saveStems() {
    if (!stemResult || savingStems) return;
    setSavingStems(true);
    try {
      const path = await invoke('save_stem_result', { requestId: stemResult.id, title: stemT('选择分轨保存文件夹') });
      if (path) setSavedStems(path);
    } catch (error) { setStatus(String(error)); }
    finally { setSavingStems(false); }
  }

  async function keepOriginalStems() {
    if (!stemResult?.needsOriginalConfirmation) return;
    try {
      await invoke('accept_original_stems', { requestId: stemResult.id });
      setStemResult(current => current?.id === stemResult.id
        ? { ...current, needsOriginalConfirmation: false } : current);
    } catch (error) { setStatus(String(error)); }
  }

  async function closeStems() {
    if (!stemResult) return;
    try {
      await invoke('discard_stem_result', { requestId: stemResult.id });
      setStemResult(null);
      setSavedStems('');
    } catch (error) { setStatus(String(error)); }
  }
  const [savedSettings, setSettings] = useState(() => {try {return restoreSettings(JSON.parse(localStorage.getItem('opencc.processing.v1') || 'null'));} catch {return restoreSettings(null);}});
  const settings = React.useMemo(
    () => resolveProcessingDevice(savedSettings, runtime, mode === 'existing' ? 'mt' : 'asr'),
    [savedSettings, runtime, mode],
  );
  const presentation=hostSnapshot?.presentation??context?.presentation;
  const [uiLocale, setUiLocale] = useState(readUiLocalePreference);
  const localization=React.useMemo(() =>
    createUiTranslator(presentation, uiLocale, globalThis.navigator?.languages), [presentation, uiLocale]);
  const stemT = text => stemText(localization.locale, text);
  useEffect(() => {
    let unlisten, disposed = false;
    listen('opencc-stem-progress', ({ payload }) => {
      if (runState.current?.kind !== 'stems' || runState.current.id !== payload.requestId || runState.current.cancelled) return;
      const statuses = {
        prepare: '正在准备分离资源…', decode: '正在读取音轨…',
        separate: '正在分离音轨…', output: '正在准备分轨文件…', enhance: '正在执行 48 kHz 超分…',
      };
      if (payload.phase === 'resource') {
        receiveProgress({kind: 'resource', activity: payload.activity});
      } else if (['separate', 'enhance'].includes(payload.phase) && payload.chunks > 0 && Number.isInteger(payload.chunk)) {
        setStatus(stemT(statuses[payload.phase]) + ' ' + Math.round(100 * payload.chunk / payload.chunks) + '%');
      } else if (statuses[payload.phase]) setStatus(stemT(statuses[payload.phase]));
    }).then(fn => { if (disposed) fn(); else unlisten = fn; }).catch(() => {});
    return () => { disposed = true; unlisten?.(); };
  }, [localization.locale]);

  const updateUiLocale = value => {
    setUiLocale(value);
    try { globalThis.localStorage?.setItem(uiLocalePreferenceKey, value); }
    catch { /* The selection remains active for this window if preferences cannot be written. */ }
  };
  const t=localization.t;
  useWorkspaceLanguage(localization.locale, localization.dir);
  const plan = React.useMemo(() => {if (runtimeError) return { error: '模型目录读取失败，请检查错误详情' };try {return mode === 'existing' ? buildTextPlan(runtime, settings) : buildPlan(runtime, settings, hostSnapshot);} catch {return { error: '模型目录或设置无法解析' };}}, [runtime, settings, mode, hostSnapshot, runtimeError]);
  const [status, updateStatus] = useState('');
  const [progress, setProgress] = useState(null),[elapsedMs, setElapsedMs] = useState(0);
  const progressRun = useRef(null),progressTimer = useRef(null),progressClock = useRef(null),progressAccumulated = useRef(0),progressTaskId = useRef(null),lastProgressPaint = useRef(0);const [busy, setBusy] = useState(false);const [canRetry, setCanRetry] = useState(false);
  const [started, setStarted] = useState(false);
  const [listenerReady, setListenerReady] = useState(false);
  const [observationWarning, setObservationWarning] = useState(false);
  const [undoCandidate, setUndoCandidate] = useState(null);
  const [saveFormatWarning, setSaveFormatWarning] = useState([]);
  const [autoApply, setAutoApply] = useState(true),[heldResult, setHeldResult] = useState(null);
  const [outputChoice, setOutputChoice] = useState('output');
  const isBuzz = context?.source === 'Buzz';
  const canChooseOutput = !!context && (mode === 'existing' || settings.translate);
  const requestedOutput = singleTrackChoice(canChooseOutput ? outputChoice : null);
  const safeExistingAuto = context?.source === 'Subtitle Edit' && hostSnapshot?.capabilities?.safeAutoTranslate === true
    && requestedOutput !== 'source';
  const automaticTarget = automaticGenerationTarget(context?.source, hostSnapshot?.capabilities);
  const [deliverySelection, setDeliverySelection] = useState(null);
  const [preparingTool, setPreparingTool] = useState(false);const toolPreparation = useRef(null);
  const [track, setTrack] = useState('0'),[clipStart, setClipStart] = useState('0'),[clipEnd, setClipEnd] = useState('');
  const active = useRef(null),snapshot = useRef(null),operation = useRef(null),handler = useRef(null),submission = useRef(null),runState = useRef(null),prepared = useRef(null);
  const invoke = useCallback((command, args = {}) => window.__TAURI_INTERNALS__.invoke(command, args), []);
  function clearProgressTimer() {if (progressTimer.current !== null) {clearTimeout(progressTimer.current);progressTimer.current = null;}}
  function setStatus(value) {clearProgressTimer();setProgress(null);updateStatus(value);}
  function beginProgress(id, kind = 'generate') {
    clearProgressTimer();progressRun.current = createProcessingProgress(id, kind);
    // Applying a retained result resumes its processing total. Human preview
    // time stays paused; only a new processing request resets the total.
    if(kind!=='apply'||progressTaskId.current!==id){progressAccumulated.current=0;progressTaskId.current=id;}
    progressClock.current = performance.now();lastProgressPaint.current = -Infinity;setElapsedMs(progressAccumulated.current);setProgress(null);
  }
  function receiveProgress(frame) {
    const previous = progressRun.current,next = acceptProcessingFrame(previous, frame);if (next === previous) return;progressRun.current = next;
    const publish = () => {progressTimer.current = null;const current = progressRun.current;if (!current || current.requestId !== (activeUrl.current?.id ?? active.current) || runState.current?.cancelled) return;lastProgressPaint.current = performance.now();setProgress({ ...current });updateStatus(current.label + '…');};
    const sincePaint = performance.now() - lastProgressPaint.current;
    if (sincePaint >= 250) {clearProgressTimer();publish();} else
    if (progressTimer.current === null) progressTimer.current = setTimeout(publish, Math.max(1, 250 - sincePaint));
  }
  useEffect(() => {if (progressClock.current === null) return;const total=()=>progressAccumulated.current+Math.max(0,performance.now()-progressClock.current);if(!busy){progressAccumulated.current=total();progressClock.current=null;setElapsedMs(progressAccumulated.current);return;}const tick=()=>setElapsedMs(total());tick();const timer=setInterval(tick,1000);return()=>clearInterval(timer);}, [busy]);
  useEffect(() => () => clearProgressTimer(), []);
  const sourceGuardRecorded=useRef(new Set());
  function recordSourceGuard(capture) {try {const observation=capture();if(!observation)return;const key=observation.phase+':'+(observation.requestId??observation.source?.revisionDiagnostics?.snapshotId??'');if(sourceGuardRecorded.current.has(key)||sourceGuardRecorded.current.size>=128)return;sourceGuardRecorded.current.add(key);recordStart('source-guard',observation);}catch{}}
  function recordStart(stage,sourceGuard) {try {void Promise.resolve(invoke('record_start', { stage,...(sourceGuard?{sourceGuard}:{}), hasRandomUuid: typeof globalThis.crypto?.randomUUID === 'function', hasStructuredClone: typeof globalThis.structuredClone === 'function', hasSubtleDigest: typeof globalThis.crypto?.subtle?.digest === 'function' })).catch(() => {});} catch {}}
  async function refreshHostSnapshot() {
    if(mediaChoiceActive.current)return null;
    if(snapshotRefresh.current)return snapshotRefresh.current;
    const request=(async()=>{try {const after = await invoke('host_request', { action: 'snapshot', payload: {} });recordSourceGuard(()=>sourceSnapshotObservation(after.payload,'focus'));if (after.status !== 'ok' || !after.payload) return null;setHostSnapshot(after.payload);return after.payload;} catch {return null;}})();
    snapshotRefresh.current=request;
    try{return await request;}finally{if(snapshotRefresh.current===request)snapshotRefresh.current=null;}
  }
  useEffect(()=>{const refresh=()=>{if(!busy&&!preparingTool)void refreshHostSnapshot();};window.addEventListener?.('focus',refresh);return()=>window.removeEventListener?.('focus',refresh);},[busy,preparingTool]);
  async function recordCancel(run, phase, result = null) {
    if (phase === 'outcome') {if (run.outcomeRecorded) return;run.outcomeRecorded = true;}
    const terminalStatus = ['succeeded', 'failed', 'cancelled', 'noSpeech'].includes(result?.status) ? result.status : null;
    const workerExited = result && typeof result.exitCode === 'number' ? true : null;
    try {await invoke('record_cancel', { requestId: run.id, phase, requestedUtc: run.requestedUtc, ackReceived: run.ackReceived, cancelAccepted: run.cancelAccepted, terminalStatus, workerExited, applyAttempted: false });}
    catch {setObservationWarning(true);}
  }
  handler.current = async (message) => {
    if (message.kind === 'hostExited') {if (active.current) {const run = runState.current;active.current = null;runState.current = null;if (run?.cancelled) await recordCancel(run, 'outcome');try {await invoke('release_media');} catch {}setBusy(false);setStarted(false);setStatus('任务进程已退出，请检查结果。');}return;}
    if (message.requestId !== active.current) return;
    if (message.kind === 'prepared') {prepared.current = message.audio;if (!runState.current?.cancelled) setStatus('媒体准备完成，正在启动识别…');return;}
    if (message.kind === 'cancel') {if (runState.current) {runState.current.ackReceived = true;runState.current.cancelAccepted = typeof message.accepted === 'boolean' ? message.accepted : null;}return;}
    if (message.kind === 'error') {const run = runState.current;active.current = null;runState.current = null;if (run?.cancelled) await recordCancel(run, 'outcome');setBusy(false);setStarted(false);setStatus(generationErrorMessage(message.error));return;}
    if (message.kind === 'event') {if (message.frame?.kind === 'observationError') setObservationWarning(true);else if (!runState.current?.cancelled) receiveProgress(message.frame);return;}
    if (message.kind !== 'terminal') return;
    active.current = null;setStarted(false);const result = message.result ?? message;const previousRun = runState.current;runState.current = null;
    if (previousRun?.cancelled) await recordCancel(previousRun, 'outcome', message.result ?? null);
    const emptyGeneration = result.status === 'noSpeech' ||
      (previousRun?.kind !== 'translate' && result.status === 'succeeded' && isEmptySubtitleTrack(result.transcript?.segments));
    if (result.status !== 'succeeded' || !result.transcript || emptyGeneration) {
      const retainedSource = previousRun?.kind !== 'translate' && result.sourceTranscript &&
        !isEmptySubtitleTrack(result.sourceTranscript.segments);
      if (retainedSource) {
        try {
          const source = prepared.current ? alignClipTranscript(result.sourceTranscript, prepared.current, context.sessionId, snapshot.current.visible.media.filePath) : result.sourceTranscript;
          const retained = { variants: { source }, choice: 'source', source: snapshot.current, sourceSessionId: context.sessionId, preparedAudio: prepared.current, operationId: operation.current, requestId: message.requestId, attempted: false, target: null, payload: null, applied: false, alignmentError: null };recordSourceGuard(()=>generatedSourceObservation(retained));setHeldResult(retained);
          setStatus(result.status === 'cancelled' ? '任务已取消。' : (retainedTranslationLanguageUiMessage(result, t) ?? '原文已保留，翻译或处理未完成。'));
        } catch (error) {setStatus(`原文时间轴未确认：${String(error)}`);}
      } else setStatus(emptyGeneration ? "未生成字幕。请检查音轨和所选区间，或选择支持音频语种的模型后重试。" : result.status === 'cancelled' ? '任务已取消。' : generationErrorMessage(result.error));
      try {await invoke('release_media');} catch {setObservationWarning(true);}
      setBusy(false);setCanRetry(Boolean(retainedSource && result.sourceRetained));return;
    }
    if (previousRun?.kind === 'translate') {
      setStatus('正在校验翻译结果…');
      const rows = result.transcript.cues, source = previousRun.snapshot, indices = previousRun.indices;
      try {
        if (!Array.isArray(rows) || rows.length !== indices.length) throw Error('翻译结果不完整');
        const changes = rows.map((row, n) => {const index = indices[n],cue = source.visible.subtitles[index];
          const startMs = Math.round(Number(cue.start) * 1000),endMs = Math.round(Number(cue.end) * 1000);
          if (row.id !== String(index) || row.sourceText !== cue.text || row.startMs !== startMs || row.endMs !== endMs || typeof row.translatedText !== 'string' || !row.translatedText.trim()) throw Error('翻译结果与来源不匹配');
          return { index, sourceText: row.sourceText, translatedText: row.translatedText, startMs, endMs };});
        const preview = (key) => ({ segments: changes.map((c) => ({ start: c.startMs / 1000, end: c.endMs / 1000, text: key === 'source' ? c.sourceText : c.translatedText })) });
        const variants = { output: preview('output'), source: preview('source') };
        variants.bilingual = bilingualTranscript(variants.source, variants.output, variants.output.segments);
        const item = { kind: 'translate', variants, choice: singleTrackChoice(previousRun.outputChoice), translated: true, source, sourceSessionId: context.sessionId, changes, scope: previousRun.scope, options: previousRun.options, operationId: operation.current, requestId: message.requestId, attempted: false, payload: null, target: null, applied: false };
        const subtitleEdit = context.source === 'Subtitle Edit';
        const scheduled = !previousRun.cancelled && source.capabilities?.safeAutoTranslate === true &&
          item.choice === 'output' && (!subtitleEdit || previousRun.autoTranslationRequested);
        item.autoApplyScheduled = scheduled;
        recordSourceGuard(()=>generatedSourceObservation(item));setHeldResult(item);setStatus('译文已保留，请预览。');
        if (scheduled) {await sendHeld(item, 'translate', subtitleEdit);}
      } catch (error) {
        setStatus(`翻译结果未确认：${String(error)}`);
      } finally {setBusy(false);}return;
    }
    setStatus('正在校验字幕与时间轴…');
    let transcript = result.transcript,sourceTranscript = result.sourceTranscript ?? null,alignmentError = null;
    try {
      if (prepared.current) transcript = alignClipTranscript(result.transcript, prepared.current, context.sessionId, snapshot.current.visible.media.filePath);
      if (prepared.current && sourceTranscript) sourceTranscript = alignClipTranscript(sourceTranscript, prepared.current, context.sessionId, snapshot.current.visible.media.filePath);
    } catch (error) {alignmentError = String(error);}
    let variants;try {variants = resultVariants(transcript, sourceTranscript, previousRun?.translated === true);} catch (error) {alignmentError = String(error);variants = { output: transcript };}
    const requestedChoice = singleTrackChoice(previousRun?.outputChoice);
    const choice = generatedResultChoice(variants, requestedChoice);
    const hasRequestedChoice = choice === requestedChoice && Boolean(variants[choice]);
    const autoTarget = previousRun?.autoApplyTarget;
    const autoApplyScheduled = Boolean(!alignmentError && hasRequestedChoice && autoTarget && !previousRun.cancelled &&
      automaticGenerationTarget(context?.source, snapshot.current?.capabilities) === autoTarget);
    const held = { variants, autoApplyScheduled, choice, translated: !!previousRun?.translated, source: snapshot.current, sourceSessionId: context.sessionId, preparedAudio: prepared.current, operationId: operation.current, requestId: message.requestId, attempted: false, target: null, payload: null, applied: false, alignmentError };
    recordSourceGuard(()=>generatedSourceObservation(held));setHeldResult(held);setCanRetry(false);
    if (alignmentError) {try {await invoke('release_media');} catch {setObservationWarning(true);}setStatus(`结果已保留，但时间轴校验未通过：${alignmentError}`);setBusy(false);return;}
    if (autoApplyScheduled) {await sendHeld(held, autoTarget, true);return;}
    try {await invoke('release_media');} catch {setObservationWarning(true);}
    setStatus(previousRun?.cancelled ? '结果已保留，未自动送回。' : '结果已生成，请预览并选择送回方式。');
    setBusy(false);
    if (context.source === 'Subtitle Edit' && !previousRun?.cancelled) void refreshHostSnapshot();
  };
  async function acceptApply(current,reply) {
    const observation=describeApply(context?.source,reply,current.operationId,current.target);
    if(observation.displayed===true){
      current={...current,applied:true,...(observation.saveAsRequired?{saveAsRequired:true,suggestedFileName:observation.suggestedFileName}:{})};setHeldResult(current);
      setUndoCandidate(undoOffer(context?.source,reply,current.operationId,current.source.documentId,current.target));
      const fresh=await refreshHostSnapshot();if(!fresh)setObservationWarning(true);
      setSaveFormatWarning(formatWarnings(context?.source,{...current.source,outputFormat:fresh?.outputFormat??null},current.variants[current.choice],current.kind==='translate'?'translate':'generate'));
    }
    setStatus(observation.presentation);return {current,observation};
  }
  async function sendHeld(item, target, automatic = false) {
    if (isBuzz && (automatic || target !== 'new-document')) return;
    if (!item || item.alignmentError || item.applied || singleTrackChoice(item.choice) !== item.choice || !item.variants[item.choice]) return;
    if (!busy || progressRun.current?.requestId !== item.requestId) beginProgress(item.requestId, 'apply');
    setBusy(true);setStatus('正在核对结果与宿主…');
    let current = item,startedUtc = null,startedClock = null,observation = { status: 'unknown', displayed: null, persisted: null },stateProbe = null,toolLeaseId = null;
    try {
      if (current.attempted) {
        if (current.target !== target) throw Error('上次送回状态未确认，不能改变目标');
        const query = await invoke('host_request', { action: 'query-apply', payload: { targetOperationId: current.operationId, sourceSessionId: current.sourceSessionId } });
        const state = queryApplyState(query, current.operationId);
        if (state === 'applied') {
          if(current.target==='current-new-document'||isBuzz){await acceptApply(current,{status:query.status,payload:query.payload.receipt??query.payload.reply?.payload});return;}
          current = { ...current, applied: true };setHeldResult(current);setStatus('此前已送回，无需重复创建。');return;
        }
        if (state !== 'not_found') throw Error(state === 'in_progress' ? '上次送回仍在进行' : `上次送回状态未知，请保留结果并核实宿主${hostErrorDetail(query) ? `。原因：${hostErrorDetail(query)}` : ''}`);
        if (target === 'new-window') current = { ...current, operationId: newId(), attempted: false, payload: null };
      }
      const source = current.source;
      if (!current.payload) {
        const latest = await invoke('host_request', { action: 'snapshot', payload: {} });
        recordSourceGuard(()=>firstFillSourceObservation(current,latest));
        if (latest.status !== 'ok' || latest.payload?.documentId !== source.documentId || latest.payload?.documentRevision !== source.documentRevision || latest.payload?.sourceSessionId != null && latest.payload.sourceSessionId !== current.sourceSessionId) {
          if (context?.source !== 'Subtitle Edit') throw Error('来源文档或会话已变化，结果仍保留');
          const changed = latest.status === 'ok' && resultSourceChanged(current, latest.payload);
          if (changed) setHostSnapshot(latest.payload);
          setHeldResult(current);
          setStatus(changed ? '来源已变化，结果未覆盖原文档。' : '无法刷新来源，结果仍保留。');
          return;
        }
        if (automatic && (target === 'translate' ? latest.payload.capabilities?.safeAutoTranslate !== true
          : automaticGenerationTarget(context?.source, latest.payload.capabilities) !== target)) {
          setHeldResult({ ...current, autoApplyScheduled: false });
          setHostSnapshot(latest.payload);
          setStatus('结果已生成，请预览并选择送回方式。');
          return;
        }
        const capability = target === 'translate' ? 'translate' : target === 'current-new-document' ? 'currentNewDocument' : target === 'new-window' ? 'createNewWindow' : target === 'new-document' ? 'createNewDocument' : 'createNew';
        if (!latest.payload?.capabilities?.[capability]) throw Error('当前宿主没有声明此安全目标');
        let payload;
        if (current.kind === 'translate') {
          if (!translationScopes(latest.payload).includes(current.scope) || current.scope === 'selected' && JSON.stringify(latest.payload.selectedIndices) !== JSON.stringify(source.selectedIndices)) throw Error('翻译范围或选区已变化');
          const changes = current.changes.map((cue, index) => ({ ...cue, translatedText: current.variants[current.choice].segments[index].text }));
          payload = { target: 'translate', scope: current.scope, ...(context.source === 'Subtitle Edit' && automatic ? { automatic: true } : {}), ...(context.source === 'AutoSubs' && current.scope === 'selected' ? { selectedIndices: [...source.selectedIndices] } : {}), documentId: source.documentId, documentRevision: source.documentRevision, sourceLanguage: current.options.sourceLanguage, targetLanguage: current.choice === 'source' ? current.options.sourceLanguage : current.options.targetLanguage, changes, resultDigest: await documentDigest(changes) };
        } else {
          const transcript = current.variants[current.choice];
          payload = { target, documentId: source.documentId, documentRevision: source.documentRevision, transcript, resultDigest: await documentDigest(transcript), sourceMediaPath: source.visible.media.filePath, ...(isBuzz ? { outputTranslated: current.translated === true && current.choice !== 'source' } : {}), ...(current.preparedAudio ? { preparedAudio: current.preparedAudio } : {}) };
        }
        current = { ...current, target, payload };
      }
      if (target === 'new-window') {
        setStatus('正在准备目标媒体…');
        const probe = await invoke('host_request', { action: 'media-tool-probe', payload: { sourceSessionId: current.sourceSessionId } });
        if (probe.status !== 'ok' || typeof probe.payload?.usable !== 'boolean') throw Error('无法确认媒体工具状态');
        let mediaTool;
        if (probe.payload.usable) {
          if (typeof probe.payload.path !== 'string' || !probe.payload.path || !/^[0-9a-f]{64}$/i.test(probe.payload.sha256 ?? '')) throw Error('媒体工具回执无效');
          mediaTool = { path: probe.payload.path, sha256: probe.payload.sha256, origin: 'host' };
        } else {
          const preparation = { operationId: current.operationId, cancelled: false };toolPreparation.current = preparation;setPreparingTool(true);
          let lease;try {lease = await invoke('ensure_media_tool', { operationId: current.operationId });} finally {setPreparingTool(false);toolPreparation.current = null;}
          toolLeaseId = lease?.leaseId ?? null;
          if (preparation.cancelled) throw Error('已取消媒体准备');
          if (lease?.schema !== 'OpenCC.MediaToolLease/1' || lease.sourceSessionId !== current.sourceSessionId || lease.operationId !== current.operationId || !toolLeaseId) throw Error('媒体工具交接身份不匹配');
          mediaTool = lease;
        }
        const latest = await invoke('host_request', { action: 'snapshot', payload: {} });
        if (latest.status !== 'ok' || latest.payload?.documentId !== source.documentId || latest.payload?.documentRevision !== source.documentRevision) throw Error('准备期间来源已变化');
        current = { ...current, payload: { ...current.payload, mediaTool } };
      }
      if (['AutoSubs', 'Buzz'].includes(context?.source) && current.kind !== 'translate') {
        if (current.preparedAudio) await invoke('verify_prepared', { prepared: current.preparedAudio });else
        await invoke('verify_direct', { identity: current.variants[current.choice].inputIdentity });
      }
      current = { ...current, attempted: true };setHeldResult(current);
      startedUtc = new Date().toISOString();startedClock = performance.now();
      setStatus('正在送回字幕，确认显示与保存…');
      const reply = await invoke('host_request', { action: 'apply', operationId: current.operationId, payload: current.payload });
      ({current,observation}=await acceptApply(current,reply));
      if (context?.source === 'AutoSubs') stateProbe = reply?.payload?.stateProbe ?? null;
    } catch (error) {setHeldResult(current);setStatus(`结果已保留：${String(error)}`);} finally {
      if (startedUtc !== null) {
        try {await invoke('record_apply', { requestId: current.requestId, operationId: current.operationId, startedUtc, finishedUtc: new Date().toISOString(), elapsedMs: performance.now() - startedClock, status: observation.status, hostError: observation.hostError ?? null, displayed: observation.displayed, persisted: observation.persisted, submittedUtc: submission.current?.utc ?? null, submitToReplyMs: submission.current ? performance.now() - submission.current.clock : null });}
        catch {setObservationWarning(true);}
        if (context?.source === 'AutoSubs') {try {await invoke('record_state_probe', { requestId: current.requestId, stateProbe });} catch {setObservationWarning(true);}}
      }
      try {await invoke('release_media');} catch {setObservationWarning(true);}
      if (toolLeaseId) {try {await invoke('release_media_tool', { leaseId: toolLeaseId });} catch {setObservationWarning(true);}}
      setBusy(false);
    }
  }
  async function checkPrevious(item) {
    if (!item?.attempted || item.applied) return;
    setBusy(true);
    try {
      const reply = await invoke('host_request', { action: 'query-apply', payload: { targetOperationId: item.operationId, sourceSessionId: item.sourceSessionId } });
      const state = queryApplyState(reply, item.operationId);
      if (state === 'applied') {if(item.target==='current-new-document'||isBuzz)await acceptApply(item,{status:reply.status,payload:reply.payload.receipt??reply.payload.reply?.payload});else{setHeldResult({ ...item, applied: true });setStatus('此前已送回，无需重复创建。');}} else
      if (state === 'not_found') {setHeldResult({ ...item, attempted: false, operationId: newId(), payload: null, target: null });setStatus('确认未送回，可重新选择结果与目标。');} else
      setStatus(state === 'in_progress' ? '上次送回仍在进行，结果已保留。' : `上次送回状态未知，结果已保留。${hostErrorDetail(reply) ? ` 原因：${hostErrorDetail(reply)}` : ''}`);
    } catch {setStatus('无法核实上次送回，结果已保留。');} finally {setBusy(false);}
  }
  async function saveResult(item) {
    if (!item || item.alignmentError || singleTrackChoice(item.choice) !== item.choice || !item.variants[item.choice]) return;
    setBusy(true);
    try {
      const reply = await invoke('save_result_srt', { transcript: item.variants[item.choice] });
      setStatus(reply?.status === 'saved' ? `已保存新字幕文件：${reply.path}` : '已取消保存，结果仍保留。');
    } catch (error) {setStatus(`未保存，结果仍保留：${String(error)}`);} finally {setBusy(false);}
  }
  async function returnToFileHost(item) {
    if (busy || !item?.choice || item.alignmentError) return;
    setBusy(true);
    try {
      const reply = await invoke('return_file_host_result', { transcript: item.variants[item.choice] });
      const saved = reply.sidecar || reply.path;
      let message;
      switch (context.source) {
        case 'Aegisub':
          message = reply.status === 'loaded'
            ? t('字幕已加入所选 Aegisub 文档。请保存文档以保留字幕。')
            : t('字幕已准备好，请在 Aegisub 中选择 OpenCC → 取回字幕。');
          break;
        case 'IINA':
          message = t('字幕已保存并交给播放器。');
          break;
        case 'VLC':
          message = reply.status === 'loaded'
            ? t('字幕已保存并交给播放器。')
            : t('字幕已保存，请在 VLC 的 OpenCC 菜单再选择一次 OpenCC。');
          break;
        case 'PotPlayer':
          message = reply.sidecar
            ? t('字幕已保存。再次选择 OpenCC Offline，PotPlayer 会重开当前视频并载入字幕。')
            : t('字幕已保存。请在 PotPlayer 中手动载入以下 SRT。');
          break;
        default:
          message = t('字幕已保存。');
      }
      setStatus(saved ? message + ' ' + saved : message);
      setHeldResult({ ...item, applied: true });
    } catch (error) {
      setStatus(String(error));
    } finally {
      setBusy(false);
    }
  }
  async function cancelToolPreparation() {
    const preparation = toolPreparation.current;if (!preparation || preparation.cancelled) return;preparation.cancelled = true;setStatus('正在取消媒体准备…');
    try {await invoke('cancel_media_tool', { operationId: preparation.operationId });} catch (error) {setStatus(`取消尚未确认：${String(error)}`);}
  }
  useEffect(() => {
    let unlisten,disposed = false;
    invoke('get_source_context').then((source) => {
      if (source?.fileHost && Number.isInteger(source.audioTrack)) setTrack(source.audioTrack > 0 ? String(source.audioTrack + 1) : '0');
      setContext(source);
    }).catch(() => setContext(null));
    invoke('host_request', { action: 'snapshot', payload: {} }).then((r) => {recordSourceGuard(()=>sourceSnapshotObservation(r.payload,'initial'));if (!disposed && r.status === 'ok') setHostSnapshot(r.payload);}).catch(() => {});
    invoke('get_runtime_status').then((result) => {if (!disposed) {setRuntime(result.status);void refreshHostSnapshot();}}).catch((error) => {if (!disposed) setRuntimeError(String(error));});
    listen('opencc-worker', (event) => {void handler.current?.(event.payload);}).then((fn) => {if (disposed) fn();else {unlisten = fn;setListenerReady(true);}}).catch(() => setStatus('无法接收任务状态。'));
    return () => {disposed = true;unlisten?.();};
  }, []);
  useEffect(() => {
    let unlisten, disposed = false;
    listen('opencc-url-media', ({ payload }) => {
      const op = activeUrl.current;
      if (!op || payload?.operationId !== op.id || payload.sourceSessionId !== op.session) return;
      if (op.cancelled) {
        if (!op.cancelDispatched) {
          op.cancelDispatched = true;
          void invoke('cancel_url_media', { operationId: op.id }).catch(() => {});
        }
        return;
      }
      receiveProgress({ kind: 'mediaDownload', activity: payload });
    }).then(fn => {
      if (disposed) fn();
      else {
        unlisten = fn;
        setUrlListener(state => ({ ...state, status: 'ready' }));
      }
    }).catch(() => {
      if (!disposed) setUrlListener(state => ({ ...state, status: 'failed' }));
    });
    return () => {disposed = true;unlisten?.();};
  }, [urlListener.attempt]);
  useEffect(() => {try {localStorage.setItem('opencc.processing.v1', JSON.stringify(savedSettings));} catch {setObservationWarning(true);}}, [savedSettings]);
  async function fetchSubmittedUrl(run, url, source) {
    run.session = context.sessionId;
    activeUrl.current = run;
    let receipt;
    let committed = false;
    try {
      if (source.sourceSessionId !== run.session) throw Error('无法读取当前来源');
      receipt = await invoke('fetch_url_media', { operationId: run.id, url: url.href });
      if (receipt?.schema !== 'OpenCC.UrlMedia/1' || receipt.sourceSessionId !== run.session || receipt.operationId !== run.id ||
          typeof receipt.leaseId !== 'string' || !receipt.leaseId || typeof receipt.filePath !== 'string' ||
          !/^(?:[a-z]:[\\/]|\/|\\\\)/i.test(receipt.filePath) || !/^[a-f0-9]{64}$/i.test(receipt.sha256 ?? '') ||
          !Number.isSafeInteger(receipt.bytes) || receipt.bytes <= 0) throw Error('媒体工具交接身份不匹配');
      if (run.cancelled) return source;
      const after = await invoke('host_request', { action: 'snapshot', payload: {} });
      if (run.cancelled) return source;
      const current = after?.payload;
      if (after?.status !== 'ok' || current?.sourceSessionId !== run.session || current.documentId !== source.documentId ||
          current.documentRevision !== source.documentRevision) throw Error('来源文档或会话已变化，结果仍保留');
      delete mediaInput.current.nativeChoiceOperationId;
      mediaInput.current.selectedPath = receipt.filePath;
      setChosenMediaPath(receipt.filePath);
      setReadyUrl({ value: url.href, path: receipt.filePath, title: receipt.title });
      committed = true;
      return current;
    } catch (error) {
      if (run.cancelled) return source;
      throw error;
    } finally {
      activeUrl.current = null;
      if (!committed && receipt?.sourceSessionId === run.session && receipt.operationId === run.id && typeof receipt.leaseId === 'string') {
        try { await invoke('release_url_media', { leaseId: receipt.leaseId }); } catch { setObservationWarning(true); }
      }
    }
  }
  async function chooseMediaInput(){
    if(busy||pendingMedia||choosingMedia||mediaChoiceActive.current)return;
    setInputError('');
    // Returning focus from the original picker must not launch a background
    // snapshot while this same choice is reading/associating its media source.
    mediaChoiceActive.current=true;setChoosingMedia(true);
    try{
      if(snapshotRefresh.current)await snapshotRefresh.current;
      const reply=await chooseAndPrepareInputMedia({invoke,state:mediaInput.current,context,title:t('选择媒体文件…'),makeId:newId,windows:runtime?.profiles?.some(p=>p.platform==='windows-x86_64')});
      if(reply.status==='selected'){
        if (isBuzz) {
          const current = await invoke('host_request', { action: 'snapshot', payload: {} });
          if (current.status !== 'ok' || !current.payload) throw Error('无法读取当前来源');
          const { documentId, documentRevision } = current.payload;
          const selected = await invoke('host_request', { action: 'select-buzz-media', operationId: newId(),
            payload: { path: reply.path, documentId, documentRevision } });
          if (selected.status !== 'ok' || selected.payload.visible?.media?.mode !== 'file') {
            mediaInput.current.selectedPath = current.payload.visible?.media?.filePath ?? null;
            throw Error(hostErrorDetail(selected) ?? '无法读取当前来源');
          }
          const source = selected.payload;
          mediaInput.current.selectedPath = source.visible.media.filePath;
          setChosenMediaPath(source.visible.media.filePath);
          setHostSnapshot(source);
          setContext(await invoke('get_source_context'));
          setStatus('来源状态已刷新。');
          return;
        }
        setChosenMediaPath(reply.path);
        if(reply.preparation){
          const ready=reply.preparation;
          setPendingMedia(!!mediaInput.current.pending);
          if(ready.status==='ready'){setContext(ready.context);setHostSnapshot(ready.source);setStatus('来源状态已刷新。');if(ready.leaseReleaseFailed)setObservationWarning(true);}
          else setStatus(ready.status==='failed'?'请检查设置':'媒体关联状态尚未确认，输入和结果仍保留。');
        }
      }
    }
    catch(error){setChosenMediaPath(mediaInput.current.selectedPath);setPendingMedia(!!mediaInput.current.pending);setStatus('无法处理：'+String(error));}finally{mediaChoiceActive.current=false;setChoosingMedia(false);}
  }
  async function checkMediaInput(){
    if(busy||!mediaInput.current.pending)return;setBusy(true);
    try{const reply=await queryMediaPreparation({invoke,state:mediaInput.current,makeId:newId});setPendingMedia(!!mediaInput.current.pending);
      if(reply.status==='ready'){setContext(reply.context);setHostSnapshot(reply.source);setStatus('来源状态已刷新。');if(reply.leaseReleaseFailed)setObservationWarning(true);}
      else setStatus(reply.status==='failed'?'请检查设置':'媒体关联状态尚未确认，输入和结果仍保留。');
    }finally{setBusy(false);}
  }
  async function processInput() {
    if (processingLocked || runState.current || mediaChoiceActive.current) return;
    setInputError('');
    if (mode !== 'existing') {
      if (inputKind === 'url' && !submittedUrl) {
        setInputError(hasUrlInput ? '请输入有效的 HTTP 或 HTTPS 视频 URL。' : '请输入 HTTP 或 HTTPS 视频链接。');
        return;
      }
      if (inputKind === 'file' && !inputMediaPath) {
        setInputError('请先选择媒体文件');
        return;
      }
      if (inputKind === 'url' && urlListener.status !== 'ready') {
        setInputError(urlListenerMessage);
        return;
      }
    }
    if (pendingMedia && mode !== 'existing') {
      await checkMediaInput();
      return;
    }
    if (!listenerReady) {
      setInputError('无法接收任务状态。');
      return;
    }
    if (mode === 'existing') await startTranslation();
    else await start();
  }

  async function start() {
    setSaveFormatWarning([]);
    if (stemMode ? (!stemModel || !stemSelected.length) : !plan.selection) {setStatus(stemMode ? stemT('请选择分离模型与声部。') : plan.error || '请检查设置');return;}
    let run = null,stage = '准备任务';
    try {
      recordStart('preflight');
      const selected = stemMode ? {} : cloneSettings(plan.selection);
      selected.media = parseMediaSelection(track, clipStart, clipEnd);prepared.current = null;
      submission.current = { utc: new Date().toISOString(), clock: performance.now() };
      run = { kind: stemMode ? 'stems' : 'subtitles', cancelled: false, id: newId(), started: false, requestedUtc: null, ackReceived: false, cancelAccepted: null, translated: !!selected.translation, outputChoice: selected.translation ? requestedOutput : 'output', autoApplyTarget: submittedAutoTarget };runState.current = run;beginProgress(run.id);
      setBusy(true);setStarted(false);setCanRetry(false);setUndoCandidate(null);setObservationWarning(false);setStatus('正在准备…');
      if (urlNeedsDownload) {
        mediaChoiceActive.current = true;
        if (snapshotRefresh.current) await snapshotRefresh.current;
      }
      stage = '读取宿主状态';
      recordStart('host-snapshot');
      await invoke('release_media');
      const response = await invoke('host_request', { action: 'snapshot', payload: {} });
      if (run.cancelled) {await recordCancel(run, 'outcome');runState.current = null;setBusy(false);setStatus(urlNeedsDownload ? '已取消媒体准备' : '已停止送回结果。');return;}
      if (response.status !== 'ok' || !response.payload) throw Error('无法读取当前来源');
      let source = response.payload;
      if (urlNeedsDownload) {
        stage = '准备媒体与资源';
        setStatus('正在准备目标媒体…');
        source = await fetchSubmittedUrl(run, submittedUrl, source);
        if (run.cancelled) {
          await recordCancel(run, 'outcome');
          runState.current = null;
          setBusy(false);
          setStatus('已取消媒体准备');
          return;
        }
      }
      setHostSnapshot(source);
      if (source.sourceSessionId != null && source.sourceSessionId !== context?.sessionId) throw Error('来源会话已变化');
      if(context?.source==='Subtitle Edit'||context?.source==='AutoSubs'&&mediaInput.current.selectedPath){
        stage='准备媒体与资源';setStatus('正在准备目标媒体…');
        const input=await prepareSelectedMedia({invoke,state:mediaInput.current,context,source,makeId:newId,windows:runtime?.profiles?.some(p=>p.platform==='windows-x86_64'),cancelled:()=>run.cancelled,onTool:value=>{toolPreparation.current=value;setPreparingTool(!!value);}});
        setPendingMedia(!!mediaInput.current.pending);
        if(input.status!=='ready'){runState.current=null;setBusy(false);setStatus(input.status==='failed'?'请检查设置':'媒体关联状态尚未确认，输入和结果仍保留。');return;}
        setContext(input.context);source=input.source;setHostSnapshot(source);if(input.leaseReleaseFailed)setObservationWarning(true);
        if(run.cancelled){await recordCancel(run,'outcome');runState.current=null;setBusy(false);setStatus('已停止送回结果。');return;}
      }
      if (source.visible.media?.mode !== 'file' || !source.visible.media.filePath) throw Error('请先选择媒体文件');
      snapshot.current = source;operation.current = newId();const id = run.id;active.current = id;
      stage = '启动任务进程';
      recordStart('invoke-start');
      if (stemMode) {
        run.started = true;
        const result = await invoke('start_stem_separation', {
          mediaPath: source.visible.media.filePath,
          requestId: id,
          selection: { model: stemModel, selected: stemSelected, enhance: canEnhanceStems && stemEnhance, ...selected.media },
        });
        if (run.cancelled) {
          await invoke('discard_stem_result', { requestId: id });
          setStemResult(null);
          setSavedStems('');
          setStatus(stemT('已取消音轨分离。'));
        } else {
          setSavedStems('');
          setStemResult(result);
          setStatus(stemT('分轨已完成。'));
        }
        active.current = null;
        runState.current = null;
        setBusy(false);
        return;
      }
      await invoke('start_generation', { mediaPath: source.visible.media.filePath, requestId: id, selection: selected });run.started = true;
      recordStart('start-returned');
      if (run.cancelled) {if (active.current === id) await invoke('cancel_generation', { requestId: id });return;}
      if (active.current === id) {setStarted(true);if (!progressRun.current?.hasFeedback) setStatus('任务已启动，正在准备媒体与模型…');}
    } catch (error) {
      recordStart(stage === '准备任务' ? 'failed-preflight' : stage === '读取宿主状态' ? 'failed-host-snapshot' : 'failed-invoke-start');
      active.current = null;
      runState.current = null;
      if (run?.cancelled) await recordCancel(run, 'outcome');
      setBusy(false);
      const code = error instanceof Error ? error.message : error;
      const urlFailure = urlNeedsDownload && stage === '准备媒体与资源' && urlConnectionFailures.get(code);
      const failure = urlFailure
        ? { ...uiMessage(urlFailure), diagnostic: code }
        : `${stage}失败：${String(error)}`;
      setStatus(run?.cancelled ? '已停止送回结果。' : failure);
    }
    finally {
      if (urlNeedsDownload) mediaChoiceActive.current = false;
    }
  }
  async function startTranslation() {
    recordStart('translate-click');
    setSaveFormatWarning([]);
    if (!plan.options) {setStatus(plan.error || '请检查翻译设置');return;}
    if (scope === 'selected' && selectedAvailability !== 'available') {
      setStatus(selectedAvailability === 'selection-required' ? '请先在编辑器中选择要翻译的正文字幕行。' : '当前文档不支持所选翻译范围');
      return;
    }
    submission.current = { utc: new Date().toISOString(), clock: performance.now() };
    let run;try {run = { cancelled: false, kind: 'translate', id: newId(), started: false, requestedUtc: null, ackReceived: false, cancelAccepted: null, scope, outputChoice: requestedOutput, autoTranslationRequested: safeExistingAuto && autoApply };} catch (error) {setStatus(`准备翻译失败：${String(error)}`);return;}runState.current = run;beginProgress(run.id, 'translate');
    setBusy(true);setCanRetry(false);setUndoCandidate(null);setStatus('正在检查字幕…');
    try {
      const reply = await invoke('host_request', { action: 'snapshot', payload: {} });
      if (run.cancelled) {await recordCancel(run, 'outcome');runState.current = null;setBusy(false);setStatus('已停止送回结果。');return;}
      const source = reply.payload;
      if (reply.status !== 'ok' || !source) throw Error('当前文档不支持所选翻译范围');
      setHostSnapshot(source);
      if (scope === 'selected' && selectedTranslationAvailability(source, context?.source) === 'selection-required') {
        active.current = null;runState.current = null;setBusy(false);
        setStatus('请先在编辑器中选择要翻译的正文字幕行。');
        return;
      }
      if (!translationScopes(source).includes(scope)) throw Error('当前文档不支持所选翻译范围');
      run.autoTranslationRequested = run.autoTranslationRequested && source.capabilities?.safeAutoTranslate === true
        && source.sourceSessionId === context.sessionId && hostSnapshot.sourceSessionId === context.sessionId
        && source.documentId === hostSnapshot.documentId && source.documentRevision === hostSnapshot.documentRevision
        && (scope !== 'selected' || JSON.stringify(source.selectedIndices) === JSON.stringify(hostSnapshot.selectedIndices));
      const indices = scope === 'all' ? source.visible.subtitles.map((_, i) => i) : source.selectedIndices;
      if (!Array.isArray(indices) || !indices.length || new Set(indices).size !== indices.length) throw Error('请选择有效字幕');
      const cues = indices.map((index) => {const cue = source.visible.subtitles[index],startMs = Math.round(Number(cue?.start) * 1000),endMs = Math.round(Number(cue?.end) * 1000);
        if (!Number.isInteger(index) || !cue || typeof cue.text !== 'string' || !cue.text.trim() || !Number.isSafeInteger(startMs) || !Number.isSafeInteger(endMs) || startMs < 0 || endMs < startMs) throw Error('字幕内容或时间无效');
        return { id: String(index), text: cue.text, startMs, endMs };});
      progressRun.current.cueTotal = cues.length;
      run.snapshot = source;run.indices = indices;run.options = cloneSettings(plan.options);operation.current = newId();active.current = run.id;
      await invoke('start_text_translation', { requestId: run.id, options: run.options, cues });run.started = true;
      if (run.cancelled) {if (active.current === run.id) await invoke('cancel_generation', { requestId: run.id });return;}
      if (active.current === run.id) {setStarted(true);if (!progressRun.current?.hasFeedback) setStatus('正在准备翻译字幕…');}
    } catch (error) {active.current = null;runState.current = null;if (run.cancelled) await recordCancel(run, 'outcome');setBusy(false);setStatus(run.cancelled ? '已停止送回结果。' : `无法开始：${String(error)}`);}
  }
  async function retry() {
    if (!plan.selection?.translation) {setStatus('请检查翻译设置');return;}
    const selected = cloneSettings(plan.selection);
    try {selected.media = parseMediaSelection(track, clipStart, clipEnd);} catch (error) {setStatus(String(error.message ?? error));return;}
    submission.current = { utc: new Date().toISOString(), clock: performance.now() };
    const run = { cancelled: false, id: newId(), started: false, requestedUtc: null, ackReceived: false, cancelAccepted: null, translated: true, outputChoice: requestedOutput, autoApplyTarget: null };runState.current = run;beginProgress(run.id, 'translate');
    setBusy(true);setStatus('正在检查来源…');
    let retryDispatched = false;
    try {
      const response = await invoke('host_request', { action: 'snapshot', payload: {} });
      if (run.cancelled) {await recordCancel(run, 'outcome');runState.current = null;setBusy(false);setStatus('已停止送回结果。');return;}
      if (response.status !== 'ok' || response.payload.documentRevision !== snapshot.current?.documentRevision) throw Error('来源已变化');
      if (prepared.current) await invoke('verify_prepared', { prepared: prepared.current });else await invoke('verify_last_direct');
      if (run.cancelled) {await invoke('release_media');await recordCancel(run, 'outcome');runState.current = null;setBusy(false);setStatus('已停止送回结果。');return;}
      const id = run.id;active.current = id;setCanRetry(false);retryDispatched = true;await invoke('retry_generation', { requestId: id, selection: selected });run.started = true;if (run.cancelled) {if (active.current === id) await invoke('cancel_generation', { requestId: id });return;}if (active.current === id) {setStarted(true);if (!progressRun.current?.hasFeedback) setStatus('正在重试翻译…');}
    } catch (error) {if (!retryDispatched) {try {await invoke('release_media');} catch {}}active.current = null;runState.current = null;if (run.cancelled) await recordCancel(run, 'outcome');setBusy(false);setStatus(run.cancelled ? '已停止送回结果。' : `无法重试：${String(error)}`);}
  }
  async function cancel() {
    const run = runState.current;
    if (!run || run.cancelled) return;
    run.cancelled = true;
    if (progressRun.current) progressRun.current.cancelled = true;
    run.requestedUtc = new Date().toISOString();
    const downloading = activeUrl.current === run;
    setStatus(downloading ? '正在取消媒体准备…' : '正在取消，等待当前步骤安全结束…');
    void recordCancel(run, 'requested');
    try {
      if (downloading) {
        if (await invoke('cancel_url_media', { operationId: run.id })) run.cancelDispatched = true;
      } else if (run.started && active.current === run.id) {
        await invoke(run.kind === 'stems' ? 'cancel_stem_separation' : 'cancel_generation', { requestId: run.id });
      }
    } catch (error) {
      setStatus(`取消未确认：${String(error)}`);
    }
  }
  async function undo() {
    const offer = undoCandidate;if (!offer) return;setBusy(true);setUndoCandidate(null);setStatus('正在核对字幕并撤销…');
    try {
      const current = await invoke('host_request', { action: 'snapshot', payload: {} });
      if (!undoSnapshotMatches(offer, current)) throw Error('字幕已变化，无法安全撤销');
      const undoId = newId();const reply = await invoke('host_request', { action: 'undo', operationId: undoId, payload: { documentId: current.payload.documentId, documentRevision: current.payload.documentRevision, targetOperationId: offer.targetOperationId } });
      const confirmed = undoConfirmed(reply, undoId, offer.source);
      setStatus(confirmed ? offer.source === 'AutoSubs' ? '已恢复先前编辑状态，生成结果保留在历史。' : '已撤销回填，请在 Subtitle Edit 中保存。' : reply.status === 'conflict' ? '字幕已变化，无法安全撤销。' : '撤销状态需要核实。');
      if (confirmed && !(await refreshHostSnapshot())) setStatus((previous) => `${previous}（文档状态未刷新）`);
    } catch (error) {setStatus(`无法确认撤销：${String(error)}`);} finally {setBusy(false);}
  }
  const visible = hostSnapshot?.visible ?? context;
  let submittedUrl = null;
  const hasUrlInput = videoUrl.trim().length > 0;
  if (inputKind === 'url' && hasUrlInput) {
    try {
      const url = new URL(videoUrl.trim());
      if (['http:', 'https:'].includes(url.protocol) && !url.username && !url.password) submittedUrl = url;
    } catch {}
  }
  const urlNeedsDownload = submittedUrl !== null &&
    (readyUrl?.value !== submittedUrl.href || readyUrl?.path !== mediaInput.current.selectedPath);
  const showUrlGuidance = inputKind === 'url' && submittedUrl === null;
  const inputMediaPath=chosenMediaPath??(visible?.media?.mode==='file'?visible.media.filePath:null);
  const alternateReceiverSelected = deliverySelection?.id != null && deliverySelection.id !== ORIGINAL_RECEIVER && deliverySelection.path === inputMediaPath;
  const submittedAutoTarget = !busy && autoApply && !alternateReceiverSelected ? automaticTarget : null;
  const processingLocked = busy || choosingMedia || savingStems;
  const showUrlListenerGuidance = mode !== 'existing' && inputKind === 'url' && urlListener.status !== 'ready';
  const urlListenerMessage = urlListener.status === 'pending' ? '正在准备网址处理。' : '无法接收视频下载进度。可切换到本地文件，或重新打开插件。';
  const showSourceLanguageGuidance = mode === 'generate' && Boolean(plan.sourceLanguageReason);
  const selectedAvailability = selectedTranslationAvailability(hostSnapshot, context?.source);
  const selectedScopeBlocked = mode === 'existing' && scope === 'selected' && selectedAvailability !== 'available';
  const startGuidance = [selectedScopeBlocked && selectedAvailability === 'selection-required' && 'selected-translation-guidance', inputError && 'processing-input-error', showUrlListenerGuidance && 'url-listener-guidance',
    showSourceLanguageGuidance && 'source-language-guidance']
    .filter(Boolean).join(' ') || undefined;
  const existingTranslationLabel = context?.source === 'AutoSubs' && requestedOutput === 'output'
    ? t("翻译并打开新文档")
    : safeExistingAuto && autoApply
      ? t("翻译并送回")
      : t("翻译已有字幕");
  const sourceName = hostSnapshot?.visible?.hostState?.sourceName ?? (hostSnapshot ? null : context?.sourceName);
  const safeAuto = mode === 'existing' ? safeExistingAuto : automaticTarget !== null && !alternateReceiverSelected;
  const hasSubmittedGeneration = busy && runState.current !== null;
  const displayedAutoApply = hasSubmittedGeneration
    ? Boolean(mode === 'existing' ? runState.current.autoTranslationRequested : runState.current.autoApplyTarget)
    : safeAuto && autoApply;
  const needsManualPreview = hasSubmittedGeneration ? !displayedAutoApply : !safeAuto;
  const resultCaps = heldResult && hostSnapshot?.documentId === heldResult.source?.documentId && hostSnapshot?.documentRevision === heldResult.source?.documentRevision ? hostSnapshot.capabilities : null;
  const sourceChanged = ['Subtitle Edit', 'Buzz'].includes(context?.source) && resultSourceChanged(heldResult, hostSnapshot);
  const resultStatus = sourceChanged && status === '结果已生成，请预览并选择送回方式。'
    ? '来源已变化，结果未覆盖原文档。' : status;
  const previewRows = heldResult?.variants[heldResult.choice]?.segments;
  const resultTarget = !heldResult?.choice ? null : heldResult.kind === 'translate'
    ? (translationScopes(hostSnapshot).includes(heldResult.scope) ? 'translate' : null)
    : generationTarget(context?.source, resultCaps);
  const currentDocumentResult=context?.source==='Subtitle Edit'&&heldResult&&heldResult.kind!=='translate';
  const fileHostCanReceive = context?.fileHost &&
    (['Aegisub', 'IINA'].includes(context.source) || context.source === 'VLC' && context.directDelivery);
  const hasOriginalReceiver = context?.source !== 'Standalone' && (!context?.fileHost || fileHostCanReceive);
  const originalActionLabel = heldResult?.attempted ? t('核对并重试')
    : context?.fileHost ? t('发送到宿主')
    : isBuzz ? (localization.locale.toLowerCase().startsWith('zh') ? '保存到 Buzz 历史' : 'Save to Buzz History')
    : currentDocumentResult ? t('回填当前窗口（可撤销，需另存）') : t('送回字幕');
  const delivery = context && <DesktopDelivery
      t={t} invoke={invoke} result={heldResult} blocked={busy}
      mediaPath={inputMediaPath} selection={deliverySelection} onSelect={setDeliverySelection}
      allowOtherWindows={mode === 'generate'} showScan={context.source === 'Standalone'}
      originalHost={hasOriginalReceiver ? t(hostName(context.source)) : null}
      originalActionLabel={originalActionLabel}
      originalActionClassName={currentDocumentResult ? 'current-document-action' : undefined}
      canReturnOriginal={Boolean(resultTarget || fileHostCanReceive)}
      onReturnOriginal={() => context.fileHost
        ? returnToFileHost(heldResult)
        : sendHeld(heldResult, heldResult.attempted ? heldResult.target : resultTarget)}
      onDelivered={(requestId, targetId) => {
        setStatus(null);
        setHeldResult(item => item?.requestId === requestId
          ? { ...item, deliveredTargets: [...new Set([...(item.deliveredTargets ?? []), targetId])] } : item);
      }}
    />;
  return <main lang={localization.locale} dir={localization.dir} data-host-ui-locale={presentation?.uiLocale??'unresolved'}>
    <header>
      <div className="mark">O</div>
      <div><h1>OpenCC</h1>{context?.source && context.source !== 'Standalone' && <p>{t(hostName(context.source))}{' · '}{t("\u6765\u6E90\u4E0A\u4E0B\u6587")}</p>}</div>
      <WorkspaceHomeButton locale={localization.locale} disabled={processingLocked || preparingTool || Boolean(heldResult)} />
      <AppSettings t={t} busy={busy} uiLocale={uiLocale} onUiLocaleChange={updateUiLocale} />
    </header>
    <ProcessingPanel t={t} status={resultStatus} busy={busy} progress={progress} elapsedMs={elapsedMs} elapsedLabel={progressClock.current === null ? t("\u6700\u8FD1\u5904\u7406\u8017\u65F6") : t("\u672C\u6B21\u64CD\u4F5C\u8017\u65F6")} onCancel={busy && runState.current ? cancel : null} cancelling={!!runState.current?.cancelled} onCancelTool={preparingTool ? cancelToolPreparation : null} />
    {context && mode !== 'existing' && <section className="media-input"><h2><AppIcon icon={FileVideo} />{t('输入媒体')}</h2>
      {isBuzz && <div className="actions"><button className="secondary" disabled={busy || choosingMedia} onClick={chooseMediaInput}>{t('选择媒体文件…')}</button>{chosenMediaPath && <p><bdi dir="auto">{chosenMediaPath}</bdi></p>}</div>}
      {['Subtitle Edit','AutoSubs','Standalone'].includes(context.source)&&<>
        <MediaSourceChoice t={t} value={inputKind} disabled={busy || pendingMedia || choosingMedia}
          onSelect={kind => { setInputKind(kind); setInputError(''); }} />
        {inputKind === 'url' ? <div className="fields media-url-field"><div>
          <label>{t('视频 URL')}<input type="url" dir="ltr" value={videoUrl} disabled={busy || pendingMedia || choosingMedia}
            onChange={e => {setVideoUrl(e.target.value);setInputError('');}} placeholder="https://…"
            aria-describedby={showUrlGuidance ? 'video-url-guidance' : undefined}
            aria-invalid={showUrlGuidance && hasUrlInput} /></label>
          {showUrlGuidance && <p className="note" id="video-url-guidance" role="status">
            {t(hasUrlInput ? '请输入有效的 HTTP 或 HTTPS 视频 URL。' : '请输入 HTTP 或 HTTPS 视频链接。')}
          </p>}
        </div></div> : <div className="media-file-choice">
          <button type="button" className="secondary" disabled={busy || pendingMedia || choosingMedia}
            onClick={chooseMediaInput}><AppIcon icon={FolderOpen} />{t('选择媒体文件…')}</button>
        </div>}
        {pendingMedia && <div className="actions"><button className="secondary" disabled={busy} onClick={checkMediaInput}>{t('核对媒体准备状态')}</button></div>}
        {inputKind === 'file' && chosenMediaPath && <p><bdi dir="auto">{chosenMediaPath}</bdi></p>}
        {inputKind === 'url' && submittedUrl && !urlNeedsDownload && readyUrl?.path &&
          <>
            {readyUrl.title && readyUrl.title !== readyUrl.path && <p>{readyUrl.title}</p>}
            <p className="media-file-path"><bdi dir="auto">{readyUrl.path}</bdi></p>
          </>}
      </>}
      {inputKind === 'file' && !chosenMediaPath && (context.source !== 'Standalone' || visible?.media?.filePath) && <p>{visible?.media?.mode === 'file' ? visible.media.filePath || t("\u5C1A\u672A\u9009\u62E9\u5A92\u4F53\u6587\u4EF6") : visible?.media?.mode === 'timeline' ? visible.media.timelineName || t("\u5F53\u524D\u65F6\u95F4\u7EBF") : context.source === 'Standalone' || isBuzz
        ? t("\u5C1A\u672A\u9009\u62E9\u5A92\u4F53\u6587\u4EF6") : t("\u6682\u65F6\u65E0\u6CD5\u8BFB\u53D6\u5F53\u524D\u5A92\u4F53")}</p>}
    </section>}
    <SettingsPanel t={t} runtime={runtime} settings={settings} setSettings={setSettings} plan={plan} busy={busy} mode={mode} setMode={value => {setMode(value);setInputError('');}} hostSnapshot={hostSnapshot} scope={scope} setScope={setScope} source={context?.source}
      stemModeLabel={stemT('音轨分离')} stemSettings={<StemSettings t={stemT} models={stemModels} model={stemModel} setModel={setStemModel}
        selected={stemSelected} setSelected={setStemSelected} enhance={stemEnhance}
        setEnhance={setStemEnhance} canEnhance={canEnhanceStems} busy={busy} error={stemError} />} />
    {runtimeError && <p role="alert">{t("\u6A21\u578B\u76EE\u5F55\u8BFB\u53D6\u5931\u8D25\uFF1A")}{runtimeError}</p>}
    {context === undefined ? <p>{t("\u6B63\u5728\u8BFB\u53D6\u6765\u6E90\u2026")}</p> : context === null ? <p>{t("\u672A\u6536\u5230\u6765\u6E90\u4E0A\u4E0B\u6587\u3002")}</p> : <>
      <section className="output-options">
        {mode !== 'existing' && <details className="more-options clip-options">
          <summary><AppIcon icon={AudioWaveform} />{t('音轨与时间范围')}
            {(track !== '0' || clipStart !== '0' || clipEnd !== '') && <bdi>{track} · {clipStart}–{clipEnd} s</bdi>}
            <AppIcon icon={ChevronDown} />
          </summary>
          <div className="fields"><label>{stemMode ? stemT("输入音轨") : t("音轨（混合声道）")}<input type="number" min="0" max="256" step="1" title={stemMode ? stemT("0：第一条音轨，保留左右声道") : t("0：双声道混合（第一条音轨）")} value={track} disabled={busy} onChange={(e) => setTrack(e.target.value)} /></label><label>{t("\u5F00\u59CB\u65F6\u95F4\uFF08\u79D2\uFF09")}<input type="number" min="0" step="0.001" value={clipStart} disabled={busy} onChange={(e) => setClipStart(e.target.value)} /></label><label>{t("\u7ED3\u675F\u65F6\u95F4\uFF08\u79D2\uFF0C\u53EF\u7559\u7A7A\uFF09")}<input type="number" min="0" step="0.001" value={clipEnd} disabled={busy} onChange={(e) => setClipEnd(e.target.value)} /></label></div>
        </details>}
        {!stemMode && <>
        {(context.source !== 'Standalone' || visible?.filename || visible?.subtitles?.length > 0 || visible?.speakers?.length > 0) && <>
        <h2><AppIcon icon={Captions} />{t("\u5DF2\u5B58\u5B57\u5E55\u6587\u6863")}</h2><p>{visible?.filename || t("\u5C1A\u65E0\u5B57\u5E55\u6587\u6863")}{sourceName ? t(` · 来源 ${sourceName}`) : ''}</p>
        {(!heldResult || Boolean(visible?.filename || visible?.subtitles?.length || visible?.speakers?.length)) && <p>{t("\u5B57\u5E55")}{': '}{visible?.subtitles?.length ?? 0}{' · '}{t("说话人")}{': '}{visible?.speakers?.length ?? 0}</p>}
        </>}
        {canChooseOutput && <label>{t('结果内容')}
          <select value={outputChoice} disabled={busy} onChange={event => setOutputChoice(singleTrackChoice(event.target.value))}>
            <option value="output">{t('译文')}</option>
            <option value="source">{t('原文')}</option>
            <option value="bilingual">{t('双语字幕')}</option>
          </select>
        </label>}
        {!isBuzz && (context.source !== 'Standalone' || safeAuto) && (mode === 'generate' || context.source === 'Subtitle Edit' && mode === 'existing') && <><label><input type="checkbox" checked={displayedAutoApply} disabled={busy || !safeAuto} onChange={(e) => setAutoApply(e.target.checked)} />{t("\u5B89\u5168\u65F6\u81EA\u52A8\u9001\u56DE")}</label>{needsManualPreview && <p className="note">{t("\u5F53\u524D\u6765\u6E90\u9700\u5148\u9884\u89C8\u7ED3\u679C\uFF0C\u518D\u9009\u62E9\u5B89\u5168\u7684\u4FDD\u5B58\u6216\u9001\u56DE\u65B9\u5F0F\u3002")}</p>}</>}
        </>}
        {showUrlListenerGuidance && <div>
          <p className="note" id="url-listener-guidance" role="status">
            {t(urlListenerMessage)}
          </p>
          {urlListener.status==='failed' && urlListener.attempt===0 && <button className="secondary" onClick={()=>setUrlListener(state=>
            state.status === 'failed' && state.attempt === 0 ? { status: 'pending', attempt: 1 } : state)}>
            {t('重试网址处理')}
          </button>}
        </div>}
        {showSourceLanguageGuidance && <p className="note" id="source-language-guidance" role="status">
          {t(plan.sourceLanguageReason)} {t(plan.error)}
        </p>}
        <div className="actions run-actions"><button aria-describedby={startGuidance} disabled={busy} onClick={processInput}><AppIcon icon={stemMode ? AudioWaveform : Captions} />{mode === 'existing' ? existingTranslationLabel : stemMode ? stemT('开始分离') : settings.translate ? t("\u8BC6\u522B\u5E76\u7FFB\u8BD1") : t("\u751F\u6210\u5B57\u5E55")}</button>{canRetry && !busy && mode === 'generate' && <button className="secondary" onClick={retry}>{t("\u4EC5\u91CD\u8BD5\u7FFB\u8BD1")}</button>}{undoCandidate && !busy && <button className="secondary" onClick={undo}>{t("\u64A4\u9500\u56DE\u586B")}</button>}</div>
        {inputError && <p id="processing-input-error" role="alert">{t(inputError)}</p>}
        {!stemMode && !heldResult && (context.source === 'Standalone' && delivery
          ? <details className="more-options send-options">
              <summary><AppIcon icon={Send} />{t('发送到宿主')}<AppIcon icon={ChevronDown} /></summary>
              {delivery}
            </details> : delivery)}
        {saveFormatWarning.length > 0 && <p role="alert">{localizeFormatWarnings(saveFormatWarning, localization).join(" ")}</p>}{observationWarning && <p>{t("\u9636\u6BB5\u89C2\u6D4B\u8BB0\u5F55\u672A\u4FDD\u5B58\uFF0C\u65E0\u6CD5\u7528\u672C\u6B21\u7ED3\u679C\u6838\u9A8C\u6027\u80FD\u3002")}</p>}</section>
      {stemMode && stemResult && <StemPreview key={stemResult.id} t={stemT} result={stemResult} saving={savingStems} blocked={busy}
        savedPath={savedStems} onSave={saveStems} onClose={closeStems} onKeepOriginal={keepOriginalStems} />}
      {!stemMode && visible?.subtitles?.length > 0 && <section><h2>{t("\u5B57\u5E55\u9884\u89C8")}</h2><ol>{visible.subtitles.slice(0, 12).map((cue, i) => <li key={i}><span className="preview-time" dir="ltr">{previewTime(cue.start)}–{previewTime(cue.end)}</span><div className="preview-text" dir="auto">{cue.text}</div></li>)}</ol></section>}
      {!stemMode && heldResult && <section id="held-result-preview" tabIndex={-1} aria-labelledby="held-result-title"><h2 id="held-result-title">{t("\u751F\u6210\u7ED3\u679C\u9884\u89C8")}</h2>{previewRows && <p>{t("\u5B57\u5E55")}{': '}{previewRows.length}</p>}<label>{t("\u7ED3\u679C\u5185\u5BB9")}<select value={heldResult.choice} disabled={busy || heldResult.attempted && !heldResult.applied} onChange={(e) => setHeldResult({ ...heldResult, choice: generatedResultChoice(heldResult.variants, e.target.value) })}>{heldResult.variants.output && <option value="output">{heldResult.translated ? t("\u8BD1\u6587") : t("\u8BC6\u522B\u7ED3\u679C")}</option>}{heldResult.variants.source && <option value="source">{t("\u539F\u6587")}</option>}{heldResult.variants.bilingual && <option value="bilingual">{t('双语字幕')}</option>}</select></label>{sourceChanged && <p className="note" role="status">{t('来源已变化，结果未覆盖原文档。')}</p>}{currentDocumentResult && <>{!heldResult.applied && resultCaps && !resultCaps.currentNewDocument && <p className="note current-document-note">{t("回填当前窗口（可撤销，需另存）")}{" "}{t("（当前宿主不支持）")}</p>}{heldResult.applied && heldResult.saveAsRequired && heldResult.suggestedFileName && <p className="note current-document-note">{t("建议文件名：")}{" "}<bdi dir="auto">{heldResult.suggestedFileName}</bdi></p>}</>}<p className="note">{t("SRT \u6587\u4EF6\u4FDD\u7559\u6587\u5B57\u548C\u65F6\u95F4\uFF0C\u4E0D\u80FD\u4FDD\u5B58\u8BF4\u8BDD\u4EBA\u6807\u7B7E\u53CA\u6837\u5F0F\u3002")}</p>{delivery}<div className={currentDocumentResult?"actions result-preview-actions current-document-actions":"actions result-preview-actions"}>{context?.fileHost && !fileHostCanReceive && !heldResult.applied && <button disabled={busy || !!heldResult.alignmentError || !heldResult.choice} onClick={() => returnToFileHost(heldResult)}>{context.source === 'Aegisub' ? t('送回 Aegisub') : ['VLC'].includes(context.source) ? t('保存字幕') : t('保存并载入字幕')}</button>}<button className="secondary" disabled={busy || !!heldResult.alignmentError || !heldResult.choice} onClick={() => saveResult(heldResult)}><AppIcon icon={Save} />{t("\u4FDD\u5B58\u4E3A\u65B0\u5B57\u5E55\u6587\u4EF6")}</button>{heldResult.attempted && !heldResult.applied && <button className="secondary" disabled={busy} onClick={() => checkPrevious(heldResult)}>{t("\u6838\u5BF9\u4E0A\u6B21\u9001\u56DE")}</button>}<button className="secondary" disabled={busy} onClick={async () => {const fresh = await refreshHostSnapshot();setStatus(fresh ? context?.source === 'Subtitle Edit' && resultSourceChanged(heldResult, fresh)
      ? '来源已变化，结果未覆盖原文档。' : '来源状态已刷新。' : '无法刷新来源，结果仍保留。');}}>{t("\u5237\u65B0\u6765\u6E90\u72B6\u6001")}</button><button className="secondary" disabled={busy} onClick={() => {void invoke('release_media').catch(() => setObservationWarning(true));setHeldResult(null);setStatus('已关闭结果预览。');}}>{t("\u5173\u95ED\u7ED3\u679C\u9884\u89C8")}</button></div><ResultPreview key={heldResult.requestId + ":" + heldResult.choice} rows={previewRows} t={t} /></section>}
    </>}
  </main>;
}
export function DesktopEntry() {
  return <WorkspaceEntry menu offline={<App />} live={<StreamingSettings Settings={AppSettings} sourcesEnabled={false} accelerator="metal" />} />;
}

if (typeof document !== 'undefined' && document.getElementById('root')) createRoot(document.getElementById('root')).render(<DesktopEntry />);
