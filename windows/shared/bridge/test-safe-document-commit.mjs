import assert from 'node:assert/strict';
import {createHostRuntime} from './host-runtime.mjs';
import {documentDigest} from '../document/translate-transaction.mjs';

async function run(mode){
  const legacy=mode==='legacy38',existing=['existing','dirty','existing-edit','original-changed','inplace'].includes(mode);
  let release,entered;const gate=new Promise(r=>{release=r}),writing=new Promise(r=>{entered=r});
  let saved=null,history=existing?[{filename:'old.json'}]:[],commits=0,pending=false,legacyCalls=0;
  const old={segments:[{start:0,end:1,text:'old'}],speakers:[],metadata:{title:'untouched'}};
  const files=new Map(existing?[['old.json',structuredClone(old)]]:[]);
  const media={mode:'file',filePath:'D:/fixture.wav'},panel={async onTranscriptCreated(){},onViewSubtitles(){}};
  let context={currentSubtitleDocumentFilename:null,currentSubtitleDocumentSourceName:null,markIn:0,subtitles:[],speakers:[],
    async processTranscriptionResults(){legacyCalls++;throw Error('legacy path invoked')},
    setCurrentSubtitleDocumentFilename(filename){commits++;context={...context,currentSubtitleDocumentFilename:filename}},
    setSpeakers(speakers){context={...context,speakers}},
    async updateSubtitles(rows,filename){context={...context,subtitles:rows};history.push({filename});}};
  if(existing)context={...context,currentSubtitleDocumentFilename:'old.json',currentSubtitleDocumentSourceName:'fixture.wav',subtitles:structuredClone(old.segments)};
  if(mode==='dirty')context={...context,subtitles:[{start:0,end:1,text:'unsaved'}]};
  if(legacy)delete context.currentSubtitleDocumentSourceName;
  const host=createHostRuntime({hostRelease:legacy?'3.8.0':'3.11.0',sessionId:'s',getContext:()=>context,getMedia:()=>media,getPanel:()=>panel,
    getSourceReady:c=>c===context&&!pending,getSourceDispatch:c=>c===context?name=>{context={...context,currentSubtitleDocumentSourceName:name}}:null,
    invoke:async(cmd,args,options)=>{
      if(cmd==='plugin:fs|mkdir')return;
      if(cmd==='plugin:fs|write_text_file'){
        assert.equal(JSON.parse(options.headers.options).createNew,true);entered();await gate;saved=JSON.parse(new TextDecoder().decode(args));files.set(saved.filename,saved);return;
      }
      if(cmd==='plugin:fs|read_text_file')return new TextEncoder().encode(JSON.stringify(args.path.endsWith('transcript-index.json')?history:files.get(args.path.split('/').at(-1))));
      throw Error('unexpected host operation');
    }});
  const call=(id,action,payload={},operationId)=>host.handle({protocolVersion:1,kind:'request',sessionId:'s',messageId:id,action,payload,operationId});
  const snap=(await call('s','snapshot')).payload;assert.equal(existing?snap.capabilities.createNewDocument:snap.capabilities.safeAutoApply,true);
  const row={start:0,end:1,text:'hello'},transcript={segments:[row],originalSegments:[row],speakers:[],language:'en',timeBase:'normalized-input-relative',inputIdentity:{sourceSessionId:'s',clipStartMs:0,normalizedWavPath:media.filePath}};
  const payload={target:existing?'new-document':'new',documentId:snap.documentId,documentRevision:snap.documentRevision,transcript,resultDigest:await documentDigest(transcript),sourceMediaPath:media.filePath};
  const applying=call('a','apply',payload,'op');
  if(mode==='dirty'){assert.equal((await applying).status,'conflict');assert.equal(commits,0);assert.equal(context.subtitles[0].text,'unsaved');assert.deepEqual(files.get('old.json'),old);return;}
  await writing;
  if(mode==='edit'||mode==='existing-edit')context={...context,subtitles:[{start:2,end:3,text:'user edit'}]};
  if(mode==='inplace')context.subtitles[0].text='user edit';
  if(mode==='original-changed')files.set('old.json',{...old,metadata:{title:'changed'}});
  if(mode==='pending')pending=true;
  release();const reply=await applying;
  assert(saved,'new result file must survive even if the editor changes');assert.equal(legacyCalls,0);
  if(mode==='ok'||legacy||mode==='existing'){
    assert.equal(reply.status,'ok');assert.equal(reply.payload.displayed,true);assert.equal(reply.payload.persisted,true);assert.equal(commits,1);
    if(existing)assert.deepEqual(files.get('old.json'),old);
    const query=await call('q','query-apply',{targetOperationId:'op',sourceSessionId:'s'});assert.equal(query.payload.state,'applied');
  }else{
    assert.equal(reply.status,'unknown');assert.equal(commits,0);
    if(mode==='edit'||mode==='existing-edit'||mode==='inplace')assert.equal(context.subtitles[0].text,'user edit');
    const query=await call('q','query-apply',{targetOperationId:'op',sourceSessionId:'s'});assert.equal(query.payload.state,'unknown');
  }
}
await run('ok');await run('legacy38');await run('edit');await run('pending');await run('existing');await run('dirty');await run('existing-edit');await run('inplace');await run('original-changed');
console.log('PASS: independent file preparation, synchronous guarded commit, edits during delayed write and pending React updates; simulated host, no model.');
