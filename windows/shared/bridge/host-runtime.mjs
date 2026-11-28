import {createInputMediaRuntime} from './input-media.mjs';
import {createNativeMediaChoices} from './native-media-choice.mjs';
import {documentDigest,prepareNewTranscript,prepareTranslatedDocument} from '../document/translate-transaction.mjs';
import {validatePreparedBinding} from '../document/align-clip-transcript.mjs';
import {prepareHostDocument} from './safe-document.mjs';

const clone=value=>JSON.parse(JSON.stringify(value));
const response=(sessionId,messageId,status,payload={})=>({protocolVersion:1,kind:'response',sessionId,messageId,status,payload});
const wait=ms=>new Promise(resolve=>setTimeout(resolve,ms));
export function stateProbe(context,hostRelease='3.11.0'){
  const source=context?.currentSubtitleDocumentSourceName,mark=context?.markIn;
  if(hostRelease==='3.8.0'&&context&&!Object.prototype.hasOwnProperty.call(context,'currentSubtitleDocumentSourceName')&&typeof mark==='number'&&Number.isFinite(mark))return {sourceName:null,markIn:mark,sourceField:'absent'};
  if(!(source===null||typeof source==='string')||typeof mark!=='number'||!Number.isFinite(mark))return null;
  return {sourceName:source,markIn:mark};
}
function cueMatches(actual,expected){
  if(!(actual && expected && Number(actual.start)===Number(expected.start) && Number(actual.end)===Number(expected.end) &&
    actual.text===expected.text.trim() && (actual.speaker_id??null)===(expected.speaker_id??null)))return false;
  if(Array.isArray(expected.words)&&expected.words.length){
    return Array.isArray(actual.words)&&actual.words.length===expected.words.length&&expected.words.every((word,i)=>
      word.word===actual.words[i]?.word&&Number(word.start)===Number(actual.words[i]?.start)&&Number(word.end)===Number(actual.words[i]?.end));
  }
  return true;
}
function savedMatches(document,transcript,media){
  return document && document.metadata?.sourceFilePath===media.filePath &&
    JSON.stringify(document.speakers??[])===JSON.stringify(transcript.speakers??[]) &&
    Array.isArray(document.segments)&&Array.isArray(document.originalSegments)&&
    document.segments.length===transcript.segments.length&&document.originalSegments.length===transcript.originalSegments.length&&
    document.segments.every((cue,i)=>cueMatches(cue,transcript.segments[i]))&&
    document.originalSegments.every((cue,i)=>cueMatches(cue,transcript.originalSegments[i]));
}

