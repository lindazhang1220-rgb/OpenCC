import {findI18nextInstances,readI18nextPresentation} from './host-presentation.mjs';
// Experimental read-only React context discovery. Not connected to a host.
// Inject before React starts; existing DevTools hooks are never replaced.
// React's private Fiber layout is not a stable product API: exact target and
// runtime behavior must be verified before this observer is installed.
import {inspectProvider,resolveSourceDispatch} from './provider-probe.mjs';
const isContext = value => value && typeof value === 'object' &&
  Array.isArray(value.subtitles) && Array.isArray(value.speakers) &&
  (value.currentSubtitleDocumentFilename === null || typeof value.currentSubtitleDocumentFilename === 'string') &&
  ['processTranscriptionResults','updateSubtitles','setSubtitles','setSpeakers','flushPendingSubtitleSave']
    .every(key => typeof value[key] === 'function');
const isMediaProps = value => value && typeof value === 'object' &&
  (value.audioInputMode==='file' || value.audioInputMode==='timeline') &&
  (value.selectedFile===null || typeof value.selectedFile==='string') &&
  (value.timelineInfo===null || typeof value.timelineInfo==='object') &&
  ['onSelectedFileChange','onStart','onCancel','onStartNewTranscription'].every(k=>typeof value[k]==='function');
const isPanelProps = value => value && typeof value==='object' &&
  typeof value.onViewSubtitles==='function' && typeof value.onTranscriptCreated==='function' &&
  typeof value.isSubtitleViewerOpen==='boolean';
const isSelectionProps=value=>value&&typeof value==='object'&&
  (value.selectedIndex===null||Number.isInteger(value.selectedIndex))&&
  ['onSelectedIndexChange','onJumpToTime'].every(key=>typeof value[key]==='function')&&
  typeof value.itemClassName==='string'&&typeof value.searchQuery==='string'&&
  typeof value.searchCaseSensitive==='boolean'&&typeof value.searchWholeWord==='boolean';
const isSelectionContentProps=value=>value&&typeof value==='object'&&
  Number.isInteger(value.subtitlesLength)&&value.subtitlesLength>=0&&
  (value.selectedIndex===null||Number.isInteger(value.selectedIndex))&&
  ['onSelectedIndexChange','onJumpToTime'].every(key=>typeof value[key]==='function')&&
  typeof value.searchQuery==='string'&&typeof value.searchCaseSensitive==='boolean'&&typeof value.searchWholeWord==='boolean';

