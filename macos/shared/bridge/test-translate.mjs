import assert from 'node:assert/strict';
import {createHostRuntime} from './host-runtime.mjs';
import {documentDigest} from '../document/translate-transaction.mjs';
let saved={segments:[{start:0,end:1,text:'你好',words:[],style:'x'},{start:1,end:2,text:'世界',words:[]}],originalSegments:[{text:'one'},{text:'two'},{text:'three'}],speakers:[],metadata:{title:'untouched'}};
let writes=0,changedDuringRead=false;
let context={currentSubtitleDocumentFilename:'fixture.json',currentSubtitleDocumentSourceName:null,markIn:0,subtitles:structuredClone(saved.segments),speakers:[],
  async updateSubtitles(rows){writes++;context={...context,subtitles:rows};},async flushPendingSubtitleSave(){saved={...saved,segments:structuredClone(context.subtitles)};}};
const panel={};
const host=createHostRuntime({sessionId:'s',getContext:()=>context,getMedia:()=>null,getPanel:()=>panel,getSourceDispatch:c=>c===context?()=>{}:null,
  invoke:async(_cmd,args)=>{if(changedDuringRead){changedDuringRead=false;context={...context,subtitles:[{start:0,end:1,text:'编辑'}]};}return new TextEncoder().encode(JSON.stringify(args.path.endsWith('transcript-index.json')?[{filename:'fixture.json'}]:saved));}});
const call=(id,action,payload={},operationId)=>host.handle({protocolVersion:1,kind:'request',sessionId:'s',messageId:id,action,payload,operationId});
const snap=await call('1','snapshot');assert.equal(snap.payload.capabilities.translate,true);assert.deepEqual(snap.payload.capabilities.translationScopes,['all']);
const changes=[{index:0,sourceText:'你好',translatedText:'hello\nworld',startMs:0,endMs:1000},{index:1,sourceText:'世界',translatedText:'world',startMs:1000,endMs:2000}];
const payload={target:'translate',scope:'all',documentId:snap.payload.documentId,documentRevision:snap.payload.documentRevision,changes,resultDigest:await documentDigest(changes)};
assert.equal((await call('2','apply',{...payload,scope:'selected'},'bad-scope')).status,'conflict');
assert.equal((await call('3','apply',{...payload,resultDigest:'bad'},'bad-digest')).status,'conflict');
const reply=await call('4','apply',payload,'ok');assert.equal(reply.status,'ok');assert.equal(reply.payload.wordTiming,'interpolated');assert.equal(writes,1);
assert.equal(saved.segments[0].text,'hello\nworld');assert.equal(saved.segments[0].style,'x');assert.equal(saved.originalSegments.length,3);assert.equal(saved.metadata.title,'untouched');
assert.equal((await call('5','apply',payload,'ok')).status,'ok');assert.equal(writes,1);
const now=await call('6','snapshot');const second={...payload,documentRevision:now.payload.documentRevision,changes:[{...changes[0],sourceText:'hello\nworld'},{...changes[1],sourceText:'world'}]};second.resultDigest=await documentDigest(second.changes);
changedDuringRead=true;assert.equal((await call('7','apply',second,'raced')).status,'conflict');assert.equal(writes,1);
console.log('AutoSubs translation preserves source history, guards scope/digest and rejects edited state; word timings interpolated.');
