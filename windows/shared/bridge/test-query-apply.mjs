import assert from 'node:assert/strict';
import {createHostRuntime} from './host-runtime.mjs';
import {documentDigest} from '../document/translate-transaction.mjs';

let release,started;const entered=new Promise(resolve=>{started=resolve});const hold=new Promise(resolve=>{release=resolve});
let saved=null,calls=0;const media={mode:'file',filePath:'D:/fixture.wav'};
let context={currentSubtitleDocumentFilename:null,currentSubtitleDocumentSourceName:null,markIn:0,subtitles:[],speakers:[],
  async processTranscriptionResults(t,_options,path){calls++;started();await hold;saved={segments:t.segments,originalSegments:t.originalSegments,metadata:{sourceFilePath:path}};context={...context,currentSubtitleDocumentFilename:'fixture.json',subtitles:t.segments};return 'fixture.json';}};
const panel={async onTranscriptCreated(){},onViewSubtitles(){}};
const host=createHostRuntime({allowLegacyCommit:true,sessionId:'s',getContext:()=>context,getMedia:()=>media,getPanel:()=>panel,invoke:async()=>new TextEncoder().encode(JSON.stringify(saved))});
const call=(id,action,payload={},operationId)=>host.handle({protocolVersion:1,kind:'request',sessionId:'s',messageId:id,action,payload,operationId});
assert.equal((await call('q0','query-apply',{targetOperationId:'never-seen'})).payload.state,'unknown');
const snap=(await call('s','snapshot')).payload;
const transcript={segments:[{start:0,end:1,text:'hello'}],originalSegments:[{start:0,end:1,text:'hello'}],language:'en',timeBase:'normalized-input-relative',inputIdentity:{sourceSessionId:'s',clipStartMs:0,normalizedWavPath:media.filePath}};
const payload={target:'new',documentId:snap.documentId,documentRevision:snap.documentRevision,transcript,resultDigest:await documentDigest(transcript),sourceMediaPath:media.filePath};
const invalid={...payload,resultDigest:'wrong'};
assert.equal((await call('bad','apply',invalid,'rejected')).status,'conflict');
assert.equal((await call('qb','query-apply',{targetOperationId:'rejected',sourceSessionId:'s'})).payload.state,'not_found');
assert.equal((await call('old','query-apply',{targetOperationId:'rejected',sourceSessionId:'old-session'})).payload.state,'unknown');
assert.equal((await call('bad2','apply',payload,'rejected')).status,'conflict');
assert.equal((await call('qb2','query-apply',{targetOperationId:'rejected',sourceSessionId:'s'})).payload.state,'not_found');
const pending=call('a','apply',payload,'one');await entered;
assert.equal((await call('qi','query-apply',{targetOperationId:'one',sourceSessionId:'s'})).payload.state,'in_progress');
assert.equal((await call('dup','apply',payload,'one')).status,'unknown');assert.equal(calls,1);
release();assert.equal((await pending).status,'ok');
const receipt=await call('qa','query-apply',{targetOperationId:'one',sourceSessionId:'s'});assert.equal(receipt.payload.state,'applied');assert.equal(receipt.payload.reply.payload.displayed,true);
assert.equal((await call('repeat','apply',payload,'one')).status,'ok');assert.equal(calls,1);
assert.equal((await host.handle({protocolVersion:1,kind:'request',sessionId:'other',messageId:'wrong',action:'query-apply',payload:{targetOperationId:'one'}})).status,'failed');
console.log('PASS: unknown ledger, definitive rejection, in-flight guard, lost-ack query and idempotent replay; no host/model run.');
