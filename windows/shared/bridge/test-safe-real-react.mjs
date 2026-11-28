import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {installContextObserver} from './context-observer.mjs';
import {createHostRuntime} from './host-runtime.mjs';
import {documentDigest} from '../document/translate-transaction.mjs';
const require=createRequire(import.meta.url);let context=null;
const observer=installContextObserver(globalThis,v=>{context=v});
const React=require('react'),Renderer=require('../vendor/react-test-renderer'),{act}=Renderer,Ctx=React.createContext(null);
let history=[],saved=null,commits=0;
function Provider(){
  const [subtitles,setSubtitles]=React.useState([]),[speakers,setSpeakers]=React.useState([]),[markIn]=React.useState(0),[currentSubtitleDocumentFilename,setCurrentSubtitleDocumentFilename]=React.useState(null),[currentSubtitleDocumentSourceName]=React.useState(null);
  const timer=React.useRef(null),pending=React.useRef(null);
  const value={subtitles,speakers,markIn,currentSubtitleDocumentFilename,currentSubtitleDocumentSourceName,setSubtitles,setSpeakers,setCurrentSubtitleDocumentFilename,
    processTranscriptionResults:async()=>{throw Error('legacy path')},flushPendingSubtitleSave:async()=>{},
    updateSubtitles:async(rows,filename)=>{commits++;setSubtitles(rows);history=[{filename}];}};
  return React.createElement(Ctx.Provider,{value},React.createElement('div',null,'fixture'));
}
let rendered;await act(async()=>{rendered=Renderer.create(React.createElement(Provider))});assert(observer.sourceReady(context,false));
let enter,release;const entered=new Promise(r=>{enter=r}),gate=new Promise(r=>{release=r});
const media={mode:'file',filePath:'D:/fixture.wav'},panel={async onTranscriptCreated(){},onViewSubtitles(){}};
const host=createHostRuntime({sessionId:'s',getContext:()=>context,getMedia:()=>media,getPanel:()=>panel,getSourceReady:(c,allow)=>observer.sourceReady(c,allow),getSourceDispatch:c=>observer.sourceDispatch(c),
  invoke:async(cmd,args,options)=>{if(cmd==='plugin:fs|mkdir')return;if(cmd==='plugin:fs|write_text_file'){enter();await gate;saved=JSON.parse(new TextDecoder().decode(args));return;}if(cmd==='plugin:fs|read_text_file')return new TextEncoder().encode(JSON.stringify(args.path.endsWith('transcript-index.json')?history:saved));throw Error('unexpected');}});
const call=(id,action,payload={},operationId)=>host.handle({protocolVersion:1,kind:'request',sessionId:'s',messageId:id,action,payload,operationId});
const before=(await call('s','snapshot')).payload;assert.equal(before.capabilities.safeAutoApply,true);
const row={start:0,end:1,text:'result'},transcript={segments:[row],originalSegments:[row],speakers:[],language:'en',timeBase:'normalized-input-relative',inputIdentity:{sourceSessionId:'s',clipStartMs:0,normalizedWavPath:media.filePath}};
const payload={target:'new',documentId:before.documentId,documentRevision:before.documentRevision,sourceMediaPath:media.filePath,transcript,resultDigest:await documentDigest(transcript)};
const applying=call('apply','apply',payload,'op');await entered;
await act(async()=>{context.setSubtitles([{start:2,end:3,text:'user edit'}])});
release();const reply=await applying;
assert.equal(reply.status,'unknown');assert.equal(commits,0);assert.equal(context.subtitles[0].text,'user edit');assert(saved);
await act(async()=>rendered.unmount());
history=[];saved=null;commits=0;await act(async()=>{rendered=Renderer.create(React.createElement(Provider))});
const safeHost=createHostRuntime({sessionId:'s',getContext:()=>context,getMedia:()=>media,getPanel:()=>panel,getSourceReady:(c,allow)=>observer.sourceReady(c,allow),getSourceDispatch:c=>observer.sourceDispatch(c),
  invoke:async(cmd,args)=>{if(cmd==='plugin:fs|mkdir')return;if(cmd==='plugin:fs|write_text_file'){saved=JSON.parse(new TextDecoder().decode(args));return;}if(cmd==='plugin:fs|read_text_file')return new TextEncoder().encode(JSON.stringify(args.path.endsWith('transcript-index.json')?history:saved));throw Error('unexpected');}});
const safeCall=(id,action,payload={},operationId)=>safeHost.handle({protocolVersion:1,kind:'request',sessionId:'s',messageId:id,action,payload,operationId});
const safeBefore=(await safeCall('s','snapshot')).payload;
const safePayload={...payload,documentId:safeBefore.documentId,documentRevision:safeBefore.documentRevision};
const success=safeCall('apply','apply',safePayload,'op');
await act(async()=>{await new Promise(r=>setTimeout(r,100))});
const successReply=await success;assert.equal(successReply.status,'ok');assert.equal(commits,1);assert.equal(context.subtitles[0].text,'result');assert.equal(history.length,1);
await act(async()=>rendered.unmount());observer.dispose();
console.log('PASS: real React 18 guarded commit and delayed edit preservation, no host/model.');
