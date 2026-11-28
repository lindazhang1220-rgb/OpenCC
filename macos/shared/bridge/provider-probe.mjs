// Read-only inspection of the exact v3.11 SubtitleDocumentProvider source layout.
// No dispatch is called or returned by this diagnostic function.
export function inspectProvider(provider,context,{allowMissingMarkIn=false,hostRelease='3.11.0'}={}){
  try{
    if(!['3.8.0','3.9.0','3.10.0','3.10.1','3.11.0'].includes(hostRelease))return {schema:'OpenCC.AutoSubsProviderProbe/1',eligible:false,checks:{unsupportedHostRelease:false}};
    const legacy=hostRelease==='3.8.0';
    const component=provider?.return;const hooks=[];let h=component?.memoizedState;
    for(let i=0;i<7;i++){hooks.push(h);h=h?.next;}
    const [subtitles,speakers,markIn,filename]=hooks;
    const sourceName=legacy?null:hooks[4],saveTimer=hooks[legacy?4:5],pendingSave=hooks[legacy?5:6];
    const states=hooks.slice(0,legacy?4:5),queues=states.map(x=>x?.queue);
    const source=context?.currentSubtitleDocumentSourceName,mark=context?.markIn;
    const checks={
      providerShape:provider?.tag===10&&component?.tag===0&&component?.child===provider,
      stateQueues:queues.every(q=>q&&typeof q.dispatch==='function'&&typeof q.lastRenderedReducer==='function'),
      reducerIdentity:!!queues[0]?.lastRenderedReducer&&queues.every(q=>q?.lastRenderedReducer===queues[0].lastRenderedReducer),
      distinctDispatch:new Set(queues.map(q=>q?.dispatch)).size===states.length,
      exposedDispatch:subtitles?.queue?.dispatch===context?.setSubtitles&&speakers?.queue?.dispatch===context?.setSpeakers&&filename?.queue?.dispatch===context?.setCurrentSubtitleDocumentFilename,
      stateValues:Object.is(subtitles?.memoizedState,context?.subtitles)&&Object.is(speakers?.memoizedState,context?.speakers)&&Object.is(markIn?.memoizedState,mark)&&Object.is(filename?.memoizedState,context?.currentSubtitleDocumentFilename)&&(legacy?!Object.prototype.hasOwnProperty.call(context,'currentSubtitleDocumentSourceName'):Object.is(sourceName?.memoizedState,source)),
      sourceTypes:(legacy?source===undefined:(source===null||typeof source==='string'))&&((allowMissingMarkIn&&mark===undefined)||(typeof mark==='number'&&Number.isFinite(mark))),
      settledQueues:states.every(x=>x?.queue?.pending==null&&x?.baseQueue==null&&Object.is(x?.queue?.lastRenderedState,x?.memoizedState)),
      followingRefs:saveTimer?.queue==null&&pendingSave?.queue==null&&!!saveTimer?.memoizedState&&!!pendingSave?.memoizedState&&'current' in saveTimer.memoizedState&&'current' in pendingSave.memoizedState,
      pendingWritesClear:saveTimer?.memoizedState?.current==null&&pendingSave?.memoizedState?.current==null,
      noPendingLanes:component?.lanes===0&&provider?.lanes===0,
    };
    return {schema:'OpenCC.AutoSubsProviderProbe/1',eligible:Object.values(checks).every(Boolean),checks,
      contextSourceName:source===null||typeof source==='string'?source:null,
      hookSourceName:sourceName?.memoizedState===null||typeof sourceName?.memoizedState==='string'?sourceName.memoizedState:null,
      contextMarkIn:typeof mark==='number'&&Number.isFinite(mark)?mark:null,
      hookMarkIn:typeof markIn?.memoizedState==='number'&&Number.isFinite(markIn.memoizedState)?markIn.memoizedState:null};
  }catch{return {schema:'OpenCC.AutoSubsProviderProbe/1',eligible:false,checks:{inspectionFailed:true}};}
}

// Internal only. Returns a dispatch solely after every fixed-source identity
// check succeeds again on the current committed Fiber; never writes a hook.
export function resolveSourceDispatch(provider,context,version,allowMissingMarkIn=false){
  if(version!=='18.3.1'||!inspectProvider(provider,context,{allowMissingMarkIn}).eligible)return null;
  let hook=provider.return.memoizedState;for(let i=0;i<4;i++)hook=hook.next;
  return typeof hook?.queue?.dispatch==='function'?hook.queue.dispatch:null;
}