export function installContextObserver(target, onContext, {maxFibers=50000,onMedia=()=>{},onPanel=()=>{},onProbe=()=>{},hostRelease='3.11.0'}={}) {
  if (!target || typeof onContext !== 'function' || !Number.isInteger(maxFibers) || maxFibers < 1)
    throw new TypeError('invalid observer arguments');
  if(typeof onMedia!=='function'||typeof onPanel!=='function'||typeof onProbe!=='function')throw new TypeError('invalid observer callback');
  if ('__REACT_DEVTOOLS_GLOBAL_HOOK__' in target) throw new Error('existing React DevTools hook');
  let localeBinding=null;
  let nextId=1, active=true,binding=null,observedProvider=null,selectionBinding=null,mediaBinding=null,mediaTransition=null;
  const projectState=value=>value?[value.subtitles,value.speakers,value.currentSubtitleDocumentFilename,value.currentSubtitleDocumentSourceName,value.markIn]:null;
  const renderers=new Map(),providerOwners=new WeakMap();
  const report = value => { try { onContext(value); } catch { /* preserve host rendering */ } };
  let publishedMedia=null;
  const reportMedia = value => {
    // A source-neutral React commit must not masquerade as a media change.
    // Actual mode/path/timeline/integration changes still get a new identity.
    const keys=['mode','filePath','timelineId','timelineName','integration'];
    if(value&&publishedMedia&&keys.every(key=>Object.is(value[key],publishedMedia[key])))value=publishedMedia;
    publishedMedia=value;
    try { onMedia(value); } catch { /* preserve host rendering */ }
    return value;
  };
  const reportPanel = value => { try { onPanel(value); } catch { /* preserve host rendering */ } };
  const reportProbe = value => { try { onProbe(value); } catch { /* preserve host rendering */ } };
  const hook = {
    supportsFiber:true, isDisabled:false, renderers,
    inject(renderer) { const id=nextId++; renderers.set(id,renderer); return id; },
    onCommitFiberUnmount() {},
    onCommitFiberRoot(id, root) {
      if (!active) return;
      const version=renderers.get(id)?.version;
      if (typeof version !== 'string' || !/^18\./.test(version) || !root?.current) { localeBinding=null;binding=null;observedProvider=null;reportProbe(null);reportMedia(null);reportPanel(null);report(null); return; }
      selectionBinding=null;mediaBinding=null;
      const localeMatches=new Map(),cachedLocale=localeBinding;
      const pending=[root.current], seen=new Set(), matches=new Set(), mediaMatches=new Set(), panelMatches=new Set(), selectionMatches=new Map(), providers=[];
      while (pending.length) {
        const fiber=pending.pop();
        if (!fiber || typeof fiber !== 'object' || seen.has(fiber)) continue;
        seen.add(fiber);
        if (seen.size>maxFibers) { binding=null;observedProvider=null;reportProbe(null);reportMedia(null);reportPanel(null);report(null); return; }
        if(!cachedLocale||fiber===cachedLocale.fiber||fiber===cachedLocale.fiber.alternate){for(const instance of findI18nextInstances(fiber,hostRelease))localeMatches.set(instance,{instance,fiber});}
        const value=fiber.memoizedProps?.value;
        if (isContext(value)){matches.add(value);if(fiber.tag===10)providers.push(fiber);}
        if (isMediaProps(fiber.memoizedProps)) {mediaMatches.add(fiber.memoizedProps);mediaBinding={props:fiber.memoizedProps,fiber};}
        if (isPanelProps(fiber.memoizedProps)) panelMatches.add(fiber.memoizedProps);
        if ((isSelectionProps(fiber.memoizedProps)||isSelectionContentProps(fiber.memoizedProps))&&(hostRelease==='3.8.0'||typeof fiber.memoizedProps.onMatchCountChange==='function')) selectionMatches.set(fiber.memoizedProps,fiber);
        if (fiber.sibling) pending.push(fiber.sibling);
        if (fiber.child) pending.push(fiber.child);
      }
      localeBinding=localeMatches.size===1?[...localeMatches.values()][0]:null;
      const media=mediaMatches.size===1?[...mediaMatches][0]:null;
      // The official content wrapper and its list share one public selection
      // callback. Accept that single control, including the empty-list wrapper.
      if(selectionMatches.size){const controls=[...selectionMatches].map(([props,fiber])=>({props,fiber})),first=controls[0].props;
        if(controls.every(({props})=>props.onSelectedIndexChange===first.onSelectedIndexChange&&props.selectedIndex===first.selectedIndex))selectionBinding={props:first,controls};}
      if(matches.size===1&&providers.length===1){const matched=[...matches][0],p=inspectProvider(providers[0],matched,{hostRelease});p.checks.rendererVersion=version==='18.3.1';p.eligible=p.eligible&&p.checks.rendererVersion;const provider=providers[0],owner=providerOwners.get(provider)??(provider.alternate?providerOwners.get(provider.alternate):null)??{};providerOwners.set(provider,owner);if(provider.alternate)providerOwners.set(provider.alternate,owner);observedProvider={provider,context:matched,version,owner};binding=p.eligible?observedProvider:null;reportProbe({...p,contextCount:matches.size,providerCount:providers.length,reactVersion:version});}
      else {binding=null;observedProvider=null;reportProbe({schema:'OpenCC.AutoSubsProviderProbe/1',eligible:false,contextCount:matches.size,providerCount:providers.length,reactVersion:version});}
      const previousMedia=publishedMedia;
      const actualMedia=reportMedia(media?{mode:media.audioInputMode,filePath:media.selectedFile,
        timelineId:media.timelineInfo?.timelineId??null,timelineName:media.timelineInfo?.name??null,
        integration:media.selectedIntegration??null}:null);
      if(mediaMatches.size!==1)mediaBinding=null;
      const currentProject=projectState(observedProvider?.context);
      if(actualMedia!==previousMedia)mediaTransition={media:actualMedia,project:currentProject,committed:false};
      else if(mediaTransition?.media===actualMedia&&currentProject&&mediaTransition.project&&currentProject.some((value,index)=>!Object.is(value,mediaTransition.project[index])))mediaTransition.committed=true;
      reportPanel(panelMatches.size===1?[...panelMatches][0]:null);
      report(matches.size===1 ? [...matches][0] : null);
    },
  };
  Object.defineProperty(target,'__REACT_DEVTOOLS_GLOBAL_HOOK__',{value:hook,configurable:true,writable:true});
  function selectionControl(expected){
    if(!active||!observedProvider||observedProvider.version!=='18.3.1'||observedProvider.context!==expected||!selectionBinding)return null;
    for(const item of selectionBinding.controls){
      if(item.fiber.memoizedProps!==item.props||('subtitlesLength' in item.props&&item.props.subtitlesLength!==expected.subtitles.length))return null;
      let fiber=item.fiber,owned=false;
      for(let i=0;fiber&&i<100;i++,fiber=fiber.return){if(fiber.lanes!==0)return null;if(fiber===observedProvider.provider)owned=true;}
      if(!owned)return null;
    }
    return selectionBinding.props;
  }
  function mediaControl(expected){
    if(!active||!observedProvider||observedProvider.version!=='18.3.1'||observedProvider.context!==expected||!mediaBinding||mediaBinding.props.isProcessing!==false)return null;
    if(mediaBinding.fiber.memoizedProps!==mediaBinding.props)return null;
    let owned=false;for(let fiber=mediaBinding.fiber,i=0;fiber&&i<100;i++,fiber=fiber.return){if(fiber.lanes!==0)return null;if(fiber===observedProvider.provider)owned=true;}
    if(!owned)return null;
    return {selectFile:mediaBinding.props.onSelectedFileChange,selectMode:mediaBinding.props.onAudioInputModeChange,
      projectCommitted:mediaTransition?.media===publishedMedia&&mediaTransition?.committed===true};
  }
  return { presentation(){return active?readI18nextPresentation(localeBinding?.instance,hostRelease):readI18nextPresentation(null);}, sourceOwner(expected){return active&&observedProvider?.context===expected?observedProvider.owner:null;},mediaControl,
    sourceDispatch(expected,allowMissingMarkIn=false) {if(hostRelease==='3.8.0'||!active||!observedProvider||observedProvider.context!==expected)return null;return resolveSourceDispatch(observedProvider.provider,expected,observedProvider.version,allowMissingMarkIn);},
    selectionDispatch(expected){return selectionControl(expected)?.onSelectedIndexChange??null;},
    selection(expected){
      const control=selectionControl(expected);if(!control)return {supported:false,indices:[]};
      const selected=control.selectedIndex;
      if(selected===null)return {supported:true,indices:[]};
      return Number.isInteger(selected)&&selected>=0&&selected<expected.subtitles.length?{supported:true,indices:[selected]}:{supported:false,indices:[]};
    },
    sourceReady(expected,allowMissingMarkIn=false) {if(!active||!observedProvider||observedProvider.context!==expected||observedProvider.version!=='18.3.1')return false;return inspectProvider(observedProvider.provider,expected,{allowMissingMarkIn,hostRelease}).eligible;},
    dispose() { active=false;localeBinding=null;binding=null;observedProvider=null;selectionBinding=null;if (target.__REACT_DEVTOOLS_GLOBAL_HOOK__===hook) delete target.__REACT_DEVTOOLS_GLOBAL_HOOK__; } };
}
