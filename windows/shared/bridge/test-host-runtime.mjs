import assert from 'node:assert/strict';
import {createHostRuntime,stateProbe} from './host-runtime.mjs';
import {documentDigest} from '../document/translate-transaction.mjs';
let saved=null,applies=0,opens=0;
assert.equal(stateProbe({}),null);assert.equal(stateProbe({currentSubtitleDocumentSourceName:null,markIn:undefined}),null);assert.deepEqual(stateProbe({currentSubtitleDocumentSourceName:null,markIn:0}),{sourceName:null,markIn:0});
const media={mode:'file',filePath:'D:/fixture.wav'};
let context={currentSubtitleDocumentFilename:null,currentSubtitleDocumentSourceName:null,markIn:0,subtitles:[],speakers:[],async processTranscriptionResults(transcript,_settings,path){
  applies++;saved={segments:transcript.segments,originalSegments:transcript.originalSegments,metadata:{sourceFilePath:path}};
  context={...context,currentSubtitleDocumentFilename:'fixture.json',currentSubtitleDocumentSourceName:'fixture.wav',subtitles:transcript.segments};return 'fixture.json';
}};
const panel={async onTranscriptCreated(){},onViewSubtitles(){opens++;}};
const host=createHostRuntime({allowLegacyCommit:true,sessionId:'session',getContext:()=>context,getMedia:()=>media,getPanel:()=>panel,
  invoke:async(command,args)=>{assert.equal(command,'plugin:fs|read_text_file');assert.equal(args.path,'Transcripts/fixture.json');return new TextEncoder().encode(JSON.stringify(saved));}});
const call=(messageId,action,payload={},operationId)=>host.handle({protocolVersion:1,kind:'request',sessionId:'session',messageId,action,payload,operationId});
const snap=await call('1','snapshot');assert.equal(snap.status,'ok');assert.equal(snap.payload.visible.subtitles.length,0);
const transcript={segments:[{start:0,end:1,text:'hello',words:[{word:'hello',start:0,end:1}]}],originalSegments:[{start:0,end:1,text:'hello'}],language:'en',timeBase:'normalized-input-relative',inputIdentity:{sourceSessionId:'session',clipStartMs:0,normalizedWavPath:media.filePath}};
const payload={target:'new',documentId:snap.payload.documentId,documentRevision:snap.payload.documentRevision,transcript,resultDigest:await documentDigest(transcript),sourceMediaPath:media.filePath};
const bad=await call('2','apply',{...payload,resultDigest:'wrong'},'bad');assert.equal(bad.status,'conflict');assert.equal(applies,0);
const applied=await call('3','apply',payload,'op');assert.equal(applied.status,'ok');assert.equal(applied.payload.persisted,true);assert.equal(applied.payload.displayed,true);assert.equal(applied.payload.undoAvailable,false);assert.deepEqual(applied.payload.stateProbe,{before:{sourceName:null,markIn:0},after:{sourceName:'fixture.wav',markIn:0}});assert.equal(applies,1);assert.equal(opens,1);
const replay=await call('4','apply',payload,'op');assert.equal(replay.status,'ok');assert.equal(applies,1);
assert.equal((await call('4','snapshot')).status,'failed');
assert.equal((await call('5','undo',{targetOperationId:'op'},'undo')).status,'unsupported');
assert.equal((await host.handle({protocolVersion:1,kind:'request',sessionId:'wrong',messageId:'6',action:'snapshot'})).status,'failed');
// Narrow editor restoration is enabled only when metadata can remain unchanged.
let c={currentSubtitleDocumentFilename:null,currentSubtitleDocumentSourceName:null,markIn:0,subtitles:[],speakers:[],
  setSubtitles(rows){c={...c,subtitles:rows}},setSpeakers(rows){c={...c,speakers:rows}},setCurrentSubtitleDocumentFilename(name){c={...c,currentSubtitleDocumentFilename:name}},
  async processTranscriptionResults(t,_settings,path){saved={segments:t.segments,originalSegments:t.originalSegments,speakers:[],metadata:{sourceFilePath:path}};c={...c,currentSubtitleDocumentFilename:'fixture.json',currentSubtitleDocumentSourceName:'fixture.wav',subtitles:t.segments};return 'fixture.json';}};
let mutateDuringHistory=false;
let dispatchAvailable=true;
const narrow=createHostRuntime({allowLegacyCommit:true,sessionId:'session',getContext:()=>c,getMedia:()=>media,getPanel:()=>panel,getSourceDispatch:expected=>dispatchAvailable&&expected===c?name=>{c={...c,currentSubtitleDocumentSourceName:name}}:null,invoke:async(_cmd,args)=>{if(args.path.endsWith('transcript-index.json')&&mutateDuringHistory){mutateDuringHistory=false;c={...c,subtitles:[{start:0,end:1,text:'intervening edit'}]};}return new TextEncoder().encode(JSON.stringify(args.path.endsWith('transcript-index.json')?[{filename:'fixture.json'}]:saved));}});
const nc=(messageId,action,payload={},operationId)=>narrow.handle({protocolVersion:1,kind:'request',sessionId:'session',messageId,action,payload,operationId});
const before=await nc('n1','snapshot');const generated=await nc('n2','apply',{...payload,documentId:before.payload.documentId,documentRevision:before.payload.documentRevision},'apply-n');
assert.equal(generated.payload.undoAvailable,true);const after=await nc('n3','snapshot');
dispatchAvailable=false;assert.equal((await nc('n3-dispatch','undo',{documentId:after.payload.documentId,documentRevision:after.payload.documentRevision,targetOperationId:'apply-n'},'undo-missing-dispatch')).status,'unsupported');dispatchAvailable=true;
const intact=structuredClone(saved);saved={...saved,metadata:{...saved.metadata,changed:'external'}};
assert.equal((await nc('n3a','undo',{documentId:after.payload.documentId,documentRevision:after.payload.documentRevision,targetOperationId:'apply-n'},'undo-history-conflict')).status,'conflict');saved=intact;
c={...c,subtitles:[{start:0,end:1,text:'user edit'}]};
assert.equal((await nc('n4','undo',{documentId:after.payload.documentId,documentRevision:after.payload.documentRevision,targetOperationId:'apply-n'},'undo-conflict')).status,'conflict');
c={...c,subtitles:transcript.segments};const restored=await nc('n5','undo',{documentId:after.payload.documentId,documentRevision:after.payload.documentRevision,targetOperationId:'apply-n'},'undo-ok');
assert.equal(restored.payload.status,'undone');assert.equal(restored.payload.historyRetained,true);assert.equal(c.currentSubtitleDocumentFilename,null);assert.equal(c.currentSubtitleDocumentSourceName,null);assert.equal(c.markIn,0);assert.deepEqual(c.subtitles,[]);assert(saved,'generated history document must remain');
assert.equal((await nc('n6','undo',{documentId:after.payload.documentId,documentRevision:after.payload.documentRevision,targetOperationId:'apply-n'},'undo-ok')).payload.status,'undone');
const next=await nc('n7','snapshot');mutateDuringHistory=true;const raced=await nc('n8','apply',{...payload,documentId:next.payload.documentId,documentRevision:next.payload.documentRevision},'apply-race');
assert.equal(raced.payload.undoAvailable,false);assert.equal(c.subtitles[0].text,'intervening edit');
console.log('host new-document transaction fixture passed');
