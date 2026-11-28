import assert from 'node:assert/strict';
import {createHostRuntime,stateProbe} from './host-runtime.mjs';
import {documentDigest} from '../document/translate-transaction.mjs';
const media={mode:'file',filePath:'D:/fixture.wav'};let saved=null,ready=true;
let context={currentSubtitleDocumentFilename:null,markIn:0,subtitles:[],speakers:[],
  setSubtitles(rows){context={...context,subtitles:rows};},setSpeakers(rows){context={...context,speakers:rows};},setCurrentSubtitleDocumentFilename(name){context={...context,currentSubtitleDocumentFilename:name};},
  async processTranscriptionResults(t,_settings,path){saved={segments:t.segments,originalSegments:t.originalSegments,speakers:[],metadata:{sourceFilePath:path}};context={...context,currentSubtitleDocumentFilename:'fixture.json',subtitles:t.segments};return 'fixture.json';}};
const panel={async onTranscriptCreated(){},onViewSubtitles(){}};
const host=createHostRuntime({allowLegacyCommit:true,hostRelease:'3.8.0',sessionId:'session',getContext:()=>context,getMedia:()=>media,getPanel:()=>panel,getSourceReady:current=>ready&&current===context,
  invoke:async(_command,args)=>new TextEncoder().encode(JSON.stringify(args.path.endsWith('transcript-index.json')?[{filename:'fixture.json'}]:saved))});
const call=(messageId,action,payload={},operationId)=>host.handle({protocolVersion:1,kind:'request',sessionId:'session',messageId,action,payload,operationId});
assert.deepEqual(stateProbe(context,'3.8.0'),{sourceName:null,markIn:0,sourceField:'absent'});
assert.equal(stateProbe(context,'3.11.0'),null);
const before=await call('s1','snapshot');
const transcript={segments:[{start:0,end:1,text:'hello',words:[{word:'hello',start:0,end:1}]}],originalSegments:[{start:0,end:1,text:'hello'}],language:'en',timeBase:'normalized-input-relative',inputIdentity:{sourceSessionId:'session',clipStartMs:0,normalizedWavPath:media.filePath}};
const result=await call('a1','apply',{target:'new',documentId:before.payload.documentId,documentRevision:before.payload.documentRevision,transcript,resultDigest:await documentDigest(transcript),sourceMediaPath:media.filePath},'apply');
assert.equal(result.status,'ok');assert.equal(result.payload.undoAvailable,true);
const after=await call('s2','snapshot');ready=false;
const unavailable=await call('u1','undo',{documentId:after.payload.documentId,documentRevision:after.payload.documentRevision,targetOperationId:'apply'},'disabled');
assert.equal(unavailable.status,'unsupported');ready=true;
const restored=await call('u2','undo',{documentId:after.payload.documentId,documentRevision:after.payload.documentRevision,targetOperationId:'apply'},'restore');
assert.equal(restored.payload.status,'undone');assert.equal(restored.payload.historyRetained,true);
assert.equal(context.currentSubtitleDocumentFilename,null);assert.deepEqual(context.subtitles,[]);assert(saved);
console.log('3.8 host transaction fixture: guarded apply, disabled when unsettled, and history-preserving restore passed; no host executed.');