// Independent saved results preserve the original history. Selected translation
// keeps every unselected row; guarded restore never deletes either history item.
export function createHostRuntime({sessionId,getContext,getPresentation=()=>null,getMedia,getPanel,invoke,getMediaControl=()=>null,getSelection=()=>({supported:false,indices:[]}),getSelectionDispatch=null,getSourceDispatch=()=>null,getSourceOwner=context=>context,getSourceReady=(context)=>typeof getSourceDispatch(context)==='function',hostRelease='3.11.0',allowLegacyCommit=false}){
  const operations=new Map(),inflight=new Set(),undos=new Map(),messages=new Set();
  function selectionFor(context){
    try{const value=getSelection(context),indices=value?.indices;
      if(value?.supported===true&&Array.isArray(indices)&&indices.every(i=>Number.isInteger(i)&&i>=0&&i<context.subtitles.length)&&new Set(indices).size===indices.length)return {supported:true,indices:[...indices]};
    }catch{}return {supported:false,indices:[]};
  }
  function editorReset(context){
    if(typeof getSelectionDispatch==='function'){
      const dispatch=getSelectionDispatch(context);return typeof dispatch==='function'?dispatch:null;
    }
    // Non-UI consumers have no inline editor; an explicit selected row still
    // requires its original callback before a document switch is safe.
    return selectionFor(context).indices.length?null:()=>{};
  }
  function editorClosed(context){
    const selected=selectionFor(context);
    return typeof getSelectionDispatch==='function'?selected.supported&&selected.indices.length===0:selected.indices.length===0;
  }
  function visibleState(context,media){
    const documentId=context.currentSubtitleDocumentFilename??`empty:${sessionId}`;
    return clone({documentId,filename:context.currentSubtitleDocumentFilename,subtitles:context.subtitles,speakers:context.speakers,media:media??null,hostState:stateProbe(context,hostRelease),
      translationGuard:{sourceName:context.currentSubtitleDocumentSourceName,markIn:context.markIn===undefined?{missing:true}:{value:context.markIn}}});
  }
  async function readJson(path){const raw=await invoke('plugin:fs|read_text_file',{path,options:{baseDir:15}});const bytes=raw instanceof ArrayBuffer?new Uint8Array(raw):Uint8Array.from(raw);return JSON.parse(new TextDecoder().decode(bytes));}
  async function historyHas(filename){const rows=await readJson('Transcripts/transcript-index.json');return Array.isArray(rows)&&rows.filter(row=>row?.filename===filename).length===1;}
  async function readVerifiedTextSource(context,visible){
    const filename=visible.filename;
    if(typeof filename!=='string'||filename.length>255||!/^[^\\/:<>"|?*\x00-\x1f]+\.json$/i.test(filename))return null;
    try{
      const [stored,indexed]=await Promise.all([readJson('Transcripts/'+filename),historyHas(filename)]);
      if(!indexed||stored?.filename!==filename||(stored.metadata?.sourceType??stored.sourceType)!=='standalone')return null;
      if(await documentDigest(stored.segments)!==await documentDigest(visible.subtitles)||
         await documentDigest(stored.speakers??[])!==await documentDigest(visible.speakers??[]))return null;
      const ids=visible.subtitles.map(cue=>cue?.id);
      if(ids.some(id=>!(typeof id==='string'&&id.trim().length&&id.length<=128||Number.isSafeInteger(id)&&id>=0))||new Set(ids.map(String)).size!==ids.length)return null;
      const markIn=stored.mark_in,markOut=stored.mark_out;
      if(markIn===undefined?context.markIn!==undefined&&context.markIn!==0:!Number.isFinite(markIn)||markIn<0||context.markIn!==markIn)return null;
      if(markOut!==undefined&&(!Number.isFinite(markOut)||markOut<(markIn??0)))return null;
      const sourceFilePath=stored.metadata?.sourceFilePath??stored.sourceFilePath;
      if(sourceFilePath!==undefined&&(typeof sourceFilePath!=='string'||!/^(?:[a-z]:[\\/]|\\\\)/i.test(sourceFilePath)||/[\x00-\x1f]/.test(sourceFilePath)))return null;
      const sourceFileName=stored.metadata?.sourceFileName??stored.sourceFileName;
      if(sourceFileName!==undefined&&(typeof sourceFileName!=='string'||/[\\/\x00-\x1f]/.test(sourceFileName)))return null;
      return {filename,digest:await documentDigest(stored),markIn,markOut,sourceFilePath,sourceFileName,
        sourceName:context.currentSubtitleDocumentSourceName,
        displayName:typeof stored.metadata?.displayName==='string'?stored.metadata.displayName.trim():''};
    }catch{return null;}
  }
  async function snapshot(){
    let context=getContext(),media=getMedia(),panel=getPanel();
    if(!context)throw new Error('host context unavailable');
    const sourceOwner=getSourceOwner(context);
    const documentId=context.currentSubtitleDocumentFilename??`empty:${sessionId}`;
    const visible=visibleState(context,media);
    // Standalone text-only documents use their own identity. A 3.11.0
    // request with an attached file still follows its existing media route.
    const textRoute=!allowLegacyCommit&&(hostRelease==='3.10.1'||(hostRelease==='3.11.0'&&!media?.filePath));
    const textSource=textRoute&&context.subtitles.length>0&&panel&&getSourceReady(context,true)
      ? await readVerifiedTextSource(context,visible) : null;
    const documentRevision=await documentDigest(textSource?{visible,textSourceDigest:textSource.digest}:visible);
    const latestContext=getContext(),latestPanel=getPanel();
    if(!latestContext||getSourceOwner(latestContext)!==sourceOwner||getMedia()!==media||JSON.stringify(visibleState(latestContext,media))!==JSON.stringify(visible))throw new Error('host context changed');
    context=latestContext;panel=latestPanel;
    // The host's asynchronous save can overwrite edits made while it waits.
    // Do not claim either mutation path until its final commit is protected.
    const translate=textRoute?(!!textSource&&!!panel&&getSourceReady(context,true)&&typeof context.updateSubtitles==='function'):
      !!context.currentSubtitleDocumentFilename&&context.subtitles.length>0&&media?.mode==='file'&&!!media.filePath&&!!panel&&(allowLegacyCommit?typeof context.processTranscriptionResults==='function':(context.markIn===0||context.markIn===undefined)&&getSourceReady(context,true)&&typeof context.updateSubtitles==='function');
    const createNew=!!panel&&media?.mode==='file'&&!!media.filePath&&context.currentSubtitleDocumentFilename===null&&context.subtitles.length===0&&(allowLegacyCommit||(context.speakers.length===0&&context.markIn===0&&getSourceReady(context,false)&&typeof context.updateSubtitles==='function'));
    const createNewDocument=!allowLegacyCommit&&!!panel&&media?.mode==='file'&&!!media.filePath&&typeof context.currentSubtitleDocumentFilename==='string'&&!!context.currentSubtitleDocumentFilename&&context.markIn===0&&getSourceReady(context,false)&&typeof context.updateSubtitles==='function';
    const selected=selectionFor(context),undo=!allowLegacyCommit&&[...operations.values()].some(item=>item.after?.documentId===documentId&&item.after.documentRevision===documentRevision&&item.reply?.payload?.undoAvailable===true);
    return {sourceSessionId:sessionId,documentId,documentRevision,visible,presentation:getPresentation(),selectedIndices:selected.indices,...(textSource?{textSourceDigest:textSource.digest}:{}),capabilities:{createNew,createNewDocument,safeAutoApply:!allowLegacyCommit&&createNew,safeAutoTranslate:!allowLegacyCommit&&translate,diarization:createNew||createNewDocument,translate,translateSelected:translate&&selected.supported,translationScopes:translate?['all',...(selected.supported?['selected']:[])]:[],replace:false,undo}};
  }
  async function translate(request){
    if(!allowLegacyCommit)return translateSafe(request);
    const p=request.payload??{},operation=request.operationId;
    if(typeof operation!=='string'||!operation||operations.size>=128)return {status:'failed',payload:{error:'invalid operation identity'}};
    const fingerprint=await documentDigest(p);
    if(operations.has(operation))return operations.get(operation).fingerprint===fingerprint?operations.get(operation).reply:{status:'conflict',payload:{error:'operation identity reused'}};
    const context=getContext(),media=getMedia(),panel=getPanel();
    const current=await snapshot();
    if(!current.capabilities.translate||p.scope!=='all'||p.documentId!==current.documentId||p.documentRevision!==current.documentRevision||!Array.isArray(p.changes)||p.changes.length!==current.visible.subtitles.length||await documentDigest(p.changes)!==p.resultDigest)return {status:'conflict',payload:{error:'document, scope, changes or digest mismatch'}};
    if(typeof current.documentId!=='string'||current.documentId.includes('/')||current.documentId.includes('\\'))return {status:'unsupported',payload:{error:'document name is invalid'}};
    const saved=await readJson(`Transcripts/${current.documentId}`);
    if(!await historyHas(current.documentId)||await documentDigest(saved.segments)!==await documentDigest(current.visible.subtitles))return {status:'conflict',payload:{error:'saved document differs'}};
    const beforeSaved=await documentDigest(saved);
    const allowMissingMarkIn=context.markIn===undefined&&!Object.prototype.hasOwnProperty.call(saved,'mark_in');
    let translated;
    try{translated=prepareTranslatedDocument({segments:current.visible.subtitles,speakers:current.visible.speakers},p.changes,p.targetLanguage);}catch{return {status:'conflict',payload:{error:'source cue or target language changed'}};}
    const guard=await snapshot();
    if(guard.documentRevision!==current.documentRevision||guard.documentId!==current.documentId||getContext()!==context||getMedia()!==media||getPanel()!==panel||!getSourceReady(context,allowMissingMarkIn)||await documentDigest(await readJson(`Transcripts/${current.documentId}`))!==beforeSaved)return {status:'conflict',payload:{error:'document changed before apply'}};
    if(getContext()!==context||getMedia()!==media||getPanel()!==panel||!getSourceReady(context,allowMissingMarkIn))return {status:'conflict',payload:{error:'document changed before apply'}};
    const uncertain={status:'unknown',payload:{operationId:operation,error:'new translation document requires verification'}};operations.set(operation,{fingerprint,reply:uncertain});
    try{
      // The original host owns creation and storage of the new history item;
      // the source document is never rewritten by this translation path.
      const filename=await context.processTranscriptionResults(translated,{audioInputMode:'file'},media.filePath,'standalone');
      if(typeof filename!=='string'||!filename.endsWith('.json')||/[\\/:]/.test(filename)||filename===current.documentId)return uncertain;
      const file=await readJson(`Transcripts/${filename}`);
      if(!savedMatches(file,translated,media)||file.language!==p.targetLanguage||!await historyHas(filename)||!await historyHas(current.documentId)||await documentDigest(await readJson(`Transcripts/${current.documentId}`))!==beforeSaved)return uncertain;
      await panel.onTranscriptCreated();panel.onViewSubtitles();
      for(let i=0;i<60;i++){
        try{const after=await snapshot();if(after.documentId===filename&&after.visible.subtitles.length===translated.segments.length&&after.visible.subtitles.every((cue,n)=>cueMatches(cue,translated.segments[n]))&&JSON.stringify(after.visible.speakers??[])===JSON.stringify(translated.speakers)){
          const final=await snapshot();if(final.documentId!==after.documentId||final.documentRevision!==after.documentRevision||await documentDigest(await readJson(`Transcripts/${current.documentId}`))!==beforeSaved)continue;
          const reply={status:'ok',payload:{operationId:operation,status:'applied',displayed:true,persisted:true,undoAvailable:false,wordTiming:'interpolated',sourceDocumentId:current.documentId,newDocumentId:filename}};operations.set(operation,{fingerprint,reply});return reply;
        }}catch{}await wait(50);
      }
    }catch{return uncertain;}
    return uncertain;
  }
  async function apply(request){
    if(!allowLegacyCommit)return applySafe(request);
    const p=request.payload??{},operation=request.operationId;
    if(typeof operation!=='string'||!operation||operations.size>=128)return {status:'failed',payload:{error:'invalid operation identity'}};
    const fingerprint=await documentDigest(p);
    if(operations.has(operation))return operations.get(operation).fingerprint===fingerprint?operations.get(operation).reply:{status:'conflict',payload:{error:'operation identity reused'}};
    const context=getContext(),media=getMedia(),panel=getPanel();
    if(!context||!media||!panel)return {status:'unsupported',payload:{error:'host context unavailable'}};
    let current;
    try{current=await snapshot();}catch{return {status:'conflict',payload:{error:'host context changed'}};}
    if(p.documentId!==current.documentId||p.documentRevision!==current.documentRevision||getContext()!==context||getMedia()!==media||getPanel()!==panel)
      return {status:'conflict',payload:{error:'host document changed'}};
    if(p.target!=='new'||context.currentSubtitleDocumentFilename!==null||context.subtitles.length!==0||media.mode!=='file'||!media.filePath)
      return {status:'unsupported',payload:{error:'only empty file-mode generation is ready'}};
    const transcript=prepareNewTranscript(p.transcript);
    if(await documentDigest(p.transcript)!==p.resultDigest || p.sourceMediaPath!==media.filePath)
      return {status:'conflict',payload:{error:'worker result identity or time base differs'}};
    if(p.preparedAudio){try{validatePreparedBinding(transcript,p.preparedAudio,sessionId,media.filePath,'source-media-absolute');}catch{return {status:'conflict',payload:{error:'prepared media identity differs'}};}}
    else if(transcript.timeBase!=='normalized-input-relative'||transcript.inputIdentity?.sourceSessionId!==sessionId||transcript.inputIdentity?.clipStartMs!==0||transcript.inputIdentity?.normalizedWavPath!==media.filePath)return {status:'conflict',payload:{error:'worker audio source differs'}};
    if(getContext()!==context||getMedia()!==media||getPanel()!==panel)return {status:'conflict',payload:{error:'host context changed'}};
    const unknown={status:'unknown',payload:{error:'application status requires verification'}};
    operations.set(operation,{fingerprint,reply:unknown});
    try{
      const filename=await context.processTranscriptionResults(transcript,{audioInputMode:'file'},media.filePath,'standalone');
      if(typeof filename!=='string'||!filename.endsWith('.json')||/[\\/:]/.test(filename))return unknown;
      const saved=await readJson(`Transcripts/${filename}`);
      const persisted=savedMatches(saved,transcript,media);
      await panel.onTranscriptCreated();panel.onViewSubtitles();
      let displayed=false,afterState=null;
      for(let i=0;i<60;i++){
        const latest=getContext();
        if(latest?.currentSubtitleDocumentFilename===filename&&JSON.stringify(latest.speakers??[])===JSON.stringify(transcript.speakers??[])&&latest.subtitles.length===transcript.segments.length&&
           latest.subtitles.every((cue,index)=>cueMatches(cue,transcript.segments[index]))){displayed=true;afterState=stateProbe(latest,hostRelease);break;}
        await wait(50);
      }
      const stateProbeEvidence={before:current.visible.hostState,after:afterState};
      let after=null,canRestore=false,savedDigest=null;
      if(persisted&&displayed&&current.visible.hostState&&afterState&&current.visible.hostState.markIn===0&&afterState.markIn===0&&current.visible.speakers.length===0){
        try{
          if(!Array.isArray(saved.segments)||!Array.isArray(saved.speakers))throw new Error('saved state incomplete');
          savedDigest=await documentDigest(saved);const expectedSegments=await documentDigest(saved.segments),expectedSpeakers=await documentDigest(saved.speakers),expectedMedia=await documentDigest(current.visible.media);
          if(!(await historyHas(filename)))throw new Error('history entry unavailable');after=await snapshot();const latest=getContext(),latestMedia=getMedia(),latestPanel=getPanel();
          const actualSegments=await documentDigest(after.visible.subtitles),actualSpeakers=await documentDigest(after.visible.speakers),actualMedia=await documentDigest(after.visible.media);
          canRestore=getContext()===latest&&getMedia()===latestMedia&&getPanel()===latestPanel&&after.documentId===filename&&after.visible.hostState?.markIn===0&&
            after.visible.hostState?.sourceName===afterState.sourceName&&actualSegments===expectedSegments&&actualSpeakers===expectedSpeakers&&actualMedia===expectedMedia&&
            (hostRelease==='3.8.0'?after.visible.hostState?.sourceField==='absent'&&getSourceReady(latest,false):typeof getSourceDispatch(latest)==='function')&&typeof latest?.setCurrentSubtitleDocumentFilename==='function'&&typeof latest?.setSubtitles==='function'&&typeof latest?.setSpeakers==='function';
        }catch{after=null;}
      }
      const info={filename,displayed,persisted,undoAvailable:canRestore,stateProbe:stateProbeEvidence,operationId:operation,
        afterRevision:canRestore?after.documentRevision:null,afterDocumentId:canRestore?after.documentId:null};
      const reply={status:persisted&&displayed?'ok':'unknown',payload:info};
      operations.set(operation,{fingerprint,reply,before:canRestore?current:null,after:canRestore?after:null,savedDigest:canRestore?savedDigest:null});return reply;
    }catch{return unknown;}
  }
  async function applySafe(request){
    const p=request.payload??{},operation=request.operationId;
    if(typeof operation!=='string'||!operation||operations.size>=128)return {status:'failed',payload:{error:'invalid operation identity'}};
    const fingerprint=await documentDigest(p);
    if(operations.has(operation))return operations.get(operation).fingerprint===fingerprint?operations.get(operation).reply:{status:'conflict',payload:{error:'operation identity reused'}};
    const context=getContext(),media=getMedia(),panel=getPanel();let before;
    try{before=await snapshot();}catch{return {status:'conflict',payload:{error:'host context changed'}};}
    const independent=p.target==='new-document';
    if(!(p.target==='new'&&before.capabilities.createNew||independent&&before.capabilities.createNewDocument)||p.documentId!==before.documentId||p.documentRevision!==before.documentRevision||p.sourceMediaPath!==media?.filePath)return {status:'conflict',payload:{error:'host document or safe target changed'}};
    let originalDigest=null;
    if(independent){
      if(before.documentId.includes('/')||before.documentId.includes('\\'))return {status:'unsupported',payload:{error:'source document name is invalid'}};
      try{
        const original=await readJson(`Transcripts/${before.documentId}`);
        if(!await historyHas(before.documentId)||await documentDigest(original.segments)!==await documentDigest(before.visible.subtitles)||await documentDigest(original.speakers??[])!==await documentDigest(before.visible.speakers??[]))return {status:'conflict',payload:{error:'save current edits before creating a new document'}};
        originalDigest=await documentDigest(original);
      }catch{return {status:'conflict',payload:{error:'original document cannot be verified'}};}
    }
    const transcript=prepareNewTranscript(p.transcript);
    if(await documentDigest(p.transcript)!==p.resultDigest)return {status:'conflict',payload:{error:'result digest differs'}};
    if(p.preparedAudio){try{validatePreparedBinding(transcript,p.preparedAudio,sessionId,media.filePath,'source-media-absolute');}catch{return {status:'conflict',payload:{error:'prepared media identity differs'}};}}
    else if(transcript.timeBase!=='normalized-input-relative'||transcript.inputIdentity?.sourceSessionId!==sessionId||transcript.inputIdentity?.clipStartMs!==0||transcript.inputIdentity?.normalizedWavPath!==media.filePath)return {status:'conflict',payload:{error:'worker audio source differs'}};
    return commitDocument({transcript,media,context,panel,before,operation,fingerprint,independent,originalDigest,allowMissingMarkIn:false});
  }
  async function translateSafe(request){
    const p=request.payload??{},operation=request.operationId;
    if(typeof operation!=='string'||!operation||operations.size>=128)return {status:'failed',payload:{error:'invalid operation identity'}};
    const fingerprint=await documentDigest(p);
    if(operations.has(operation))return operations.get(operation).fingerprint===fingerprint?operations.get(operation).reply:{status:'conflict',payload:{error:'operation identity reused'}};
    const context=getContext(),media=getMedia(),panel=getPanel();let before;
    try{before=await snapshot();}catch{return {status:'conflict',payload:{error:'host context changed'}};}
    const selected=p.scope==='selected';
    const expected=selected?before.selectedIndices:before.visible.subtitles.map((_,i)=>i);
    if(!before.capabilities.translate||!before.capabilities.translationScopes.includes(p.scope)||!expected.length||(selected&&JSON.stringify(p.selectedIndices)!==JSON.stringify(expected))||p.documentId!==before.documentId||p.documentRevision!==before.documentRevision||!Array.isArray(p.changes)||p.changes.length!==expected.length||new Set(p.changes.map(c=>c?.index)).size!==expected.length||p.changes.some(c=>!expected.includes(c?.index))||await documentDigest(p.changes)!==p.resultDigest)return {status:'conflict',payload:{error:'document, scope, changes or digest mismatch'}};
    if(typeof before.documentId!=='string'||before.documentId.includes('/')||before.documentId.includes('\\'))return {status:'unsupported',payload:{error:'source document name is invalid'}};
    let originalDigest,allowMissingMarkIn=false,textSource=null;
    try{
      if(before.textSourceDigest){
        textSource=await readVerifiedTextSource(context,before.visible);
        if(!textSource||textSource.digest!==before.textSourceDigest)return {status:'conflict',payload:{error:'saved source subtitle document changed'}};
      }
      const original=await readJson(`Transcripts/${before.documentId}`);
      allowMissingMarkIn=context.markIn===undefined&&!Object.prototype.hasOwnProperty.call(original,'mark_in');
      if(!getSourceReady(context,allowMissingMarkIn)||!await historyHas(before.documentId)||await documentDigest(original.segments)!==await documentDigest(before.visible.subtitles)||await documentDigest(original.speakers??[])!==await documentDigest(before.visible.speakers??[]))return {status:'conflict',payload:{error:'save current edits before translating'}};
      originalDigest=await documentDigest(original);
      if(textSource&&originalDigest!==textSource.digest)return {status:'conflict',payload:{error:'original subtitle document changed'}};
    }catch{return {status:'conflict',payload:{error:'original document cannot be verified'}};}
    let transcript;try{transcript=prepareTranslatedDocument({segments:before.visible.subtitles,speakers:before.visible.speakers},p.changes,p.targetLanguage,selected?expected:null);}catch{return {status:'conflict',payload:{error:'translation source differs'}};}
    return commitDocument({transcript,media,context,panel,before,operation,fingerprint,independent:true,originalDigest,allowMissingMarkIn,selectionGuard:selected?expected:null,textSource});
  }
  async function commitDocument({transcript,media,context,panel,before,operation,fingerprint,independent,originalDigest,allowMissingMarkIn,selectionGuard=null,textSource=null}){
    // Provider ownership and exact protected data survive source-neutral React renders.
    // Rebind only within the same Fiber/alternate owner; pending edits still reject.
    const sourceOwner=getSourceOwner(context);
    function refreshCommitBindings(){
      const latest=getContext(),latestPanel=getPanel();
      if(!latest||getSourceOwner(latest)!==sourceOwner||getMedia()!==media||!latestPanel||!getSourceReady(latest,allowMissingMarkIn)||JSON.stringify(visibleState(latest,media))!==JSON.stringify(before.visible))return false;
      context=latest;panel=latestPanel;return true;
    }
    async function prepareNativeViewer(){
      if(typeof getSelectionDispatch!=='function'||panel?.isSubtitleViewerOpen!==false)return true;
      if(typeof panel.onViewSubtitles!=='function')return false;
      stage('open-native-viewer');
      await panel.onViewSubtitles();
      // Opening the original viewer mounts its original selection callback.
      // Wait without writing, then recheck every protected source invariant.
      for(let i=0;i<40;i++){
        const latest=getContext(),latestPanel=getPanel();
        if(!latest||getSourceOwner(latest)!==sourceOwner||getMedia()!==media||JSON.stringify(visibleState(latest,media))!==JSON.stringify(before.visible)){stage('source-changed-while-opening-viewer');return false;}
        if(latestPanel?.isSubtitleViewerOpen===true&&getSourceReady(latest,allowMissingMarkIn)){
          context=latest;panel=latestPanel;
          if(editorReset(context)){stage('native-viewer-ready');return true;}
        }
        await wait(25);
      }
      stage('native-viewer-controls-unavailable');return false;
    }
    const preserve=selectionGuard?before.visible.subtitles.map((_,i)=>i).filter(i=>!selectionGuard.includes(i)):[];
    const document=prepareHostDocument(transcript,media,operation,sessionId,new Date(),allowMissingMarkIn?null:0,preserve,textSource),filename=document.filename;
    const expectedTextResult=textSource?await documentDigest([document.segments,document.originalSegments,document.speakers]):null;
    const savedResultMatches=async saved=>textSource?
      saved?.filename===filename&&saved.language===document.language&&saved.openccParentDocumentId===textSource.filename&&
      saved.metadata?.sourceType==='standalone'&&saved.metadata.sourceFilePath===textSource.sourceFilePath&&
      saved.metadata.sourceFileName===textSource.sourceFileName&&saved.mark_in===textSource.markIn&&saved.mark_out===textSource.markOut&&
      await documentDigest([saved.segments,saved.originalSegments,saved.speakers])===expectedTextResult
      : savedMatches(saved,transcript,media);
    const uncertain={status:'unknown',payload:{operationId:operation,error:'saved result requires verification',resultFilename:filename,stateProbe:{before:before.visible.hostState?{sourceName:before.visible.hostState.sourceName,markIn:before.visible.hostState.markIn}:null,after:null},verificationStage:'prepare-result-file'}};
    const stage=value=>{uncertain.payload.verificationStage=value;uncertain.payload.error=`saved result requires verification; stage=${value}`;};
    stage('prepare-result-file');
    operations.set(operation,{fingerprint,reply:uncertain});
    try{
      await invoke('plugin:fs|mkdir',{path:'Transcripts',options:{baseDir:15,recursive:true}});
      await invoke('plugin:fs|write_text_file',new TextEncoder().encode(JSON.stringify(document,null,2)),{headers:{path:encodeURIComponent(`Transcripts/${filename}`),options:JSON.stringify({baseDir:15,createNew:true})}});
      stage('saved-file-content');
      const saved=await readJson(`Transcripts/${filename}`);if(!await savedResultMatches(saved))return uncertain;
      stage('source-revision-and-bindings');
      const current=await snapshot();
      if(current.documentId!==before.documentId||current.documentRevision!==before.documentRevision||!refreshCommitBindings()||(selectionGuard&&(!current.capabilities.translateSelected||JSON.stringify(current.selectedIndices)!==JSON.stringify(selectionGuard))))return uncertain;
      if(!await prepareNativeViewer())return uncertain;
      if(independent){try{if(!await historyHas(before.documentId)||await documentDigest(await readJson(`Transcripts/${before.documentId}`))!==originalDigest)return uncertain;}catch{return uncertain;}}
      stage('final-protected-source-and-selection');
      // Recheck after the last asynchronous original-file validation.
      if(!refreshCommitBindings())return uncertain;
      if(selectionGuard){const selected=selectionFor(context);if(!selected.supported||JSON.stringify(selected.indices)!==JSON.stringify(selectionGuard))return uncertain;}
      stage('native-source-dispatch');
      const sourceDispatch=hostRelease==='3.8.0'?null:getSourceDispatch(context,allowMissingMarkIn);
      if(hostRelease!=='3.8.0'&&typeof sourceDispatch!=='function')return uncertain;
      stage('native-selection-dispatch');
      const clearSelection=editorReset(context);if(!clearSelection)return uncertain;
      stage('native-public-save-api');
      if(typeof context.setCurrentSubtitleDocumentFilename!=='function'||typeof context.setSpeakers!=='function'||typeof context.updateSubtitles!=='function'||typeof context.flushPendingSubtitleSave!=='function')return uncertain;
      // No await from the final identity/pending-update guard through all
      // original React dispatches. The host's own update path registers history.
      // A retained selected index leaves the host contentEditable showing its
      // old draft. End that editor through the host's public selection callback.
      stage('native-host-save');
      clearSelection(null);
      context.setCurrentSubtitleDocumentFilename(filename);
      if(sourceDispatch)sourceDispatch(textSource?textSource.sourceName:document.sourceFileName);
      context.setSpeakers(document.speakers);
      // A completed result is a single explicit save, not incremental typing.
      // Use the host's public flush to execute the same queued write now,
      // then retain all disk/history/display/source-conflict verification.
      await context.updateSubtitles(document.segments,filename);
      await context.flushPendingSubtitleSave();
      stage('refresh-result-view');
      try{await panel.onTranscriptCreated();if(getPanel()?.isSubtitleViewerOpen===false)getPanel().onViewSubtitles();}catch{return uncertain;}
      stage('confirm-display-and-save');
      let displayed=false,persisted=false,afterSnapshot=null;
      for(let i=0;i<80;i++){
        try{
          const after=await snapshot();
          displayed=editorClosed(getContext())&&after.documentId===filename&&after.visible.subtitles.length===document.segments.length&&(textSource?await documentDigest(after.visible.subtitles)===await documentDigest(document.segments):after.visible.subtitles.every((cue,n)=>cueMatches(cue,document.segments[n])));
          persisted=await historyHas(filename)&&await savedResultMatches(await readJson(`Transcripts/${filename}`));
          if(independent)persisted=persisted&&await historyHas(before.documentId)&&await documentDigest(await readJson(`Transcripts/${before.documentId}`))===originalDigest;
          if(displayed&&persisted&&getSourceReady(getContext(),allowMissingMarkIn)){afterSnapshot=after;break;}
        }catch{}await wait(50);
      }
      if(displayed&&persisted&&afterSnapshot){
        const savedDigest=await documentDigest(await readJson(`Transcripts/${filename}`));
        stage('final-result-revision');
        const final=await snapshot();
        if(final.documentId!==afterSnapshot.documentId||final.documentRevision!==afterSnapshot.documentRevision||!getSourceReady(getContext(),allowMissingMarkIn)||!editorClosed(getContext()))return uncertain;
        const undoAvailable=['setSubtitles','setSpeakers','setCurrentSubtitleDocumentFilename'].every(key=>typeof getContext()?.[key]==='function')&&JSON.stringify(final.visible.translationGuard.markIn)===JSON.stringify(before.visible.translationGuard.markIn);
        const reply={status:'ok',payload:{operationId:operation,status:'applied',displayed:true,persisted:true,undoAvailable,afterDocumentId:final.documentId,afterRevision:final.documentRevision,newDocumentId:filename,...(independent?{sourceDocumentId:before.documentId}:{})}};
        operations.set(operation,{fingerprint,reply,before,after:final,savedDigest,originalDigest,independent,allowMissingMarkIn});return reply;
      }
      return uncertain;
    }catch{return uncertain;}
  }
  async function undo(request){
    if(!allowLegacyCommit)return undoSafe(request);
    const p=request.payload??{},id=request.operationId,target=p.targetOperationId;
    if(typeof id!=='string'||!id||typeof target!=='string'||!target||undos.size>=128)return {status:'failed',payload:{error:'invalid undo identity'}};
    const fingerprint=await documentDigest(p);
    if(undos.has(id))return undos.get(id).fingerprint===fingerprint?undos.get(id).reply:{status:'conflict',payload:{error:'undo identity reused'}};
    const item=operations.get(target);if(!item?.before||!item?.after)return {status:'unsupported',payload:{error:'editor restore is not available'}};
    try{if(!(await historyHas(item.after.documentId))||await documentDigest(await readJson(`Transcripts/${item.after.documentId}`))!==item.savedDigest)
      return {status:'conflict',payload:{error:'history document changed'}};}catch{return {status:'unknown',payload:{error:'history verification unavailable'}};}
    const context=getContext(),media=getMedia(),panel=getPanel();let current;
    try{current=await snapshot();}catch{return {status:'conflict',payload:{error:'host context changed'}};}
    if(p.documentId!==item.after.documentId||p.documentRevision!==item.after.documentRevision||current.documentId!==item.after.documentId||
       current.documentRevision!==item.after.documentRevision||getContext()!==context||getMedia()!==media||getPanel()!==panel)
      return {status:'conflict',payload:{error:'host document changed'}};
    if(typeof context?.setSubtitles!=='function'||typeof context?.setSpeakers!=='function'||typeof context?.setCurrentSubtitleDocumentFilename!=='function')
      return {status:'unsupported',payload:{error:'host setters unavailable'}};
    const dispatch=getSourceDispatch(context);
    if(hostRelease==='3.8.0'){
      if(current.visible.hostState?.sourceField!=='absent'||item.before.visible.hostState?.sourceField!=='absent'||!getSourceReady(context,false))return {status:'unsupported',payload:{error:'original 3.8 state unavailable'}};
    }else if(typeof dispatch!=='function')return {status:'unsupported',payload:{error:'original source-name dispatch unavailable'}};
    const uncertain={status:'unknown',payload:{operationId:id,error:'restore status requires verification'}};undos.set(id,{fingerprint,reply:uncertain});
    // No await between the final revision/identity checks and these four
    // original React dispatches; the history document and index are untouched.
    try{context.setSubtitles([]);context.setSpeakers([]);context.setCurrentSubtitleDocumentFilename(null);if(hostRelease!=='3.8.0')dispatch(item.before.visible.hostState.sourceName);}catch{return uncertain;}
    for(let i=0;i<60;i++){
      try{const restored=await snapshot();if(restored.documentId===item.before.documentId&&restored.documentRevision===item.before.documentRevision&&
          await historyHas(item.after.documentId)&&await documentDigest(await readJson(`Transcripts/${item.after.documentId}`))===item.savedDigest){
        const final=await snapshot();if(final.documentId!==item.before.documentId||final.documentRevision!==item.before.documentRevision)continue;
        const reply={status:'unknown',payload:{operationId:id,status:'undone',displayed:true,persisted:false,historyRetained:true}};
        undos.set(id,{fingerprint,reply});return reply;
      }}catch{}await wait(50);
    }
    return uncertain;
  }
  async function undoSafe(request){
    const p=request.payload??{},id=request.operationId,target=p.targetOperationId;
    if(typeof id!=='string'||!id||typeof target!=='string'||!target||undos.size>=128)return {status:'failed',payload:{error:'invalid undo identity'}};
    const fingerprint=await documentDigest(p);
    if(undos.has(id))return undos.get(id).fingerprint===fingerprint?undos.get(id).reply:{status:'conflict',payload:{error:'undo identity reused'}};
    const item=operations.get(target);
    if(!item?.reply?.payload?.undoAvailable||!item.before||!item.after)return {status:'unsupported',payload:{error:'original document restore is unavailable'}};
    const context=getContext(),media=getMedia(),panel=getPanel();let current;
    try{
      current=await snapshot();
      if(p.documentId!==item.after.documentId||p.documentRevision!==item.after.documentRevision||current.documentId!==item.after.documentId||current.documentRevision!==item.after.documentRevision)return {status:'conflict',payload:{error:'result document changed'}};
      if(!await historyHas(item.after.documentId)||await documentDigest(await readJson(`Transcripts/${item.after.documentId}`))!==item.savedDigest)return {status:'conflict',payload:{error:'result history changed'}};
      if(item.independent&&(!await historyHas(item.before.documentId)||await documentDigest(await readJson(`Transcripts/${item.before.documentId}`))!==item.originalDigest))return {status:'conflict',payload:{error:'original history changed'}};
    }catch{return {status:'unknown',payload:{error:'history verification unavailable'}};}
    if(getContext()!==context||getMedia()!==media||getPanel()!==panel||!getSourceReady(context,item.allowMissingMarkIn)||JSON.stringify(visibleState(context,media))!==JSON.stringify(current.visible)||JSON.stringify(current.visible.translationGuard.markIn)!==JSON.stringify(item.before.visible.translationGuard.markIn))return {status:'conflict',payload:{error:'document changed before restore'}};
    const dispatch=hostRelease==='3.8.0'?null:getSourceDispatch(context,item.allowMissingMarkIn);
    if((hostRelease!=='3.8.0'&&typeof dispatch!=='function')||['setSubtitles','setSpeakers','setCurrentSubtitleDocumentFilename'].some(key=>typeof context[key]!=='function'))return {status:'unsupported',payload:{error:'original host state is unavailable'}};
    const clearSelection=editorReset(context);if(!clearSelection)return {status:'unsupported',payload:{error:'original editor selection is unavailable'}};
    const uncertain={status:'unknown',payload:{operationId:id,error:'restore status requires verification'}};undos.set(id,{fingerprint,reply:uncertain});
    try{
      // Original React dispatches, with no await or disk write between the final
      // guard and restoring the original editor. Both history files are retained.
      clearSelection(null);
      context.setSubtitles(clone(item.before.visible.subtitles));context.setSpeakers(clone(item.before.visible.speakers));
      context.setCurrentSubtitleDocumentFilename(item.before.visible.filename);
      if(dispatch)dispatch(item.before.visible.translationGuard.sourceName);
    }catch{return uncertain;}
    for(let i=0;i<60;i++){
      try{const after=await snapshot();if(after.documentId===item.before.documentId&&after.documentRevision===item.before.documentRevision&&await historyHas(item.after.documentId)&&await documentDigest(await readJson(`Transcripts/${item.after.documentId}`))===item.savedDigest&&(!item.independent||await documentDigest(await readJson(`Transcripts/${item.before.documentId}`))===item.originalDigest)){
        const final=await snapshot();if(final.documentId!==after.documentId||final.documentRevision!==after.documentRevision||!getSourceReady(getContext(),item.allowMissingMarkIn)||!editorClosed(getContext()))return uncertain;
        const reply={status:'ok',payload:{operationId:id,status:'undone',displayed:true,persisted:false,historyRetained:true,restoredDocumentId:item.before.documentId}};undos.set(id,{fingerprint,reply});return reply;
      }}catch{}await wait(50);
    }return uncertain;
  }
  const nativeChoices=createNativeMediaChoices({sessionId,snapshot,getContext,getSourceOwner,invoke});
  const inputMedia=createInputMediaRuntime({sessionId,snapshot,getContext,getMedia,getSourceOwner,getMediaControl,getSourceReady,documentDigest,readJson,nativeChoiceMatches:nativeChoices.matches});
  return {async handle(request){
    const id=request?.messageId;
    if(request?.protocolVersion!==1||request?.kind!=='request'||request?.sessionId!==sessionId||typeof id!=='string'||!id)
      return response(sessionId,typeof id==='string'?id:'', 'failed',{error:'invalid request identity'});
    if(messages.has(id)||messages.size>=10000)return response(sessionId,id,'failed',{error:'duplicate or excessive message identity'});
    messages.add(id);
    try{
      if(request.action==='snapshot')return response(sessionId,id,'ok',await snapshot());
      if(request.action==='begin-native-media-choice'||request.action==='query-native-media-choice'){const result=await(request.action==='begin-native-media-choice'?nativeChoices.begin(request):nativeChoices.query(request));return response(sessionId,id,result.status,result.payload);}
      if(request.action==='select-input-media'||request.action==='query-input-media'){const result=await (request.action==='select-input-media'?inputMedia.select(request):inputMedia.query(request));return response(sessionId,id,result.status,result.payload);}
      if(request.action==='query-apply'){
        const target=request.payload?.targetOperationId;
        if(typeof target!=='string'||!target)return response(sessionId,id,'failed',{error:'invalid operation identity'});
        if(request.payload?.sourceSessionId!==sessionId)return response(sessionId,id,'ok',{state:'unknown'});
        if(inflight.has(target))return response(sessionId,id,'ok',{state:'in_progress'});
        const item=operations.get(target);
        // Absence can mean a different session or lost ledger, so it is not proof of non-application.
        if(!item)return response(sessionId,id,'ok',{state:'unknown'});
        if(item.notApplied)return response(sessionId,id,'ok',{state:'not_found',reply:item.reply});
        if(item.reply?.status==='ok'&&item.reply?.payload?.displayed===true)return response(sessionId,id,'ok',{state:'applied',reply:item.reply});
        // Same-session read-only cached evidence never authorizes replay.
        return response(sessionId,id,'ok',{state:'unknown',reply:item.reply});
      }
      if(request.action==='apply'){
        const operation=request.operationId;
        if(typeof operation!=='string'||!operation)return response(sessionId,id,'failed',{error:'invalid operation identity'});
        if(inflight.has(operation))return response(sessionId,id,'unknown',{error:'operation in progress'});
        inflight.add(operation);
        try{
          const previous=operations.get(operation);
          if(previous?.notApplied){
            if(previous.fingerprint!==await documentDigest(request.payload??{}))return response(sessionId,id,'conflict',{error:'operation identity reused'});
            operations.delete(operation);
          }
          const result=request.payload?.target==='translate'?await translate(request):await apply(request);
          if(!operations.has(operation)&&operations.size<128&&['conflict','unsupported','failed'].includes(result.status)){
            operations.set(operation,{fingerprint:await documentDigest(request.payload??{}),reply:result,notApplied:true});
          }
          return response(sessionId,id,result.status,result.payload);
        }finally{inflight.delete(operation);}
      }
      if(request.action==='undo'){
        const operation=request.operationId;
        if(typeof operation!=='string'||!operation)return response(sessionId,id,'failed',{error:'invalid undo identity'});
        if(inflight.has(operation))return response(sessionId,id,'unknown',{error:'operation in progress'});
        inflight.add(operation);try{const result=await undo(request);return response(sessionId,id,result.status,result.payload);}finally{inflight.delete(operation);}
      }
      return response(sessionId,id,'unsupported',{error:'host operation is not available'});
    }catch(error){return response(sessionId,id,'failed',{error:String(error?.message??error)});}
  }};
}
