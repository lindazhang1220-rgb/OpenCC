import assert from 'node:assert/strict';
import {generationTarget} from './generation-target.mjs';
import {describeApply} from './apply-result.mjs';
import {undoOffer,undoSnapshotMatches} from './document-actions.mjs';
import {queryApplyState} from './query-apply.mjs';

const target='current-new-document';
for(const caps of [{},{createNew:true},{createNewWindow:true},{currentNewDocument:false,createNew:true,createNewWindow:true}])assert.equal(generationTarget('Subtitle Edit',caps),null);
assert.equal(generationTarget('Subtitle Edit',{currentNewDocument:true,createNewWindow:true}),target);
for(const [caps,expected] of [[{createNew:true,currentNewDocument:true},'new'],[{createNewDocument:true},'new-document'],[{createNewWindow:true},'new-window'],[{currentNewDocument:true},null]])assert.equal(generationTarget('AutoSubs',caps),expected);

const receipt={operationId:'op',status:'applied',displayed:true,persisted:false,saveAsRequired:true,undoAvailable:true,afterRevision:'result-revision',afterDocumentId:'result-document',suggestedFileName:'<draft> — نتيجة.srt'};
for(const status of ['ok','unknown']){
 const observed=describeApply('Subtitle Edit',{status,payload:receipt},'op',target);
 assert.equal(observed.displayed,true);assert.equal(observed.persisted,false);assert.equal(observed.saveAsRequired,true);
 assert.equal(observed.suggestedFileName,receipt.suggestedFileName);assert.match(observed.message,/另存/);
}
for(const change of [{operationId:'other'},{status:'pending'},{displayed:false},{persisted:true},{saveAsRequired:false},{undoAvailable:false},{afterRevision:''},{afterDocumentId:''}]){
 const observed=describeApply('Subtitle Edit',{status:'unknown',payload:{...receipt,...change}},'op',target);
 assert.equal(observed.displayed,null);assert.equal(observed.saveAsRequired,undefined);assert.match(observed.message,/需要核实/);
}
const conflict=describeApply('Subtitle Edit',{status:'conflict',payload:receipt},'op',target);assert.equal(conflict.displayed,null);assert.match(conflict.message,/未覆盖/);
const legacy=describeApply('Subtitle Edit',{status:'unknown',payload:receipt},'op','translate');assert.equal(legacy.saveAsRequired,undefined);assert.match(legacy.message,/编辑器保存/);
const auto=describeApply('AutoSubs',{status:'ok',payload:{...receipt,persisted:true}},'op','new-document');assert.equal(auto.saveAsRequired,undefined);assert.match(auto.message,/确认保存/);

const offer=undoOffer('Subtitle Edit',{status:'unknown',payload:receipt},'op','source-document',target);
assert.equal(offer.documentId,'result-document');assert(undoSnapshotMatches(offer,{status:'ok',payload:{documentId:'result-document',documentRevision:'result-revision'}}));
assert(!undoSnapshotMatches(offer,{status:'ok',payload:{documentId:'source-document',documentRevision:'result-revision'}}));
assert.equal(undoOffer('Subtitle Edit',{status:'unknown',payload:{...receipt,afterDocumentId:null}},'op','source-document',target),null);
const query={status:'ok',payload:{status:'applied',receipt}};assert.equal(queryApplyState(query,'op'),'applied');assert.equal(queryApplyState(query,'other'),'unknown');
const recovered=describeApply('Subtitle Edit',{status:query.status,payload:query.payload.receipt},'op',target);assert.equal(recovered.saveAsRequired,true);
console.log('Current-document capability, exact save/undo receipt, conflict, query recovery and unchanged AutoSubs/translation contracts passed; Host/model runs=0.');
