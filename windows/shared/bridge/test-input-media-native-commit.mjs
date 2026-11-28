import assert from'node:assert/strict';import{createRequire}from'node:module';
import{installContextObserver}from'./context-observer.mjs';import{createHostRuntime}from'./host-runtime.mjs';
const require=createRequire(import.meta.url);let context=null,media=null;
const observer=installContextObserver(globalThis,value=>context=value,{onMedia:value=>media=value});
const React=require('react'),Renderer=require(process.env.OPENCC_RENDERER),{act}=Renderer,Context=React.createContext(null);
let selections=0,starts=0,projectCommits=0;const noop=()=>{};
function View(_props){return React.createElement('div');}
function NativeMedia(){
 const project=React.useContext(Context),[file,setFile]=React.useState(null),[mode,setMode]=React.useState('file');
 React.useEffect(()=>{if(file){const id=setTimeout(()=>{project.setSubtitles([]);project.setSpeakers([]);projectCommits++;},0);return()=>clearTimeout(id);}},[file]);
 return React.createElement(View,{audioInputMode:mode,selectedFile:file,timelineInfo:null,selectedIntegration:'standalone',isProcessing:false,onAudioInputModeChange:setMode,onSelectedFileChange:path=>{selections++;setFile(path);},onStart:()=>starts++,onCancel:noop,onStartNewTranscription:noop});
}
function Provider(){
 const[subtitles,setSubtitles]=React.useState([]),[speakers,setSpeakers]=React.useState([]),[markIn]=React.useState(0),[currentSubtitleDocumentFilename,setCurrentSubtitleDocumentFilename]=React.useState(null),[currentSubtitleDocumentSourceName]=React.useState(null),timer=React.useRef(null),pending=React.useRef(null);
 const value={subtitles,speakers,markIn,currentSubtitleDocumentFilename,currentSubtitleDocumentSourceName,setCurrentSubtitleDocumentFilename,setSubtitles,setSpeakers,updateSubtitles:noop,processTranscriptionResults:noop,flushPendingSubtitleSave:async()=>{assert.equal(timer.current,null);assert.equal(pending.current,null);}};
 return React.createElement(Context.Provider,{value},React.createElement(NativeMedia));
}
let tree;await act(async()=>{tree=Renderer.create(React.createElement(Provider));});
const host=createHostRuntime({sessionId:'session',getContext:()=>context,getMedia:()=>media,getPanel:()=>({onViewSubtitles:noop,onTranscriptCreated:noop}),getMediaControl:value=>observer.mediaControl(value),getSourceOwner:value=>observer.sourceOwner(value),getSourceReady:(value,allow)=>observer.sourceReady(value,allow),invoke:async()=>{throw Error('Empty project does not read or write stored files');}});
let seq=0;const send=(action,payload={},operationId)=>host.handle({protocolVersion:1,kind:'request',sessionId:'session',messageId:'native-input-'+(++seq),action,payload,operationId});
const before=(await send('snapshot')).payload;assert.equal(before.visible.media.filePath,null);
const operation='1234567890abcdef1234567890abcdef',request={path:'D:/picked-by-shared-dialog.wav',documentId:before.documentId,documentRevision:before.documentRevision};
const pending=send('select-input-media',request,operation);
await act(async()=>{await new Promise(resolve=>setTimeout(resolve,80));});
const ready=await pending;assert.equal(ready.status,'ok');assert.equal(ready.payload.schema,'OpenCC.AutoSubs.InputMediaReady/1');assert.equal(ready.payload.ready,true,JSON.stringify(ready));assert.equal(ready.payload.nativeProjectCommitted,true);assert(projectCommits>0);assert.equal(selections,1);assert.equal(starts,0);assert.equal(ready.payload.snapshot.visible.media.filePath,request.path);assert.equal(ready.payload.projectKind,'empty');
const query=await send('query-input-media',{targetOperationId:operation,sourceSessionId:'session',documentId:before.documentId,documentRevision:before.documentRevision},'abcdef1234567890abcdef1234567890');assert.equal(query.payload.receipt.operationId,operation);assert.equal(query.payload.status,'ready');assert.equal(selections,1);
assert.equal((await send('select-input-media',{...request,path:'D:/different.wav'},operation)).status,'conflict');assert.equal(selections,1);
await act(async()=>tree.unmount());observer.dispose();
console.log(JSON.stringify({status:'PASS',nativeReactCallbackCalls:selections,actualProjectCommitsObserved:projectCommits,queryDoesNotReselect:true,changedOriginalRequestRejected:true,modelStarts:starts,actualAppRuns:0,boundary:'existing React production renderer with the native callback/project-state contract; actual product acceptance remains QA'}));
