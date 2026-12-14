import { ProcessingMeter } from './processing-panel.jsx';
import { elapsedText, preparationProgress } from './processing-progress.mjs';
import { SceneCards, scenes, acceptsSource, readScenes, saveScenes } from './live-scenes.jsx';
import { useDictation, useDictationPreference, DictationShortcut } from './live-dictation.jsx';
import React, { useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react';
import { AppIcon, AudioLines, Settings2, Save, Captions, RotateCcw, ArrowUpDown, Lock, LockOpen, Contrast, Expand, ZoomIn, ZoomOut } from './app-icons.jsx';
import { RecordingLocation, useFolderPreferences } from './app-settings.jsx';
import { useWorkspaceLanguage } from './workspace-entry.jsx';
import { listen } from '@tauri-apps/api/event';
import { OpenCCPage, ProcessingFields, SelectField, useInterfaceLanguage } from './app-page.jsx';
import { createUiTranslator } from './ui-locale.mjs';
import { languages } from './settings-selection.mjs';
import { preferredBackend } from '../../../../integrations/processing-device.mjs';
import { streamingBackends, StreamingModelRows, recommendLiveModel, groupModelChoices, publisherListsLanguage } from './streaming-model-comparison.jsx';
import { appliedModelProfile, resolveModelLanguage, restoreLiveSelection, speechLanguage } from './streaming-language.mjs';

// Keep the user's pending form values separate from OpenCC's offline
// processing preferences and the native, validated running profile.
const liveFormKey = 'opencc.live.processing.v1';
// The warning and the first-packet callback must agree. A save in flight,
// interrupted take or recoverable failure still belongs to its original scene.
function retainedOnNewRecording(take, writing) {
  return take.draft && (take.session === writing || take.subtitlePending || take.retry ||
    (!take.saved && (take.issue || take.deliveryError || take.recovered)));
}

function readLiveForm() {
  try {
    const form = JSON.parse(localStorage.getItem(liveFormKey));
    if (form && ['device', 'language', 'modelId'].every(key => typeof form[key] === 'string')) return form;
  } catch { /* Restore the native profile when local preferences are unavailable. */ }
  return null;
}

function CaptionTools({ t, locked, send, compact = false }) {
  return <div className="live-result-actions live-caption-controls" role="group" aria-label={t('实时字幕')}>
    {[
      ['restore', RotateCcw, '找回字幕窗'], ['lock', locked ? LockOpen : Lock, locked ? '解锁字幕窗' : '锁定字幕窗'],
      ['flip', ArrowUpDown, '字幕窗上下换边'], ['smaller', ZoomOut, '缩小字号'], ['larger', ZoomIn, '放大字号'],
      ['contrast', Contrast, '背景对比度'], ...(!compact ? [['expand', Expand, '切换行数']] : []),
    ].map(([action, icon, label]) => <button key={action} type="button" className="secondary"
      aria-label={t(label)} title={t(label)} aria-pressed={action === 'lock' ? locked : undefined}
      disabled={locked && !['lock', 'restore'].includes(action)}
      onClick={() => void send(action)}>
      <AppIcon icon={icon} />{action === 'restore' && t(label)}
    </button>)}
  </div>;
}

function panelLabels(t, close) {
  return { stopping: t('正在停止…'), close, lock: t('锁定字幕窗'), unlock: t('解锁字幕窗'), smaller: t('缩小字号'), larger: t('放大字号'),
    contrast: t('背景对比度'), flip: t('字幕窗上下换边'), expand: t('切换行数'), idle: t('等待声音') };
}

// A preview owns only its panel. Never invoke recording, model setup or a
// shortcut. Closing the settings dialog also retires a slow pending open.
function CaptionPreview({ t, scene }) {
  const [id, setId] = useState(null);
  const [locked, lock] = useState(false);
  const [failed, fail] = useState(false);
  const [ready, setReady] = useState(null);
  const send = (action, preview) => window.__TAURI_INTERNALS__.invoke('live_caption_action',
    { session: id, action, ...(preview && { preview }) });
  const sample = t('字幕预览') + ' · ' + t(scenes[scene][0]);
  useEffect(() => {
    if (!id) return;
    let closed = false, remove, requested = false;
    const close = () => send('close').catch(() => {});
    listen('opencc-live-caption-preview', ({ payload }) => {
      if (closed || payload.session !== id) return;
      if (payload.closed) setId(null);
      else lock(Boolean(payload.locked));
    }).then(async unsubscribe => {
      if (closed) return unsubscribe();
      remove = unsubscribe;
      requested = true;
      await send('preview', { source: 'OpenCC Live', preparing: sample, waiting: sample,
        stop: t('关闭'), layout: scene, controls: panelLabels(t, t('关闭')) });
      if (closed) return close();
      setReady(id);
    }).catch(() => { if (!closed) { setId(null); fail(true); } });
    return () => { closed = true; remove?.(); if (requested) void close(); };
  }, [id]);
  return <section className="live-caption-preview" aria-label={sample}>
    <label className="live-playback-record">
      <AppIcon icon={Captions} /><span>{sample}</span>
      <input type="checkbox" checked={Boolean(id)} onChange={event => {
        fail(false); lock(false); setId(event.target.checked ? 'preview-' + crypto.randomUUID() : null);
      }} />
    </label>
    {id && ready === id && <CaptionTools t={t} locked={locked} compact={scene === 'dictation'}
      send={action => send(action).catch(() => { setId(current => current === id ? null : current); fail(true); })} />}
    {failed && <p role="alert">{t('字幕窗不可用。')}</p>}
  </section>;
}

// Duplicate application names belong to separate launches. Show the local
// launch time without reading window titles, tab names or profile paths.
// The option value remains the full native process identity.
function launchTime(id, mac, locale) {
  const stamp = /^app:[0-9]+:([0-9]{15,18})$/.exec(id)?.[1];
  if (!stamp) return null;
  const ticks = BigInt(stamp);
  const ms = mac ? ticks / 1000n : ticks / 10000n - 11644473600000n;
  const at = new Date(Number(ms));
  if (!Number.isFinite(at.getTime()) || ms <= 0n) return null;
  const today = at.toDateString() === new Date().toDateString();
  return at.toLocaleString(locale, {
    ...(!today && { year: 'numeric', month: 'numeric', day: 'numeric' }),
    hour: '2-digit', minute: '2-digit', second: '2-digit',
  });
}

// Recording length stays frozen. The elapsed clock is separate from
// the live region so screen readers do not announce every second.
function SaveElapsed({ t, since: start }) {
  const [now, tick] = useState(() => performance.now());
  useEffect(() => {
    if (!Number.isFinite(start)) return;
    const timer = setInterval(() => tick(performance.now()), 1000);
    return () => clearInterval(timer);
  }, [start]);
  if (!Number.isFinite(start) || now - start < 1000) return null;
  return <div className="live-metric-note" role="timer" aria-live="off">
    {t('本次操作耗时')} <bdi dir="ltr">{elapsedText(now - start)}</bdi>
  </div>;
}

// One phase and one clock for the source card and the caption surface.
// Repaint progress at a bounded rate, never on every audio packet.
function PreparationStatus({ t, operation, phase, title, subject, feedback }) {
  const [start] = useState(() => performance.now());
  const [tick, setTick] = useState(start);
  useEffect(() => {
    const timer = setInterval(() => setTick(performance.now()), 400);
    return () => clearInterval(timer);
  }, []);
  const elapsed = elapsedText(tick - start);
  const { metric, detail, percent, part, size } = feedback;
  // Preserve the action and the measured fraction in a two-line overlay.
  // The full transfer details stay in the main window.
  const line = [title, part, percent, size, subject, elapsed].filter(Boolean).join(' · ');
  const latest = useRef(line);
  latest.current = line;
  useEffect(() => {
    if (!operation) return;
    let previous = '', sending = false;
    const publish = () => {
      if (sending || previous === latest.current) return;
      const value = latest.current;
      sending = true;
      window.__TAURI_INTERNALS__.invoke('live_caption_action', {
        session: operation, action: 'preparing', progressText: value,
      }).then(() => { previous = value; }, () => {
        // The panel may not exist yet. Never transfer feedback to another session.
      }).finally(() => { sending = false; });
    };
    publish();
    const timer = setInterval(publish, 400);
    return () => clearInterval(timer);
  }, [operation, phase, title]);
  return <div className="live-preparation" aria-label={t('处理进度')} role="group">
    <div className="live-preparation-detail" aria-live="off">
      <strong><bdi>{title}</bdi> · <bdi>{subject}</bdi></strong>
      {detail && <bdi>{detail}</bdi>}
      <span>{t('本次操作耗时')} <bdi dir="ltr">{elapsed}</bdi></span>
    </div>
    <ProcessingMeter t={t} metric={metric} />
  </div>;
}

function closeDisclosure(event) {
  if (event.key !== 'Escape' || event.defaultPrevented || event.isComposing || event.repeat) return;
  const panel = event.target.closest('details[open]');
  if (!panel || !event.currentTarget.contains(panel)) return;
  event.preventDefault();
  panel.open = false;
  panel.querySelector(':scope > summary')?.focus();
}

export function StreamingSettings({ sourcesEnabled = true, Settings, accelerator = 'cuda' } = {}) {
  const [uiLocale, updateUiLocale] = useInterfaceLanguage('live');
  const { t, locale, dir } = createUiTranslator(null, uiLocale, globalThis.navigator?.languages);
  useWorkspaceLanguage(locale, dir);
  const liveFolders = useFolderPreferences();
  const openDictation = useRef(null);
  const openSourceSettings = useRef(null);
  const recording = liveFolders.folders?.recording;
  const [profile, setProfile] = useState(null);
  const [modelReadFailed, setModelReadFailed] = useState(false);
  const [modelReadAttempt, setModelReadAttempt] = useState(0);
  const [models, setModels] = useState([]);
  const [setupAvailable, setSetupAvailable] = useState(false);
  const [recoveryFailed, setRecoveryFailed] = useState(false);
  const [download, setDownload] = useState(null);
  const [sourcePending, setSourcePending] = useState(null);
  const refreshResources = useCallback(() => {
    setDownload(old => old?.phase === 'failed' ? null : old);
  }, []);
  const downloadOperation = useRef(null);
  const [modelsByLanguage, setModelsByLanguage] = useState({});
  const [device, setDevice] = useState('');
  const [language, setLanguage] = useState('en');
  const [error, setError] = useState('');
  const [emptyRecording, setEmptyRecording] = useState(null);
  const [toggling, setToggling] = useState(false);
  const [pendingChange, setPendingChange] = useState(null);
  const [recordPlayback, setRecordPlayback] = useState(false);
  const [inputList, setInputs] = useState(null);
  const inputs = inputList ?? [];
  const playbackSession = useRef(false);
  const cacheFailure = useRef(null);
  const defaultSession = useRef(null);
  const refreshInputs = useRef(null);
  const selectedInputs = useRef(new Map());
  const [inputError, setInputError] = useState(null);
  // macOS can enumerate playback clients without a host, a tap or a
  // microphone session. Listing clients does not authorize starting them.
  const macPlayback = accelerator === 'metal';
  const hasSourceList = sourcesEnabled || macPlayback;
  const [sceneState, setSceneState] = useState(() => readScenes(macPlayback));
  const scene = hasSourceList ? sceneState.selected : 'video';
  const video = scene === 'video';
  const meeting = scene === 'meeting';
  const atCursor = scene === 'dictation';
  // The main action, caption surface and exit confirmation must agree.
  const startLabel = t('开始');
  const stopLabel = t('停止');
  const [sourcesLoaded, setSourcesLoaded] = useState(!hasSourceList);
  const source = sceneState.sources[scene] || 'auto';
  // Extra inputs belong to this window only. Never restore partial consent
  // (e.g. just the microphone) from a previous meeting.
  const extras = meeting ? (sceneState.meetingExtras || []) : [];
  const mixing = extras.length > 0;
  const multiPicker = meeting && (mixing || inputs.some(row => row.meetingMix));
  const meetingIds = source === 'auto' ? [] : [source, ...extras];
  const scenario = video ? 'playback' : scene;
  const recommendedModel = React.useMemo(() => recommendLiveModel(models, language, device, scenario),
    [models, language, device, scenario]);
  const modelId = modelsByLanguage[language] || recommendedModel;
  const takeScene = useRef(null);
  useEffect(() => {
    if (sceneState.selected) saveScenes(sceneState.selected, sceneState.meetingExtras?.length
      ? { ...sceneState.sources, meeting: 'auto' } : sceneState.sources);
  }, [sceneState]);
  const [microphone, setMicrophone] = useState(null);
  const stopFailed = microphone?.status === 'stop-failed';
  const [speechEvent, setSpeechEvent] = useState(null);
  const [captionActivity, setCaptionActivity] = useState(false);
  // The native store owns the audio. Keep only the current take and any
  // interrupted or failed saves in this window, keyed by their exact session.
  const [takes, setTakes] = useState([]);
  const [savingTake, setSavingTake] = useState(null);
  const saveInFlight = useRef(null);
  const [destinationConfirmed, setDestinationConfirmed] = useState(false);
  const [saveStarted, setSaveStarted] = useState(null);
  const [closeRequested, setCloseRequested] = useState(false);
  const returnHome = useRef(null);
  const [reviewRecovered, setReviewRecovered] = useState(false);
  const recoveryRead = useRef(null);
  const [closeError, setCloseError] = useState('');
  const [closeBusy, setCloseBusy] = useState(false);
  const closeDialog = useRef(null);
  const closeBack = useRef(null);
  const session = useRef(null);
  const [lockedCaptionId, setLockedCaptionId] = useState(null);
  // A shortcut or floating-window stop does not create the main button's
  // promise. A missing acknowledgement must not leave its controls disabled.
  useEffect(() => {
    const id = session.current;
    if (!id || microphone?.status !== 'stopping' || stopWaiter.current) return;
    const timer = setTimeout(() => {
      if (session.current !== id || savingSession.current === id) return;
      setMicrophone(old => old?.status === 'stopping' ? { ...old, status: 'stop-failed' } : old);
    }, 10000);
    return () => clearTimeout(timer);
  }, [microphone?.status]);
  const captionOwner = session.current || downloadOperation.current?.operation;
  const captionLocked = Boolean(captionOwner && captionOwner === lockedCaptionId);
  useEffect(() => {
    let alive = true, remove;
    listen('opencc-live-caption-lock', ({ payload }) => {
      const owner = session.current || downloadOperation.current?.operation;
      if (alive && owner && payload.session === owner) setLockedCaptionId(payload.locked ? owner : null);
    }).then(fn => { if (alive) remove = fn; else fn(); });
    return () => { alive = false; remove?.(); };
  }, []);
  const stopWaiter = useRef(null);
  const savingSession = useRef(null);
  const cancelChange = useRef(null);
  const changeDialog = useRef(null);
  const changeOrigin = useRef(null);
  const sourceControl = useRef(null);
  // WebKit returns a native popup selection by row. A newly discovered
  // player must not shift the row while that menu is in use. Only freeze
  // the displayed choices. Validate capture against the live list below.
  const [openSourceMenu, setOpenSourceMenu] = useState(null);
  const displayedInputs = useRef([]);
  const keepSourceMenu = () => {
    if (!macPlayback) return;
    const visible = displayedInputs.current;
    if (visible.length)
      setOpenSourceMenu(current => current?.scene === scene ? current : { scene, inputs: visible });
  };
  const menuInputs = openSourceMenu?.scene === scene ? openSourceMenu.inputs : inputs;
  useLayoutEffect(() => { displayedInputs.current = menuInputs; }, [menuInputs]);
  const menuApps = menuInputs.filter(item => item.kind === 'application');
  const menuOutputs = menuInputs.filter(item => item.kind === 'output');
  const menuMics = menuInputs.filter(item => !item.kind || item.kind === 'microphone');
  const menuDefault = menuMics.find(item => item.default);
  useEffect(() => { setOpenSourceMenu(null); }, [scene]);

  // Automatic playback discovery never grants access to a microphone.
  const application = source.startsWith('app:');
  const outputDevice = source.startsWith('render:');
  const playbackInput = application || outputDevice;
  const applications = inputs.filter(item => item.kind === 'application');
  const outputs = inputs.filter(item => item.kind === 'output');
  const microphones = inputs.filter(item => !item.kind || item.kind === 'microphone');
  // A persisted default without an endpoint is a prompt, not permission
  // to bind the next device the system happens to designate.
  const usingDefault = source === 'default' || source.startsWith('default:');
  const micId = usingDefault ? 'default' : source.startsWith('mic:') ? source.slice(4) : null;
  const defaultInput = microphones.find(item => item.default);
  const defaultChoice = defaultInput ? 'default:' + defaultInput.id : 'default';
  const target = (application ? applications : outputs).find(item => item.id === source);
  const micEntry = playbackInput ? target : usingDefault
    ? (source === defaultChoice ? defaultInput : null) : microphones.find(item => item.id === micId);
  const captureAvailable = sourcesEnabled || (macPlayback && (application ||
    ((micId || outputDevice) && micEntry && !micEntry.unsupported)));
  const captureInput = usingDefault ? source : micEntry?.id;
  const inputFor = value => value.startsWith('mic:') ? value.slice(4) : value;
  const extraInputs = extras.map(inputFor);
  const missingMeetingIds = multiPicker && sourcesLoaded && !inputError
    ? meetingIds.filter(id => id.startsWith('default') ? id !== defaultChoice || !defaultInput
      : !inputs.some(row => row.id === inputFor(id)))
    : [];
  const hasOutput = meetingIds.some(id => /^(app|render):/.test(id));
  const hasMic = meetingIds.some(id => /^(mic|default):/.test(id));
  const hasSystem = meetingIds.some(id => id.startsWith('render:'));
  const hasApp = meetingIds.some(id => id.startsWith('app:'));
  const extrasReady = extraInputs.every(id => inputs.some(row => row.id === id && row.meetingMix && !row.unsupported));
  const audioLabel = (items, item) => {
    const same = items.filter(row => row.label === item.label).sort((a, b) => a.id.localeCompare(b.id));
    if (same.length < 2) return item.label;
    if (item.kind === 'application') {
      const time = launchTime(item.id, macPlayback, locale);
      if (time && !same.some(row => row.id !== item.id && launchTime(row.id, macPlayback, locale) === time)) {
        return item.label + ' · ' + t('{0} 启动').replace('{0}', time);
      }
    }
    return item.label + ' (' + (same.indexOf(item) + 1) + ')';
  };
  const selectedLabel = application && target ? audioLabel(applications, target) : micEntry?.label;
  // Preserve the last displayed name for each explicit selection, including
  // secondary apps and devices. Neither a label nor a list index grants capture.
  const selectionKey = JSON.stringify(meetingIds);
  const watchedApps = JSON.stringify(meetingIds.filter(id =>
    id.startsWith('app:') && applications.some(row => row.id === id)));
  useLayoutEffect(() => {
    const previous = selectedInputs.current;
    const selected = new Map();
    for (const id of meetingIds) {
      const list = id.startsWith('app:') ? applications : id.startsWith('render:') ? outputs : microphones;
      const row = id === defaultChoice ? defaultInput : list.find(item => item.id === inputFor(id));
      if (row) selected.set(id, { item: row, label: audioLabel(list, row) });
      else if (previous.has(id)) selected.set(id, previous.get(id));
    }
    selectedInputs.current = selected;
  }, [selectionKey, inputList, locale]);
  // The native first-signal gate can precede the first caption. Later clock
  // ticks and silent packets must not keep the activity light on.
  useEffect(() => {
    if (microphone?.status !== 'active' || !speechEvent) {
      setCaptionActivity(false);
      return;
    }
    setCaptionActivity(true);
    const timeout = setTimeout(() => setCaptionActivity(false), speechEvent.onset ? 3000 : 1600);
    return () => clearTimeout(timeout);
  }, [microphone?.status, speechEvent]);
  // Recording consent belongs to one playback choice and one take. A
  // newly selected app or output never inherits permission to record.
  useLayoutEffect(() => {
    setRecordPlayback(false);
    setEmptyRecording(null);
  }, [scene, selectionKey, target?.id]);
  const shortcutSupported = sourcesEnabled || macPlayback;
  const [shortcut, setShortcut] = useDictationPreference(shortcutSupported, macPlayback);
  // The shortcut and the recording preflight must use the same committed
  // preference. Plain dictation never depends on a folder or an aligner.
  const needsRecording = meeting || (video && playbackInput && recordPlayback) ||
    (atCursor && shortcut?.record === true);
  const showRecording = microphone ? !microphone.textOnly : needsRecording;
  const scope = meeting ? [
    hasApp && t('包含所选应用所有窗口和标签页的声音。'),
    hasSystem && t('系统声音包含通知音。'),
  ].filter(Boolean).join(' ') : target && (application
    ? t('「{0}」的所有窗口和标签页')
    : t('「{0}」播放的所有声音，包括通知'))
    .replace('{0}', () => audioLabel(application ? applications : outputs, target));
  const defaultInputLabel = defaultInput && audioLabel(microphones, defaultInput);
  function releaseDefaultInput() {
    // Do not re-arm either shortcut or meeting when an old endpoint returns.
    setSceneState(old => {
      const sources = { ...old.sources };
      for (const key of ['meeting', 'dictation']) {
        if (sources[key].startsWith('default:')) sources[key] = 'default';
      }
      return { ...old, sources };
    });
  }
  // Once a different endpoint is observed, even a subsequent change back
  // must not silently re-arm a shortcut. A running take keeps its own handle.
  useLayoutEffect(() => {
    if (inputList !== null && !microphone && usingDefault && source !== 'default' && !micEntry) {
      releaseDefaultInput();
    }
  }, [inputList, microphone, usingDefault, source, micEntry]);
  // Once the original launch has really ended, leave the user with the
  // list of running applications. Do not display a stale, disabled duplicate.
  const chooseAgain = application && sourcesLoaded && !target && !microphone && !inputError;
  const effectiveLabel = microphone?.sourceLabel ?? selectedLabel;
  const available = sourcesLoaded && Boolean(micEntry) && extrasReady && (!mixing || Boolean(micEntry?.meetingMix));

  // Preparation may outlive the selected audio session or device.
  const activeTarget = useRef(null);
  const targetKey = !available ? null
    : JSON.stringify([scene, source, micEntry?.id, extraInputs,
      needsRecording, needsRecording && recording?.directory, language, device, modelId]);
  useLayoutEffect(() => {
    activeTarget.current = targetKey;
    setDownload(previous => previous?.target && previous.target !== targetKey ? null : previous);
    const operation = downloadOperation.current;
    if (operation && operation.target !== targetKey) {
      operation.invalidated = true;
      if (operation.setup) void cancelPreparation();
    }
  }, [targetKey]);

  useEffect(() => {
    const launches = JSON.parse(watchedApps);
    if (!sourcesEnabled || launches.length === 0) return;
    let alive = true;
    let timer;
    async function checkApplications() {
      try {
        const checks = await Promise.all(launches.map(async selectedApp => {
          const state = await window.__TAURI_INTERNALS__.invoke('list_live_hosts', { selectedApp });
          return state.disconnectedApp === selectedApp ? selectedApp : null;
        }));
        if (!alive) return;
        const gone = new Set(checks.filter(id => id && selectedInputs.current.has(id)));
        if (gone.size) {
          setInputs(items => items?.filter(item => !gone.has(item.id)) ?? null);
          void refreshInputs.current?.();
        }
      } catch {
        if (alive) void refreshInputs.current?.();
      } finally {
        if (alive) timer = setTimeout(checkApplications, 900);
      }
    }
    void checkApplications();
    return () => {
      alive = false;
      clearTimeout(timer);
    };
  }, [sourcesEnabled, watchedApps]);

  useEffect(() => {
    if (!hasSourceList || !scene) return;
    let alive = true;
    let reading = false;
    let refreshPending = false;
    // An accessibility action can open AppKit's native menu without a
    // pointer event. Pin the last rendered rows before applying discovery.
    const preservePopup = () => {
      if (!macPlayback || !globalThis.CSS?.supports?.('selector(:open)')) return;
      // Cancelling AppKit's menu by clicking outside need not fire change
      // or blur. Focus alone must not hold the previous process list.
      if (sourceControl.current?.matches?.('select:open')) keepSourceMenu();
      else setOpenSourceMenu(null);
    };
    async function checkInputs() {
      // A device may disappear during an in-flight discovery. Don't let its
      // pre-disconnect list replace the refresh requested by the final event.
      if (reading) { refreshPending = true; return; }
      reading = true;
      try {
        const observed = await window.__TAURI_INTERNALS__.invoke('list_live_inputs', {});
        const next = observed.filter(item => !item.kind || ['microphone', 'application', 'output'].includes(item.kind));
        // An output session can disappear while the same launch stays open.
        // Keep only its verified process identity, never a same-name substitute.
        if (sourcesEnabled) {
          const absent = [...selectedInputs.current].filter(([id, entry]) =>
            entry.item.kind === 'application' && !next.some(item => item.id === id));
          const retained = await Promise.all(absent.map(async ([selectedApp, entry]) => {
            try {
              const state = await window.__TAURI_INTERNALS__.invoke('list_live_hosts', { selectedApp });
              if (state.disconnectedApp === null) return [selectedApp, entry];
            } catch { /* Failure to verify this launch cannot authorize a replacement. */ }
            return null;
          }));
          for (const pair of retained) {
            if (pair && selectedInputs.current.has(pair[0])) next.push({ ...pair[1].item, active: false });
          }
        }
        if (alive && !refreshPending) {
          preservePopup();
          setInputs(old => macPlayback && old?.length === next.length &&
            old.every((item, i) => item.id === next[i].id && item.label === next[i].label &&
              item.kind === next[i].kind && item.default === next[i].default && item.preferred === next[i].preferred &&
              item.route === next[i].route && item.busy === next[i].busy && item.meetingMix === next[i].meetingMix &&
              item.active === next[i].active && item.unsupported === next[i].unsupported) ? old : next);
          setInputError(null);
        }
      } catch (cause) {
        if (alive && !refreshPending) {
          preservePopup();
          setInputs([]);
          setInputError(String(cause) === 'live_input_runtime_missing' ? 'installation' : 'scan');
        }
      } finally {
        reading = false;
        if (alive && !refreshPending) setSourcesLoaded(true);
        if (alive && refreshPending) {
          refreshPending = false;
          void checkInputs();
        }
      }
    }
    refreshInputs.current = checkInputs;
    // A cable can be unplugged while the window already has focus.
    // Use the same serialized discovery as manually opening the picker.
    let stopListening;
    if (sourcesEnabled && !macPlayback) {
      listen('opencc-live-endpoints', () => {
        if (alive) void checkInputs();
      }).then(release => {
        if (alive) stopListening = release;
        else release();
      }).catch(() => { /* Focus and the picker can still refresh the list. */ });
    }
    void checkInputs();
    // Refresh while the list is visible, and invalidate a vanished selection
    // even when a different process immediately takes the same display name.
    const refresh = macPlayback && setInterval(() => {
      if (!reading && !globalThis.document?.hidden) void checkInputs();
    }, 1500);
    const resume = () => {
      if (globalThis.document?.hidden) return;
      if (macPlayback) setOpenSourceMenu(null);
      void checkInputs();
    };
    window.addEventListener?.('focus', resume);
    if (macPlayback) globalThis.document?.addEventListener?.('visibilitychange', resume);
    return () => {
      alive = false;
      if (refresh) clearInterval(refresh);
      stopListening?.();
      refreshInputs.current = null;
      window.removeEventListener?.('focus', resume);
      if (macPlayback) globalThis.document?.removeEventListener?.('visibilitychange', resume);
    };
  }, [hasSourceList, Boolean(scene), macPlayback, sourcesEnabled]);

  useEffect(() => {
    let alive = true;
    let unlisten;
    listen('opencc-live-microphone', ({ payload }) => {
      if (!alive) return;
      // Only the native picker can confirm that the take is pinned and
      // the user has chosen a destination. A retry has a new request ID.
      if (payload.event === 'save-confirmed') {
        const pending = saveInFlight.current;
        if (pending && pending.session === payload.session && pending.request === payload.request) {
          if (!pending.confirmed) {
            pending.confirmed = true;
            setSaveStarted(performance.now());
            setDestinationConfirmed(true);
          }
        }
        return;
      }
      // Timing belongs to the sealed take. A background result may arrive
      // during a different session, after Save or after the take was retired.
      if (payload.event === 'timing-complete') {
        const timed = payload.hasTimedText === true;
        setTakes(rows => rows.map(row => row.session === payload.session && row.timingPending && !row.saved
          ? { ...row, timingPending: false, timed, retryTiming: !timed,
              issue: row.issue || (timed ? '' : 'recognition') }
          : row));
        return;
      }
      const pending = downloadOperation.current;
      if (payload.event === 'stopping' && pending && pending.operation === payload.session) {
        pending.cancelled = true;
        setDownload(current => current && { ...current, phase: 'cancelling' });
        return;
      }
      if (session.current !== payload.session) return;
      if (payload.event === 'microphone-permission' || payload.event === 'connecting-input') {
        setMicrophone(previous => previous?.status === 'starting' && previous.phase !== 'connecting-input'
          ? { ...previous, phase: payload.event } : previous);
        return;
      }
      if (payload.event === 'stop-failed') {
        if (savingSession.current === payload.session) return;
        stopWaiter.current?.fail();
        setMicrophone(old => old && old.status !== 'saving' ? { ...old, status: 'stop-failed' } : old);
        return;
      }
      if (payload.event === 'stopping') {
        setMicrophone(previous => previous && previous.status !== 'saving' ? { ...previous, status: 'stopping' } : previous);
        return;
      }
      if (payload.event === 'waiting' && playbackSession.current) {
        setMicrophone(previous => previous?.status === 'starting' ? { ...previous, status: 'waiting' } : previous);
        return;
      }
      if (payload.event === 'saving') {
        const finalizing = payload.finalizing === true;
        if (savingSession.current === payload.session) {
          // A late progress message cannot rewind processing to finalization.
          if (!finalizing) setMicrophone(current => current?.finalizing ? { ...current, finalizing: false } : current);
          return;
        }
        savingSession.current = payload.session;
        stopWaiter.current?.saving();
        setMicrophone(current => current && { ...current, status: 'saving', finalizing });
        return;
      }
      // The input may close before Escape finishes discarding the recording.
      // Suppress late activity but always consume the matching terminal event.
      const terminal = ['final', 'error', 'cancelled'].includes(payload.event);
      if (savingSession.current === payload.session && !terminal) return;
      if (payload.event === 'ready' || payload.event === 'recording') {
        const pending = saveInFlight.current?.session;
        if (payload.event === 'ready') {
          if (!(payload.frames > 0 && payload.sampleRate > 0)) return;
          setSpeechEvent(payload.onset === true ? { onset: true } : null);
          if (!payload.textOnly) {
            setTakes(rows => rows.filter(row => retainedOnNewRecording(row, pending)));
          }
        }
        const seconds = payload.sampleRate > 0 && payload.frames > 0
          ? Math.floor(payload.frames / payload.sampleRate) : null;
        setMicrophone(current => !current || ['stopping', 'stop-failed'].includes(current.status) ? current : {
          ...current, status: 'active', sourceLabel: payload.sourceLabel ?? current.sourceLabel, seconds,
          previousSave: current.previousSave ?? pending,
        });
      } else if (payload.event === 'text') {
        if (payload.activity || payload.committed || payload.tail) setSpeechEvent({ onset: false });
      } else if (terminal) {
        if (dictation.active.current === payload.session) dictation.active.current = null;
        savingSession.current = null;
        session.current = null;
        setMicrophone(null);
        const retryModel = cacheFailure.current;
        cacheFailure.current = null;
        if (playbackSession.current && payload.recordingIssue !== 'live_model_unavailable') setRecordPlayback(false);
        const lostInput = ['input', 'source'].includes(payload.recordingIssue);
        if (defaultSession.current === payload.session && lostInput) releaseDefaultInput();
        defaultSession.current = null;
        if (playbackSession.current || payload.event === 'error' || lostInput) {
          void refreshInputs.current?.();
        }
        if (payload.event === 'final') {
          const saved = payload.recordingPath && payload.frames > 0 && payload.sampleRate > 0;
          const deliveryError = payload.textOnly && payload.noSpeech && payload.dictation === 'not-inserted'
            ? '未识别到语音，请检查麦克风。'
            : payload.dictation === 'delivery-unconfirmed' ? '听写可能未完整输入，请检查原输入框。'
            : payload.dictation && !['inserted', 'cancelled'].includes(payload.dictation) ? '文字未写入。' : '';
          const retainError = saved && payload.draft && payload.undelivered;
          if (saved) {
            const take = {
              deliveryError: retainError ? deliveryError : '',
              finishedAt: new Date(), timingStarted: payload.timingPending ? performance.now() : null,
              scene: takeScene.current, path: payload.recordingPath, session: payload.session, issue: payload.recordingIssue,
              draft: payload.draft === true, timed: payload.hasTimedText === true, retryTiming: payload.retryTiming === true,
              timingPending: payload.timingPending === true, destination: payload.destination,
              paired: Boolean(!payload.recordingIssue && payload.text?.trim() && payload.subtitlePath &&
                payload.subtitlePath === payload.recordingPath.replace(/\.(?:mp3|wav)$/i, '.srt')),
              duration: Math.floor(payload.frames / payload.sampleRate),
            };
            setTakes(rows => [take, ...rows.filter(row => row.session !== take.session)]);
          }
          if (deliveryError && !retainError) setError(deliveryError);
          const issue = payload.recordingIssue;
          if (issue === 'live_model_unavailable' && !saved) {
            // The native Metal check completes asynchronously. Use the
            // exact selection captured at Start, not the listener's first render.
            setError('');
            retryModel?.();
          } else if (issue === 'microphone_access') {
            setError('请在系统设置中允许 OpenCC 使用麦克风。');
          } else if (playbackSession.current && issue === 'audio_access') {
            setError('请在系统设置中允许 OpenCC 录制系统音频。');
          } else if (issue === 'model') {
            setError('无法加载此模型。');
          } else if (payload.textOnly && playbackSession.current) {
            if (issue === 'recognition') setError('无法继续生成字幕。');
            else if (issue && issue !== 'empty') setError('请重新连接或选择声音来源');
          } else if (payload.textOnly) {
            if (issue === 'source' || issue === 'input') setError('无法使用所选麦克风。请重新选择。');
            else if (issue === 'empty') setError('没有收到声音，请重新选择音源。');
            else if (!payload.dictation) setError('文字未写入。');
          } else if (issue === 'scratch_space') setError('磁盘空间不足，请清理后重试。');
          else if (issue === 'space') setError('空间不足，请更换保存位置。');
          else if (issue === 'storage' || (!saved && !issue)) setError('录音未完整保存，请检查保存位置。');
          else if (issue === 'empty' && !saved && (playbackSession.current || takeScene.current === 'meeting')) {
            // Stop before the first packet is a valid empty take, regardless of source order.
            setEmptyRecording(takeScene.current);
          } else if (issue === 'empty') setError('没有收到声音，请重新选择音源。');
          else if (issue === 'source' || (playbackSession.current && issue === 'input')) {
            setError('请重新连接或选择声音来源');
          } else if (issue && !saved) setError(playbackSession.current ? '未能开始收音，请重试。' : '无法使用所选麦克风。请重新选择。');
        } else if (payload.event !== 'cancelled') {
          setError(playbackSession.current ? '未能开始收音，请重试。' : '无法使用所选麦克风。请重新选择。');
        }
        setSpeechEvent(null);
        stopWaiter.current?.finish();
      }
    }).then(cleanup => { if (alive) unlisten = cleanup; else cleanup(); });
    return () => { alive = false; unlisten?.(); };
  }, []);
  useEffect(() => {
    let alive = true;
    setModelReadFailed(false);
    Promise.all([
      window.__TAURI_INTERNALS__.invoke('get_streaming_profile'),
      window.__TAURI_INTERNALS__.invoke('streaming_models'),
    ]).then(([value, catalog]) => {
      if (!alive) return;
      if (!Array.isArray(catalog) || !catalog.length) {
        setModelReadFailed(true);
        return;
      }
      const backends = [...new Set(catalog.flatMap(model => model.devices))];
      setProfile(value);
      setModels(catalog);
      const form = readLiveForm() ?? value;
      const restored = restoreLiveSelection(form, catalog);
      setModelsByLanguage(restored.choices);
      setDevice(form?.device ?? preferredBackend(backends) ?? '');
      setLanguage(restored.language);
    }, () => { if (alive) setModelReadFailed(true); });
    return () => { alive = false; };
  }, [modelReadAttempt]);

  useEffect(() => {
    let alive = true;
    if (sourcesEnabled) window.__TAURI_INTERNALS__.invoke('live_setup_available').then(value => {
      if (alive) setSetupAvailable(value === true);
    }).catch(() => { if (alive) setSetupAvailable(false); });
    return () => { alive = false; };
  }, [sourcesEnabled]);

  async function openSetup() {
    setRecoveryFailed(false);
    try { await window.__TAURI_INTERNALS__.invoke('open_live_setup'); }
    catch { setRecoveryFailed(true); }
  }

  useEffect(() => {
    let alive = true;
    let unlisten;
    listen('opencc-live-model-progress', ({ payload }) => {
      if (!alive || downloadOperation.current?.cancelled || downloadOperation.current?.operation !== payload.operation) return;
      setDownload(current => {
        if (!current || current.id !== payload.modelId || !['fetching','applying'].includes(current.phase)) return current;
        if (payload.stage && (payload.stage === 'model') !== (current.step === 'model')) return current;
        if (!current.step || current.operation !== payload.operation) return current;
        return { ...current, activity: payload };
      });
    }).then(cleanup => { if (alive) unlisten = cleanup; else cleanup(); });
    return () => { alive = false; unlisten?.(); };
  }, []);

  useEffect(() => () => {
    const operation = downloadOperation.current;
    if (!operation) return;
    operation.cancelled = true;
    downloadOperation.current = null;
    void window.__TAURI_INTERNALS__.invoke('cancel_live_model', { operation: operation.operation }).catch(() => {});
  }, []);

  // A selected model can become unreadable after discovery. Invalidate
  // only this bundle. Retry must re-enter managed preparation, never switch
  // devices, reuse a stale ticket, or turn a shortcut into a click-to-record.
  function modelUnavailable(shortcut) {
    setModels(items => items.map(item => item.id === modelId ? { ...item, hasCachedWeights: false } : item));
    setDownload({ id: modelId, phase: 'failed', target: targetKey, timing: false, shortcut });
  }

  // Inspect only a failed weight transfer. Do not delay a cached launch,
  // block selection or offer a provider based on a network error alone.
  useEffect(() => {
    if (download?.phase !== 'failed' || !download.checkProvider) return;
    let current = true;
    const finish = rows => {
      if (!current) return;
      const row = Array.isArray(rows) && rows.find(item => item?.modelId === download.id && item.downloadable === false);
      const provider = row?.alternativeProvider === 'huggingface' ? 'Hugging Face'
        : row?.alternativeProvider === 'modelscope' ? 'ModelScope' : null;
      setDownload(previous => previous === download
        ? { ...previous, checkProvider: false, provider } : previous);
    };
    window.__TAURI_INTERNALS__.invoke('live_model_resources').then(finish, () => finish(null));
    return () => { current = false; };
  }, [download]);

  // As in OpenCC, selection only edits the form. Start prepares the exact
  // resources through the existing managed cache before any input is opened.
  async function prepareSelection(recordingSession, textOnly = false, dictationSetup = null) {
    if (downloadOperation.current || !selectedModel?.canStart) return false;
    const options = { modelId, device, language };
    const needsWeights = selectedModel.hasCachedWeights === false;
    if (dictationSetup && (recordingSession || !needsWeights || !atCursor || activeTarget.current !== targetKey)) return false;
    const prepareRecording = Boolean(recordingSession && captureAvailable);
    if (!prepareRecording && !needsWeights && applied) { setDownload(null); return true; }
    const operation = { operation: recordingSession ?? crypto.randomUUID(), setup: Boolean(dictationSetup),
      cancelled: false, target: targetKey };
    downloadOperation.current = operation;
    const current = () => downloadOperation.current === operation && !operation.cancelled;
    const sameTarget = () => current() && !operation.invalidated && activeTarget.current === operation.target;
    let timing = prepareRecording && !textOnly;
    let checkingWeights = false;
    setDownload({ id: modelId, phase: timing || needsWeights ? 'fetching' : 'applying', timing,
      operation: operation.operation, step: prepareRecording ? 'capture' : 'model' });
    const invoke = window.__TAURI_INTERNALS__.invoke;
    const preparingLabel = t(timing ? '正在准备字幕' : '正在准备模型…');
    try {
      // Even a cached recognizer can lack the files used to save timed text.
      // Reject an unsupported language before downloading speech weights.
      if (prepareRecording) {
        // A recorded video and a meeting may use the very same app and
        // recording folder. Only the user's scene determines placement.
        const layout = meeting ? { layout: 'meeting' } : {};
        const ready = await invoke('prepare_live_recording', {
          ...options, operation: recordingSession, input: captureInput, ...(mixing ? { additionalInputs: extraInputs } : {}), recordingDirectory: textOnly ? null : recording.directory,
          ...(!macPlayback && needsWeights ? { pendingModel: true } : {}),
          ...(macPlayback && atCursor ? { dictation: true } : {}),
          ...(dictation.active.current === recordingSession
            ? { overlay: { source: 'OpenCC Live', stop: stopLabel, stopping: t('正在停止…'), preparing: preparingLabel, waiting: t(textOnly ? '正在听写' : '录音中'),
                ...(!textOnly ? { finalizing: t('正在定稿…') } : {}),
                feedback: {
                  notInserted: t('文字未写入。'),
                  unconfirmed: t('听写可能未完整输入，请检查原输入框。'),
                  noSpeech: t('未识别到语音，请检查麦克风。'),
                } } }
            : { overlay: { source: 'OpenCC Live', stop: stopLabel,
                stopping: t('正在停止…'),
                preparing: preparingLabel, waiting: t('等待声音'),
                ...(!macPlayback ? { ...layout, recognizing: t('识别中') } : {}),
                ...(!textOnly && !macPlayback ? { meeting: t('录音中'), finalizing: t('正在定稿…') } : {}),
                ...(macPlayback ? { controls: {
                  ...layout,
                  ...(!textOnly ? { meeting: t('录音中'), recognizing: t('识别中'), finalizing: t('正在定稿…') } : {}),
                  ...panelLabels(t, stopLabel),
                } } : {}),
              } }),
        });
        if (!sameTarget()) return false;
        if (ready !== true) {
          if (ready !== false) throw new Error('live_recording_not_prepared');
          setDownload({ id: modelId, phase: 'unsupported', target: targetKey });
          return false;
        }
        timing = false;
        if (needsWeights) setDownload({ id: modelId, phase: 'fetching', operation: operation.operation, step: 'model' });
      }
      if (needsWeights) {
        checkingWeights = true;
        await invoke('prepare_live_model', { operation: operation.operation, modelId,
          ...(dictationSetup ? { dictationSetup } : {}) });
        checkingWeights = false;
        if (!current()) return false;
        setModels(items => items.map(item => item.id === modelId ? { ...item, hasCachedWeights: true } : item));
      }
      if (!sameTarget()) return false;
      // Setup is cache-only. Even an instant cache hit must not enter
      // the old input, start a microphone, or apply an abandoned profile.
      if (dictationSetup) {
        setDownload({ id: modelId, phase: 'dictation-ready', target: targetKey });
        return false;
      }
      if (applied && !needsWeights) return true;
      setDownload({ id: modelId, phase: 'applying' });
      const saved = await invoke('set_streaming_options', options);
      if (!current()) return false;
      if (!appliedModelProfile(saved, selectedModel, language, device)) {
        throw new Error('Unexpected streaming profile');
      }
      setProfile(saved);
      // A native profile records what ran, not necessarily a manual choice.
      // Keep an automatic first start automatic across a fresh launch.
      try {
        localStorage.setItem(liveFormKey, JSON.stringify({
          device, language, modelId: modelsByLanguage[language] ?? '', modelsByLanguage,
        }));
      } catch { /* The running profile is still valid. */ }
      return sameTarget();
    } catch (cause) {
      if (!sameTarget()) return false;
      if (String(cause) === 'dictation_target') return false;
      if (String(cause) === 'live_model_unavailable') {
        modelUnavailable(Boolean(dictationSetup || atCursor));
        return false;
      }
      if (String(cause) === 'live_source_lost') {
        setError('未能开始收音，请重试。');
        void refreshInputs.current?.();
        return false;
      }
      if (String(cause) === 'live_overlay_unavailable') {
        setError('字幕窗不可用。');
        return false;
      }
      if (['live_recording_folder_changed', 'live_recording_folder_unwritable'].includes(String(cause))) {
        liveFolders.invalidateRecording();
        return false;
      }
      const phase = String(cause) === 'live_installation_invalid' ? 'installation'
        : String(cause) === 'live_recording_worker_update' ? 'update' : 'failed';
      setDownload({ id: modelId, phase, checkProvider: checkingWeights,
        timing, mediaTool: String(cause) === 'live_recording_tool', shortcut: Boolean(dictationSetup) || (dictation.active.current === recordingSession && Boolean(recordingSession)), target: targetKey });
      return false;
    } finally {
      if (downloadOperation.current === operation) {
        downloadOperation.current = null;
        setDownload(state => ['failed', 'unsupported', 'update', 'installation', 'dictation-ready'].includes(state?.phase) ? state
          : operation.invalidated && !operation.cancelled ? { id: modelId, phase: 'changed' } : null);
      }
    }
  }

  async function cancelPreparation() {
    const operation = downloadOperation.current;
    if (!operation || operation.cancelled) return;
    operation.cancelled = true;
    setDownload(current => current && { ...current, phase: 'cancelling' });
    // A failed cancellation must never restore permission to start capture.
    if (playbackInput || mixing || download?.phase === 'fetching' || operation.setup) {
      try { await window.__TAURI_INTERNALS__.invoke('cancel_live_model', { operation: operation.operation }); }
      catch { /* Ignore a late completion. A verified cache entry can be reused on retry. */ }
    }
  }

  const applied = appliedModelProfile(profile, models.find(model => model.id === modelId), language, device);

  const liveDevices = [...new Set(models.flatMap(model => model.devices))];
  const runtimesMissing = models.length > 0 && liveDevices.length === 0;
  const liveLanguages = [...new Set(models.flatMap(model => (model.languages ?? []).map(speechLanguage)))];
  const languageLabel = value => {
    if (value === 'auto') return t('自动识别');
    // ar-AR is this model's native Arabic prompt key, not Argentina support.
    // Keep the actual selection intact; reuse OpenCC's ordinary Arabic label.
    const displayValue = value === 'ar-AR' ? 'ar' : value;
    return value === 'zh-CN' ? t('普通话')
      : t.languageLabel(languages.source.find(item => item.value === displayValue)
        ?? { value: displayValue, label: displayValue });
  };
  const sourceLabel = value => {
    if (!multiPicker && value === source && effectiveLabel) return effectiveLabel;
    if (value === 'auto') return t('自动选择来源');
    if (value === defaultChoice && defaultInput) return t('系统默认输入') + ' · ' + defaultInputLabel;
    if (value === 'default' || value.startsWith('default:')) return t('系统默认输入');
    if (value.startsWith('app:') || value.startsWith('render:')) {
      const items = value.startsWith('app:') ? applications : outputs;
      const chosen = items.find(item => item.id === value);
      return chosen ? audioLabel(items, chosen)
        : selectedInputs.current.get(value)?.label;
    }
    const input = microphones.find(item => item.id === value.slice(4));
    return input ? audioLabel(microphones, input) : selectedInputs.current.get(value)?.label;
  };
  const modelLabel = id => {
    const model = models.find(item => item.id === id);
    if (!model) return id;
    return model.precision && !model.name.endsWith(model.precision)
      ? model.name + ' ' + model.precision : model.name;
  };
  const joinedSources = ids => ids.map(id => sourceLabel(id) || t('声音来源已断开。')).join(' + ');
  const pendingLabels = pendingChange && (
    pendingChange.meetingIds ? [joinedSources(meetingIds), joinedSources(pendingChange.meetingIds) || t('选择声音来源')] :
    'scene' in pendingChange ? [t(scenes[scene][0]), t(scenes[pendingChange.scene][0])]
      : 'source' in pendingChange ? [sourceLabel(source), sourceLabel(pendingChange.source)]
      : 'language' in pendingChange ? [languageLabel(language), languageLabel(pendingChange.language)]
      : 'device' in pendingChange ? [streamingBackends[device] ?? device, streamingBackends[pendingChange.device] ?? pendingChange.device]
      : [modelLabel(modelId), modelLabel(pendingChange.modelId)]
  );
  const modelChoices = models.map(item => {
    const nativeLanguage = resolveModelLanguage(item, language);
    const micUnsupported = (available || source !== 'auto') && item.supportsMicrophone === false;
    const compatible = !micUnsupported && Boolean(nativeLanguage) && item.devices.includes(device);
    const languageHint = nativeLanguage ? ''
      : item.languages?.length === 1 && item.languages[0] === 'auto'
        ? t('请选择「自动识别」。')
      : language === 'auto' ? t('请指定识别语言。')
      : publisherListsLanguage(item.id, language) ? languageLabel(language) + ' · ' + t('此版本暂不支持')
      : t('此模型不支持{0}。').replace('{0}', languageLabel(language));
    const incompatible = micUnsupported ? t(playbackInput ? '此版本暂不支持' : '此模型暂不支持麦克风。')
      : languageHint ? languageHint
      : !item.devices.includes(device) && !runtimesMissing ? t('此设备缺少实时字幕组件。') : '';
    // The menu represents registered models. Cache and provider checks
    // belong to the explicit start operation and never decide user choice.
    return { ...item, languageHint, canStart: compatible, incompatibility: incompatible };
  });
  const modelGroups = groupModelChoices(modelChoices);
  const modelOption = item => <option key={item.id} value={item.id}>
    {modelLabel(item.id)}{item.id === recommendedModel ? ' · ' + t('推荐') : ''}
  </option>;
  const selectedModel = modelChoices.find(item => item.id === modelId);
  const selected = Boolean(selectedModel?.canStart);
  const displayedModel = selectedModel?.id ?? '';
  const alternative = !sourcePending && download?.phase === 'failed' && download.target === targetKey &&
    download.id === displayedModel && selectedModel?.canStart && selectedModel.hasCachedWeights === false &&
    !liveFolders.folders?.modelRestartRequired && download.provider;
  const modelHint = alternative ? t('在设置中选择 {0}').replace('{0}', alternative) : selectedModel?.incompatibility;
  const saving = microphone?.status === 'saving';
  const enabled = Boolean(microphone) && !saving;
  const preparing = ['fetching', 'applying', 'cancelling'].includes(download?.phase);
  const locked = saving || (Boolean(savingTake) && !destinationConfirmed) || toggling || preparing || microphone?.status === 'starting';
  const actionLocked = locked || microphone?.status === 'stopping' || closeRequested || liveFolders.working || Boolean(pendingChange);
  const controlsLocked = actionLocked || stopFailed;
  const recognizing = Boolean(available && microphone?.status === 'active' && captionActivity);

  async function saveTake(take) {
    if (saveInFlight.current) return;
    const id = take.session;
    const request = crypto.randomUUID();
    saveInFlight.current = { session: id, request, confirmed: false };
    setDestinationConfirmed(false);
    // Time in the native file picker belongs to the user. The existing
    // destination for an incomplete pair needs no new picker.
    setSaveStarted(take.subtitlePending ? performance.now() : null);
    setSavingTake(id);
    try {
      const result = await window.__TAURI_INTERNALS__.invoke('save_live_recording', { session: id, request });
      if (result === null) return;
      const path = typeof result === 'string' ? result : result?.path;
      if (!path || typeof path !== 'string') throw new Error();
      const paired = typeof result === 'string' ? take.timed : result.hasTimedText === true;
      const subtitlePending = !paired && result.subtitlePending === true;
      setTakes(rows => rows.map(row => {
        if (row.session !== id) return row;
        return { ...row, saved: true, path, timed: paired, paired, subtitlePending, retry: false, retryTiming: false, timingPending: false,
          issue: paired && row.issue === 'recognition' ? '' : row.issue };
      }));
      return { paired, subtitlePending };
    } catch (failure) {
      setTakes(rows => rows.map(row => {
        if (row.session !== id) return row;
        if (String(failure) === 'timing') return { ...row, timingPending: false, retryTiming: true,
          issue: row.issue || 'recognition', retry: false };
        return { ...row, retry: true, nameTaken: String(failure) === 'recording_name_taken' };
      }));
    } finally {
      saveInFlight.current = null;
      setDestinationConfirmed(false);
      setSavingTake(null);
      setSaveStarted(null);
    }
  }
  const recordingTime = seconds => (seconds >= 3600 ? Math.floor(seconds / 3600) + ':' : '') +
    [Math.floor(seconds / 60) % 60, seconds % 60].map(value => String(value).padStart(2, '0')).join(':');
  const feedback = preparationProgress(download?.activity, t);
  const resourceStage = download?.activity?.stage ?? (download?.timing ? 'timing' : 'model');
  const subject = resourceStage === 'runtime' ? (device === 'cpu' ? 'CPU' : 'GPU (CUDA)')
    : resourceStage === 'timing' ? t('对齐模型')
    : resourceStage === 'recorder' ? t('录音') : modelLabel(modelId);
  const status = download?.phase === 'cancelling' ? '正在取消…'
    : preparing ? feedback.label || (download.timing ? '正在准备字幕' : '正在准备模型…')
    : microphone?.status === 'stop-failed' ? '未能确认停止，请重试。'
    : saving ? (macPlayback && !microphone.finalizing ? '录音已停止，正在处理音频…' : '正在定稿…')
    : microphone?.status === 'stopping' ? (microphone.cancelling ? '正在取消…' : '正在停止…')
    : microphone?.status === 'waiting' ? '等待声音'
    : microphone?.status === 'starting' ? (microphone.phase === 'microphone-permission'
      ? '等待麦克风授权…' : microphone.phase === 'connecting-input' ? '正在连接音源…' : '加载模型')
    : recognizing ? '识别中'
    : enabled ? (microphone?.textOnly ? (playbackInput ? '等待声音' : '正在听写') : '录音中')
    : video ? '已关闭' : null;

  async function captionAction(action) {
    const pending = downloadOperation.current;
    const id = session.current || pending?.operation;
    if (!(playbackInput || meeting) || !id || saving || pending?.cancelled) return;
    try {
      await window.__TAURI_INTERNALS__.invoke('live_caption_action', { session: id, action });
    } catch {
      if (id === session.current || (pending && pending === downloadOperation.current && !pending.cancelled)) {
        setError('字幕窗不可用。');
      }
    }
  }

  async function stopMicrophone() {
    const id = session.current;
    if (!id) return;
    setMicrophone(current => current && { ...current, status: 'stopping' });
    let timeout;
    try {
      const finished = new Promise((resolve, reject) => {
        const expire = () => reject(new Error(t('等待结束录音超时。')));
        timeout = setTimeout(expire, 10000);
        // Acknowledged input closure is independent of aligning and publishing the SRT.
        stopWaiter.current = {
          finish: resolve,
          fail: () => reject(new Error('stop-failed')),
          saving() { clearTimeout(timeout); timeout = setTimeout(expire, 200000); },
        };
      });
      // The matching terminal event seals the take. The IPC reply only
      // confirms dispatch and may arrive after the final event or a retry.
      const waiter = stopWaiter.current;
      window.__TAURI_INTERNALS__.invoke('stop_live_microphone', { session: id }).catch(() => {
        if (stopWaiter.current === waiter && session.current === id && savingSession.current !== id) waiter.fail();
      });
      await finished;
    } catch (failure) {
      if (session.current === id && savingSession.current !== id)
        setMicrophone(old => old && old.status !== 'saving' ? { ...old, status: 'stop-failed' } : old);
      throw failure;
    } finally {
      clearTimeout(timeout);
      stopWaiter.current = null;
    }
  }

  // A recovered recording is a local result, never a request to resume
  // input, restore a shortcut, or insert text in the focused application.
  useEffect(() => {
    let alive = true;
    recoveryRead.current ??= window.__TAURI_INTERNALS__.invoke('recover_live_recordings');
    recoveryRead.current.then(items => {
      if (!alive || !Array.isArray(items) || !items.length) return;
      const recovered = items.map(item => ({ ...item, recovered: true, draft: true,
        finishedAt: new Date(item.finishedAt), path: '', issue: item.interrupted ? 'gap' : '' }));
      setTakes(rows => [...rows, ...recovered.filter(item => !rows.some(row => row.session === item.session))]);
      if (!session.current && !downloadOperation.current && !saveInFlight.current) {
        setReviewRecovered(true);
        setCloseRequested(true);
      }
    }).catch(() => { if (alive) setError('无法读取未保存的录音。'); });
    return () => { alive = false; };
  }, []);

  // Closing must go back through the native guard for every remaining take.
  // The renderer owns labels and choices, never the audio or the discard path.
  const closeTake = takes.find(row => row.draft && (!row.saved || row.subtitlePending));
  const saveLabel = take => take?.subtitlePending ? t('重试保存') + ' · SRT'
    : take?.saved ? t('另存为…') : t('保存');
  const activeSave = savingTake && takes.find(row => row.session === savingTake);
  const saveStatus = activeSave?.subtitlePending ? '正在保存字幕…'
    : !destinationConfirmed ? '选择保存位置…'
    : activeSave?.timingPending || activeSave?.retryTiming ? '正在生成字幕…'
    : '正在保存…';
  const sceneNotices = {};
  for (const id of Object.keys(scenes)) {
    if (id === scene) continue;
    const rows = takes.filter(row => row.scene === id && row.draft && !row.recovered);
    if (rows.some(row => row.session === savingTake)) sceneNotices[id] = saveStatus;
    else if (rows.some(row => row.subtitlePending)) sceneNotices[id] = '录音已保存，字幕未保存。';
    else if (rows.some(row => row.retry)) sceneNotices[id] = '保存失败。';
    else if (rows.some(row => !row.saved)) sceneNotices[id] = '未保存的录音';
  }
  const closeRecording = microphone && !microphone.textOnly;
  const closingAudio = closeRecording && ['stopping', 'saving'].includes(microphone.status);
  const [stopStarted, setStopStarted] = useState(null);
  useEffect(() => {
    setStopStarted(closingAudio ? performance.now() : null);
  }, [closingAudio]);
  useEffect(() => {
    let alive = true, unsubscribe;
    listen('opencc-live-close', () => {
      if (alive) {
        returnHome.current = null;
        setReviewRecovered(false);
        setCloseRequested(true);
      }
    }).then(cleanup => { if (alive) unsubscribe = cleanup; else cleanup(); });
    return () => { alive = false; unsubscribe?.(); };
  }, []);
  const closingDuringSave = !closeRecording && savingTake && (!closeBusy || !closeTake);
  const closeSubject = closeRecording ? 'active' : savingTake || closeTake?.session;
  useLayoutEffect(() => {
    if (!closeRequested) return;
    if (!closeSubject) {
      if (!closeBusy) {
        const back = returnHome.current;
        returnHome.current = null;
        setCloseRequested(false);
        if (back) void back();
      }
      return;
    }
    const dialog = closeDialog.current;
    if (dialog && !dialog.open) dialog.showModal();
    closeBack.current?.focus?.();
  }, [closeRequested, closeSubject, closeBusy]);

  function returnToLive() {
    if (closeBusy && !closingAudio) return;
    returnHome.current = null;
    closeDialog.current?.close?.();
    setReviewRecovered(false);
    setCloseRequested(false);
    setCloseError('');
  }

  async function resolveClose(action) {
    if (closeBusy || (saveInFlight.current && action !== 'stop')) return;
    setCloseBusy(true);
    setCloseError('');
    try {
      if (action === 'stop') {
        if (closeRecording && !closingAudio && !stopWaiter.current) await stopMicrophone();
        return;
      }
      if (!closeTake || closeRecording) return;
      const id = closeTake.session;
      if (action === 'save') {
        const result = await saveTake(closeTake);
        if (!result) return;
        // Never quit past an unexpected audio-only result. Keep the saved
        // path visible and leave other takes untouched for the next close.
        if (!result.paired && (result.subtitlePending || closeTake.timed || closeTake.timingPending || closeTake.retryTiming)) {
          returnHome.current = null;
          setCloseRequested(false);
          if (closeTake.scene !== scene) setError('录音已保存，字幕未保存。');
          return;
        }
      }
      await window.__TAURI_INTERNALS__.invoke('resolve_live_close', {
        discard: action === 'discard' ? id : null,
        ...(reviewRecovered || returnHome.current ? { keepOpen: true } : {}),
      });
      if (action === 'discard') setTakes(rows => rows.filter(row => row.session !== id));
    } catch {
      // The close dialog already renders the session's stop state. A
      // rejected stop is not necessarily a timeout or a failed save.
      if (action !== 'stop') setCloseError('关闭失败，请重试。');
    } finally {
      setCloseBusy(false);
    }
  }

  async function applyChange(change) {
    setToggling(true);
    setError('');
    try {
      if (session.current) await stopMicrophone();
      setDownload(null);
      if ('scene' in change || 'source' in change) {
        setSceneState(old => {
          const selected = change.scene ?? old.selected;
          return { ...old, selected,
            ...(selected === 'meeting' && 'source' in change ? { meetingExtras: change.meetingIds?.slice(1) || [] } : {}),
            sources: 'source' in change ? { ...old.sources, [selected]: change.source } : old.sources };
        });
      } else {
        const nextLanguage = speechLanguage(change.language ?? language);
        const choices = 'modelId' in change ? { ...modelsByLanguage, [nextLanguage]: change.modelId } : modelsByLanguage;
        const form = { modelId: choices[nextLanguage] ?? '', modelsByLanguage: choices,
          language: nextLanguage, device: change.device ?? device };
        setModelsByLanguage(choices);
        setLanguage(form.language);
        setDevice(form.device);
        try { localStorage.setItem(liveFormKey, JSON.stringify(form)); }
        catch { /* Keep the choice for this window. */ }
      }
    } catch {
      // Keep the original selection. A retry can only stop the active
      // session; it must never replay a previous change on a later one.
      setError('设置未更改。');
    } finally {
      dismissChange();
      setToggling(false);
    }
  }

  function requestChange(change) {
    if (stopFailed || controlsLocked || ('source' in change && !acceptsSource(scene, change.source, macPlayback))) return;
    if (liveFolders.working || downloadOperation.current) return;
    if (!enabled) {
      void applyChange(change);
      return;
    }
    changeOrigin.current = globalThis.document?.activeElement;
    setPendingChange(change);
  }

  useEffect(() => {
    if (pendingChange) {
      changeDialog.current?.showModal?.();
      cancelChange.current?.focus?.();
    }
  }, [pendingChange]);

  function dismissChange() {
    changeDialog.current?.close?.();
    setPendingChange(null);
    const origin = changeOrigin.current;
    changeOrigin.current = null;
    if (origin) requestAnimationFrame(() => origin.focus());
  }

  async function toggle(shortcutSession = null, retain = true) {
    if (!scene || (shortcutSession && (!atCursor || !micId || enabled)) ||
        (atCursor && !shortcutSession && !enabled && !downloadOperation.current)) return;
    if (multiPicker && !enabled && sourceControl.current) sourceControl.current.open = false;
    const textOnly = shortcutSession ? !retain : video && playbackInput && !recordPlayback;
    if (downloadOperation.current) return cancelPreparation();
    const id = !enabled ? (shortcutSession || crypto.randomUUID()) : null;
    const releasePending = async () => {
      if (!id) return; // Every prepared session now owns a caption window.
      try { await window.__TAURI_INTERNALS__.invoke('cancel_live_model', { operation: id }); }
      catch { /* Never redirect a cancelled start to another session. */ }
    };
    if (!enabled) {
      if ((textOnly ? speechBlocked : startBlocked) || !targetKey) return;
      setEmptyRecording(null);
      if (playbackInput) setError('');
      if (!(await prepareSelection(id, textOnly)) || activeTarget.current !== targetKey) {
        await releasePending();
        return;
      }
    }
    setToggling(true);
    setError('');
    try {
      if (enabled) {
        await stopMicrophone();
      } else {
        session.current = id;
        cacheFailure.current = () => {
          if (activeTarget.current === targetKey) modelUnavailable(Boolean(shortcutSession));
        };
        takeScene.current = scene;
        playbackSession.current = playbackInput || mixing;
        defaultSession.current = usingDefault ? id : null;
        setMicrophone({ status: 'starting', sourceLabel: selectedLabel, textOnly });
        try {
          await window.__TAURI_INTERNALS__.invoke('start_live_microphone', {
            ...(shortcutSession ? { dictation: true } : {}),
            // Reuse the exact endpoint token prepared before model loading.
            session: id, input: captureInput, ...(mixing ? { additionalInputs: extraInputs } : {}), recordingDirectory: textOnly ? null : recording.directory,
          });
          return true;
        } catch (failure) {
          await releasePending();
          if (session.current !== id) return;
          cacheFailure.current = null;
          session.current = null;
          defaultSession.current = null;
          setMicrophone(null);
          if (String(failure) === 'dictation_target') return;
          if (String(failure) === 'live_model_unavailable') {
            modelUnavailable(Boolean(shortcutSession));
            return;
          }
          if (String(failure) === 'live_mix_unavailable') {
            setError('此设备缺少实时字幕组件。');
            return;
          }
          if (String(failure) === 'live_source_lost') {
            setError('未能开始收音，请重试。');
            void refreshInputs.current?.();
            return;
          }
          if (String(failure) === 'live_overlay_unavailable') {
            setError('字幕窗不可用。');
            return;
          }
          if (String(failure) === 'live_recording_not_prepared') {
            setDownload({ id: modelId, phase: 'failed', timing: true, shortcut: Boolean(shortcutSession), target: targetKey });
            return;
          }
          if (['live_recording_folder_changed', 'live_recording_folder_unwritable'].includes(String(failure))) {
            liveFolders.invalidateRecording();
            return;
          }
          throw failure;
        }
      }
    } catch {
      // Stop failures have their own session-scoped status and retry.
      if (!enabled) setError(playbackInput ? '未能开始收音，请重试。' : '无法使用所选麦克风。请重新选择。');
    } finally {
      setToggling(false);
    }
  }

  const recordingBlocked = needsRecording && download?.target === targetKey &&
    ['unsupported', 'update'].includes(download?.phase);
  const installationInvalid = download?.phase === 'installation' && download.target === targetKey;
  const speechBlocked = !captureAvailable || !available || !selected || installationInvalid;
  const startBlocked = Boolean(sourcePending) || speechBlocked || recordingBlocked ||
    (needsRecording && (!recording?.available || !recording.directory));
  // Only the settings stay locked until the first audio packet. As soon
  // as native start has accepted this session, its Stop must be available.
  const primaryDisabled = download?.phase === 'cancelling' || toggling || microphone?.status === 'stopping' ||
    (microphone?.status === 'starting' ? closeRequested :
      !preparing && (actionLocked || (!enabled && (!sourcesLoaded || startBlocked))));
  const dictation = useDictation({
    enabled: shortcutSupported, mac: macPlayback, shortcut, setShortcut,
    mic: Boolean(atCursor && micId && micEntry && !micEntry.unsupported), error: setError,
    blocked: controlsLocked || startBlocked || enabled || !sourcesLoaded,
    prepare: atCursor && selectedModel?.hasCachedWeights === false
      ? () => prepareSelection(null, true, {
          source: modelLabel(modelId), preparing: t('正在准备模型…'), cancel: t('取消'),
          ready: t('模型已就绪，请再按快捷键开始听写。'), failed: t('模型准备失败。'),
        }) : null,
    start: (id, retain) => toggle(id, retain),
    stop: id => {
      if (session.current === id) setMicrophone(old => old && old.status !== 'saving'
        ? { ...old, status: 'stopping', cancelling: old.cancelling || (!macPlayback && old.status === 'starting') }
        : old);
    },
    cancel: id => {
      if (downloadOperation.current?.operation === id) void cancelPreparation();
      else if (session.current === id) setMicrophone(old => old && old.status !== 'saving'
        ? { ...old, status: 'stopping', cancelling: true } : old);
    },
  });
  let instruction;
  if (preparing) {
    // Dictation and meeting already turn their primary action into Cancel.
    // Video keeps its switch, so give only that scene a labelled Cancel action.
    instruction = video && download.phase !== 'cancelling'
      ? { action: t('取消'), run: () => void cancelPreparation() } : null;
  } else if (atCursor && download?.phase === 'dictation-ready' && download.target === targetKey && dictation.key) {
    instruction = { message: t('模型已就绪，请再按快捷键开始听写。') };
  } else if (download?.phase === 'changed' && available && !startBlocked) {
    instruction = { message: t('音源已更改，请重新开启。') };
  } else if (recordingBlocked) {
    instruction = { message: t(download.phase !== 'unsupported' ? '请更新 OpenCC 后重试。'
      : meeting ? '此语言暂不支持录音字幕，请更换源语言。'
      : '此语言暂不支持录音字幕。可关闭「同步录音」后继续。') };
  } else if (sourcePending) {
    instruction = { message: t('模型下载来源') + ' · ' + t('正在保存…') };
  } else if (download?.phase === 'failed' && download.checkProvider && download.target === targetKey) {
    instruction = { message: t('正在检查来源…') };
  } else if (alternative) {
    // Keep the failure in view even if the model picker is below the fold.
    instruction = { message: t('模型准备失败。') };
  } else if (download?.phase === 'failed' && download.shortcut && download.target === targetKey) {
    instruction = { message: t(download.mediaTool ? '录音组件准备失败。' : download.timing ? '字幕资源准备失败。' : '模型准备失败。') + ' ' + dictation.key };
  } else if (download?.phase === 'failed' && available && !startBlocked) {
    instruction = { message: t(download.mediaTool ? '录音组件准备失败。' : download.timing ? '字幕资源准备失败。' : '模型准备失败。'), action: t('重试'), run: () => void toggle() };
  } else if (!enabled && (runtimesMissing || installationInvalid || inputError === 'installation')) {
    const canRepair = setupAvailable && !recoveryFailed;
    instruction = {
      message: t('实时字幕组件不可用。') + (canRepair ? '' : ' ' + t('请重新运行当前版本的 OpenCC Setup。')),
      action: canRepair ? t('修复安装…') : null, run: () => void openSetup(),
    };
  } else if (inputError && !enabled) {
    instruction = { message: t('无法读取当前来源'), action: t('重试'), run: () => void refreshInputs.current?.() };
  } else if (source === 'auto' && hasSourceList && !available) {
    // The field itself prompts for a choice. Add help only when no choice exists.
    if (atCursor && sourcesLoaded && !microphones.some(item => !item.unsupported))
      instruction = { message: t('尚未连接声音来源。') };
  } else if (macPlayback && micEntry?.unsupported) {
    instruction = { message: t('所选声音来源不可用') };
  } else if (missingMeetingIds.length) {
    const missing = missingMeetingIds.map(sourceLabel).filter(Boolean).join(' + ');
    instruction = { message: <>{missing && <><bdi>{missing}</bdi> · </>}
      {t(enabled || controlsLocked ? '声音来源已断开。' : '请取消勾选已断开的音源。')}</> };
  } else if (multiPicker && source !== 'auto' && !available && !enabled) {
    instruction = { message: t('所选声音来源不可用') };
  } else if (chooseAgain || (playbackInput && !available && !enabled)) {
    instruction = { message: t('声音来源已断开。') };
  } else if (!playbackInput && !available) {
    instruction = { message: t('请选择可用的麦克风。') };
  } else if (available && !enabled && !locked && models.length && !selectedModel) {
    instruction = { message: t('请先选择可用的字幕模型') };
  } else if ((playbackInput || meeting) && available && !enabled && !locked && !error && emptyRecording === scene) {
    instruction = { message: t('未收到声音，未生成录音。') };
  }

  // Keep the action name stable. Its description and the live region use
  // the same status text; the running clock must never retrigger it.
  const meetingScope = meeting && (source === 'auto'
    ? t('线上会议选会议应用或系统声音，现场会议选麦克风或声卡。')
    : (available || enabled) && [
        hasSystem && hasApp && t('应用声音可能被录制两次。'),
        hasOutput && hasMic && t('已选麦克风，建议佩戴耳机以减少回声。'),
        hasOutput && !hasMic && t('未选择麦克风，可能录不到你的发言。'),
        !hasOutput && hasMic && t('仅录制所选输入，不另录系统声音。'),
      ].filter(Boolean).join(' '));
  // Switching scenes is safe. Warn before the user starts another recording
  // while the previous result and its Save button are on a different card.
  const expiring = needsRecording && !microphone && !preparing
    ? takes.filter(row => row.draft && !row.saved && row.scene !== scene && scenes[row.scene] &&
      !retainedOnNewRecording(row, savingTake))
    : [];
  const actionDescription = [
    status && 'opencc-live-status',
    modelHint && 'live-model-guidance',
    instruction?.message && 'opencc-live-instruction',
    scope && 'playback-scope',
    meetingScope && 'live-meeting-save',
    showRecording && 'recording-location',
    expiring.length > 0 && 'live-previous-take',
  ].filter(Boolean).join(' ');

  const confirmation = pendingChange && <dialog ref={changeDialog} className="app-settings-dialog live-change" aria-labelledby="live-change-title"
    onCancel={event => { event.preventDefault(); if (!locked) dismissChange(); }}>
    <p id="live-change-title" aria-live="polite" aria-atomic="true">{toggling && status
      ? t(status)
      : t((meeting || (video && recordPlayback)) ? '从{0}换成{1}？录音会停止。'
        : atCursor ? '从{0}换成{1}？实时听写会停止。' : '从{0}换成{1}？实时字幕会停止。')
        .replace(/\{([01])\}/g, (_, index) => pendingLabels[index] || t('所选声音来源不可用'))}</p>
    <button ref={cancelChange} className="secondary" type="button" disabled={locked} onClick={dismissChange}>{t('取消')}</button>
    <button type="button" disabled={locked} onClick={() => void applyChange(pendingChange)}>{stopLabel}</button>
  </dialog>;
  return <OpenCCPage title="OpenCC Live" locale={locale} dir={dir} Settings={Settings}
    homeDisabled={Boolean(microphone || controlsLocked || savingTake || sourcePending || dictation.working || closeBusy)}
    beforeHome={back => {
      if (session.current || downloadOperation.current || saveInFlight.current) return;
      if (!closeTake) return back();
      returnHome.current = back;
      setReviewRecovered(false);
      setCloseRequested(true);
    }}
    settings={{ t, busy: locked || enabled, uiLocale,
      onUiLocaleChange: updateUiLocale, onResourceSourceChange: refreshResources, sourcePending, onSourcePending: setSourcePending,
      live: true, liveFolders, openDictation, openSourceSettings,
      captionSettings: <CaptionPreview key={scene + '/' + locale} t={t} scene={scene} />,
      dictationSettings: shortcutSupported && <DictationShortcut controls={dictation} t={t} busy={controlsLocked || enabled} /> }}>
    {hasSourceList && <SceneCards scene={scene} t={t} disabled={controlsLocked} notices={sceneNotices}
      onChoose={next => requestChange({ scene: next })} />}
    <section className="live-source" onKeyDown={closeDisclosure}>
      {multiPicker ? <details className="live-meeting-inputs" ref={sourceControl}
        onToggle={event => {
          const panel = event.currentTarget;
          if (!panel.open || enabled) return;
          const list = panel.querySelector?.('.live-input-checklist');
          if (list && missingMeetingIds.length) list.scrollTop = 0;
          void refreshInputs.current?.();
        }}>
        <summary id="opencc-live-source" aria-label={t('音源（可多选）') + ' · ' + (joinedSources(meetingIds) || t('选择声音来源'))}
          aria-describedby={missingMeetingIds.length && instruction?.message ? 'opencc-live-instruction' : undefined}>
          {joinedSources(meetingIds) || t('选择声音来源')}
        </summary>
        <div className="live-input-checklist">
          {missingMeetingIds.map(id =>
            <label key={id}><input type="checkbox" checked disabled={controlsLocked} onChange={() => {
              // The checked row will disappear. Keep keyboard navigation in
              // the source picker without shifting focus during capture.
              if (!enabled) sourceControl.current?.querySelector?.('summary')?.focus({ preventScroll: true });
              const ids = meetingIds.filter(value => value !== id);
              requestChange({source: ids[0] || 'auto', meetingIds: ids});
            }} />{sourceLabel(id)} {t('声音来源已断开。')}</label>)}
          {[
            ['应用声音', applications, ''],
            ['系统声音', outputs, ''],
            ['音频输入', microphones, 'mic:'],
          ].map(([label, rows, prefix]) => rows.length > 0 && <fieldset key={label}>
            <legend>{t(label)}</legend>
            {rows.map(row => {
              const value = prefix && usingDefault && row.id === defaultInput?.id && source === defaultChoice
                ? source : prefix + row.id;
              const checked = meetingIds.includes(value);
              return <label key={value}><input type="checkbox" checked={checked}
                disabled={controlsLocked || (!checked && (!row.meetingMix || row.unsupported))}
                onChange={() => {
                  const ids = checked ? meetingIds.filter(id => id !== value) : [...meetingIds, value];
                  requestChange({source: ids[0] || 'auto', meetingIds: ids});
                }} />
                <bdi>{audioLabel(rows, row)}</bdi>{prefix && row.default ? ' · ' + t('系统默认输入') : null}
              </label>;
            })}
          </fieldset>)}
        </div>
      </details> : <div className="fields"><select id="opencc-live-source"  ref={sourceControl} aria-label={t('音源')} value={chooseAgain ? 'auto' : source}
        onFocus={() => {
          if (!globalThis.CSS?.supports?.('selector(:open)') || sourceControl.current?.matches?.('select:open'))
            keepSourceMenu();
          if (!enabled) void refreshInputs.current?.();
        }}
        onBlur={() => setOpenSourceMenu(null)}
        onPointerDown={event => {
          if (event.button === 0) keepSourceMenu();
          // A native select keeps focus after Escape. Only refresh here when
          // opening it again, since the initial focus already requests a scan.
          const field = event.currentTarget;
          if (!macPlayback && !enabled && event.button === 0 && field.ownerDocument.activeElement === field)
            void refreshInputs.current?.();
        }}
        onKeyDown={event => {
          if (event.key === 'Escape') setOpenSourceMenu(null);
          else if (event.key === ' ' || event.key === 'ArrowDown' || event.key === 'ArrowUp') keepSourceMenu();
          if (!macPlayback && !enabled && !event.repeat &&
              (event.key === ' ' || event.key === 'F4' || (event.altKey && event.key === 'ArrowDown')))
            void refreshInputs.current?.();
        }}
        disabled={!hasSourceList || controlsLocked} onChange={event => {
          const id = event.target.value;
          setOpenSourceMenu(null);
          requestChange({ source: id });
        }}>
        <option value="auto" disabled>{t('选择声音来源')}</option>
        {!atCursor && hasSourceList && menuApps.length > 0 && <optgroup label={t('应用声音')}>
          {menuApps.map(item => <option key={item.id} value={item.id}>
            {audioLabel(menuApps, item)}{item.id !== source && Boolean(item.active) && ' · ' + t('播放中')}
          </option>)}
        </optgroup>}
        {!atCursor && hasSourceList && menuOutputs.length > 0 && <optgroup label={t('系统声音')}>
          {menuOutputs.map(item => <option key={item.id} value={item.id}>
            {t('系统声音')} · {audioLabel(menuOutputs, item)}
          </option>)}
        </optgroup>}
        {!video && (sourcesEnabled || (macPlayback && menuMics.length > 0)) && <optgroup label={t('音频输入')}>
          <option value={menuDefault ? 'default:' + menuDefault.id : 'default'} disabled={!menuDefault || menuDefault.unsupported}>
            {t('系统默认输入')}{menuDefault ? ' · ' + audioLabel(menuMics, menuDefault) : ''}
          </option>
          {menuMics.map(item => <option key={item.id} value={'mic:' + item.id} disabled={item.unsupported}>{audioLabel(menuMics, item)}</option>)}
        </optgroup>}
        {!chooseAgain && source !== 'auto' && source !== defaultChoice && !micEntry &&
          <option value={source} disabled>{sourceLabel(source) || t('所选声音来源不可用')}</option>}
      </select></div>}
      {scope && <p id="playback-scope" className="live-metric-note">{scope}</p>}
      {meetingScope && <p id="live-meeting-save" className="live-metric-note">
        {meetingScope}{source !== 'auto' && <> · <bdi dir="ltr">MP3 + SRT</bdi></>}
      </p>}
      {video && captureAvailable && playbackInput && (target || microphone) && <label className="live-playback-record">
        <input id="opencc-record-playback" type="checkbox" checked={showRecording}
          disabled={controlsLocked || Boolean(microphone) || !available}
          onChange={event => {
            if (microphone || session.current || downloadOperation.current || !available) return;
            setRecordPlayback(event.target.checked);
            setError('');
          }} />
        {t('同步录音')} <bdi dir="ltr">MP3 + SRT</bdi>
      </label>}
      {shortcutSupported && atCursor && !enabled && <p className="live-metric-note">
        <button className="secondary" type="button" aria-haspopup="dialog" disabled={controlsLocked}
          onClick={event => openDictation.current?.(event)}>
          {dictation.key ? <>{t('听写快捷键')} <kbd dir="ltr">{dictation.key}</kbd></> : t('设置快捷键')}
        </button>{' '}
        {dictation.unavailable ? t(dictation.unavailable) : dictation.key && <>
          {selected && selectedModel?.hasCachedWeights === false
            ? t('首次按快捷键只准备模型，不开启麦克风。')
            : <>{t(dictation.shortcut.hold ? '按住说话' : '按一次开始，再按一次停止')} · {t(dictation.shortcut.record ? '同步录音' : '不保存录音')}</>}
        </>}
      </p>}
      {atCursor && !enabled && !locked && dictation.key && !dictation.unavailable &&
        available && !startBlocked && !instruction && !error && selectedModel?.hasCachedWeights !== false &&
        <p className="live-metric-note">{t('请将光标放在可编辑的文本框内。')}</p>}
      {showRecording && <RecordingLocation t={t} preferences={liveFolders} busy={controlsLocked || enabled} />}
      {expiring.length > 0 && <p className="live-metric-note" id="live-previous-take" role="status">
        {expiring.map(take => <span key={take.session}>
          {t(scenes[take.scene][0])} · <bdi>{take.finishedAt.toLocaleTimeString()}</bdi>{' '}
        </span>)}
        {t('开始下次录音后，未保存的内容将清除。')}
      </p>}
      <div className="live-models-heading">
        <label htmlFor="opencc-live-source"><AppIcon icon={AudioLines} />{t(multiPicker ? '音源（可多选）' : '音源')}</label>
        <div className="live-toggle">
          {video ? <>
          <span id="opencc-live-switch-label">{t('实时字幕')}</span>
          <button type="button" role="switch" className="live-main-action" aria-labelledby="opencc-live-switch-label" aria-checked={enabled}
            title={enabled ? stopLabel : startLabel}
            aria-describedby={actionDescription}
            disabled={primaryDisabled}
            onClick={() => toggle()}><span aria-hidden="true" /></button>
          </> : meeting || enabled || preparing ?
            <button type="button" className="live-session-action" data-live-action={atCursor ? 'dictation' : 'meeting'}
              data-actions={[startLabel, stopLabel, t('取消')].join('\n')}
              aria-describedby={actionDescription}
              disabled={primaryDisabled}
              onClick={() => void toggle()}>
              {preparing ? t('取消') : enabled ? stopLabel : startLabel}
            </button> : null}
          {status && <span className="live-recognition" data-active={recognizing} aria-hidden="true" />}
          <output id="opencc-live-status" role="status" aria-live="polite" aria-atomic="true">{status && t(status)}</output>
          {microphone?.status === 'active' && microphone.seconds != null &&
            <bdi className="live-duration" role="timer" aria-live="off">{recordingTime(microphone.seconds)}</bdi>}
        </div>
      </div>
      {(meeting || playbackInput) && ((preparing && download.phase !== 'cancelling') ||
        ['starting', 'waiting', 'active'].includes(microphone?.status)) &&
        <CaptionTools t={t} locked={captionLocked} send={captionAction} />}
      {((preparing && download.phase !== 'cancelling') || microphone?.status === 'starting') &&
        <PreparationStatus t={t} operation={downloadOperation.current?.operation ?? session.current}
          phase={download?.phase ?? 'loading'} title={t(status)}
          subject={subject} feedback={feedback} />}
      {closingAudio && !closeRequested && <SaveElapsed t={t} since={stopStarted} />}
      {instruction && <p id="opencc-live-instruction" className="live-instruction" role="status">{instruction.message}
        {instruction.action && <button type="button" className="secondary" disabled={(locked || Boolean(pendingChange)) && !preparing}
          onClick={instruction.run}>{instruction.action}</button>}
      </p>}
    </section>
    {error && !(playbackInput && !available) &&
      !(missingMeetingIds.length && error === '请重新连接或选择声音来源') && <p role="alert">{t(error)}</p>}
    <div className="live-models-and-results" onKeyDown={closeDisclosure}>
      <section className="settings live-processing">
        <h2><AppIcon icon={Settings2} />{t('模型与处理设置')}</h2>
        {modelReadFailed ? <p role="alert" className="live-instruction">
          {t('无法读取字幕模型。')}
          <button type="button" className="secondary" disabled={controlsLocked}
            onClick={() => setModelReadAttempt(attempt => attempt + 1)}>{t('重试')}</button>
        </p> : !models.length ? <p role="status">{t('正在读取模型目录')}</p> : <>
          <div className="fields live-controls">
            <ProcessingFields languageFirst t={t} backends={liveDevices} deviceHint={accelerator === 'metal' ? 'Metal' : 'CUDA'}
              device={device && (device === 'cpu' ? 'cpu' : 'gpu')}
              onDevice={event => requestChange({ device: event.target.value === 'cpu' ? 'cpu' : accelerator })}
              disabled={controlsLocked || !liveDevices.length}
              language={language} onLanguage={event => requestChange({ language: event.target.value })}
              languageDisabled={controlsLocked || !liveLanguages.length}>
              {!liveLanguages.includes(language) && <option value={language} disabled>
                {languageLabel(language)} · {t('此版本暂不支持')}
              </option>}
              {liveLanguages.map(value => <option key={value} value={value}>{languageLabel(value)}</option>)}
            </ProcessingFields>
            <SelectField label={t('识别模型')} value={displayedModel}
              aria-describedby={modelHint ? 'live-model-guidance' : undefined}
              disabled={controlsLocked || !models.length} onChange={event => requestChange({ modelId: event.target.value })}>
              {!displayedModel && <option value="" disabled>{t('选择模型')}</option>}
              {[...modelGroups].map(([hint, items]) => hint
                ? <optgroup key={hint} label={hint}>{items.map(modelOption)}</optgroup>
                : items.map(modelOption))}
            </SelectField>
          </div>
          {modelHint && <p id="live-model-guidance" role="status" className="live-instruction">
            {alternative ? <button type="button" className="secondary" disabled={controlsLocked}
              onClick={event => openSourceSettings.current?.(event)}>
              {modelHint}
            </button> : modelHint}
          </p>}
          <StreamingModelRows device={device} scenario={scenario} language={language} recommendedModel={recommendedModel}
            models={modelChoices} activeModel={displayedModel || null} languageLabel={languageLabel} t={t} />
        </>}
      </section>
      {takes.filter(take => (take.scene === scene || take.recovered) &&
        (!microphone || take.session === savingTake || take.session === microphone.previousSave)).map(savedAudio => {
        const interrupted = ['input', 'gap', 'overrun', 'source', 'space', 'scratch_space', 'duration', 'storage'].includes(savedAudio.issue);
        const savingThisTake = savingTake === savedAudio.session;
        const showInterruption = interrupted && (savedAudio.paired || savingThisTake || savedAudio.timingPending);
        const otherStatus = savedAudio.saved || savedAudio.issue || savedAudio.retry || savingTake === savedAudio.session;
        const savedName = savedAudio.path.split(/[\\/]/).pop();
        const stamp = savedAudio.recovered ? savedAudio.finishedAt.toLocaleString()
          : (microphone || takes.length > 1) && savedAudio.finishedAt.toLocaleTimeString();
        return <section className="live-transcript" key={savedAudio.session}>
          <div className="live-models-heading">
            <h2>{t(savedAudio.timed || savedAudio.timingPending ? '录音和字幕' : '录音')}{stamp && <> · <bdi>{stamp}</bdi></>}</h2>
            {savedAudio.draft && !microphone && <button className="secondary" type="button" disabled={controlsLocked || Boolean(savingTake)}
              aria-label={stamp ? saveLabel(savedAudio) + ' ' + stamp : undefined}
              onClick={() => saveTake(savedAudio)}><AppIcon icon={Save} />{saveLabel(savedAudio)}</button>}
          </div>
          <div className="live-recording-result" role="status">
            <span>{showInterruption && t('录音中断。')}{showInterruption && ' '}
              {t(savingThisTake ? saveStatus
                : savedAudio.subtitlePending ? '录音已保存，字幕未保存。'
                : savedAudio.retry ? (savedAudio.saved ? '另存失败。' : '保存失败。')
                : savedAudio.timingPending ? '正在生成字幕，可先选择保存位置。'
                : savedAudio.recovered && !savedAudio.saved ? (savedAudio.interrupted ? '录音中断。' : '未保存的录音')
                : savedAudio.recovered && savedAudio.interrupted ? '录音中断，已保存部分录音。'
                : savedAudio.recovered && !savedAudio.paired ? '录音已保存，字幕未保存。'
                : savedAudio.draft && !savedAudio.saved ? (interrupted ? '录音中断。' : savedAudio.retryTiming ? '字幕未生成，保存时将重试。' : savedAudio.issue ? '无法继续生成字幕。' : savedAudio.deliveryError ||
                  (!savedAudio.timed ? '未识别到语音，可仅保存录音。' : '开始下次录音后，未保存的内容将清除。'))
                : savedAudio.paired ? '录音和字幕已保存。'
                : savedAudio.issue && savedAudio.issue !== 'recognition' ? '录音中断，已保存部分录音。'
                : savedAudio.issue ? '录音已保存，字幕未保存。' : '录音已保存，未识别到文字。')}</span>
            <div className="live-result-length">{t('录音时长')} <bdi className="live-duration">{recordingTime(savedAudio.duration)}</bdi></div>
            {(savedAudio.saved || !savedAudio.draft) && <>
              <bdi className="live-result-directory">{savedAudio.path.slice(0, -savedName.length)}</bdi>
              <div className="live-result-files">
                <div><AppIcon icon={AudioLines} /><bdi dir="ltr">{savedName}</bdi></div>
                {savedAudio.paired && <div><AppIcon icon={Captions} /><bdi dir="ltr">{savedName.replace(/\.(?:mp3|wav)$/i, '.srt')}</bdi></div>}
              </div>
            </>}
          </div>
          {!closeRequested && (savingThisTake || savedAudio.timingPending) &&
            <SaveElapsed t={t} since={savingThisTake ? saveStarted : savedAudio.timingStarted} />}
          {savedAudio.draft && !savedAudio.saved && !savedAudio.timed && !retainedOnNewRecording(savedAudio, savingTake) &&
            <p className="live-metric-note">{t('开始下次录音后，未保存的内容将清除。')}</p>}
          {savedAudio.deliveryError && otherStatus && <p role="alert">{t(savedAudio.deliveryError)}</p>}
          {savedAudio.retry && savingTake !== savedAudio.session && <p role="alert">{t(savedAudio.nameTaken ? '已有同名文件，请更换文件名。' : '请检查保存位置。')}</p>}
        </section>;
      })}
    </div>
    {confirmation}
    {closeRequested && closeSubject && <dialog ref={closeDialog} className="app-settings-dialog live-change"
      aria-labelledby="live-close-title" onCancel={event => { event.preventDefault(); returnToLive(); }}>
      <p id="live-close-title">{closeRecording ? t(status) : closingDuringSave ? t(saveStatus)
        : closeTake.subtitlePending ? <>
          {t('录音已保存，字幕未保存。')} <bdi>{closeTake.path.split(/[\\/]/).pop()}</bdi>
        </> : <>
        {closeTake.recovered ? <>
          <strong>{t('未保存的录音')}</strong> · <bdi dir="ltr">{closeTake.timed ? 'MP3 + SRT' : 'MP3'}</bdi><br />
          <bdi>{closeTake.finishedAt.toLocaleString()}</bdi> · <bdi>{recordingTime(closeTake.duration)}</bdi><br />
          {closeTake.interrupted && <>{t('录音中断。')} </>}{t('保存这段录音吗？')}
        </> : <>
          {t('保存这段录音吗？')} <bdi>{closeTake.finishedAt.toLocaleTimeString()}</bdi>
          {' · '}<bdi>{recordingTime(closeTake.duration)}</bdi>
        </>}
      </>}</p>
      {!closeRecording && !closingDuringSave && !closeError && !closeTake.retry && !closeTake.subtitlePending && <>
        {closeTake.retryTiming && !savingTake && <p role="alert">{t('字幕未生成，保存时将重试。')}</p>}
        {closeTake.timingPending && !savingTake &&
          <p role="status">{t('正在生成字幕，可先选择保存位置。')}</p>}
        {!savingTake && !closeTake.recovered && !closeTake.timed && !closeTake.timingPending && !closeTake.retryTiming &&
          <p>{closeTake.issue ? t('保存录音') + ' · MP3' : t('未识别到语音，可仅保存录音。')}</p>}
      </>}
      {closingAudio && <SaveElapsed t={t} since={stopStarted} />}
      {!closeRecording && (savingTake || closeTake.timingPending) &&
        <SaveElapsed t={t} since={savingTake ? saveStarted : closeTake.timingStarted} />}
      <button ref={closeBack} type="button" className="secondary" disabled={closeBusy && !closingAudio} onClick={returnToLive}>{t('返回')}</button>
      {!closingDuringSave && (closeRecording
        ? <button type="button" disabled={closeBusy || closingAudio || toggling} onClick={() => resolveClose('stop')}>{stopLabel}</button>
        : <>
          <button type="button" className="secondary" disabled={closeBusy} onClick={() => resolveClose('discard')}>{t(closeTake.subtitlePending ? '关闭' : '放弃本段')}</button>
          <button type="button" disabled={closeBusy} onClick={() => resolveClose('save')}>{saveLabel(closeTake)}</button>
        </>)}
      {!closeRecording && savingTake && !closingDuringSave && <p role="status">{t(saveStatus)}</p>}
      {closeError ? <p role="alert">{t(closeError)}</p> : !closeRecording && closeTake?.retry && !savingTake &&
        <p role="alert">{t('保存失败。')} {t(closeTake.nameTaken ? '已有同名文件，请更换文件名。' : '请检查保存位置。')}</p>}
    </dialog>}
  </OpenCCPage>;
}
