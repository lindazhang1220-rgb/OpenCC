const roots=new Set(['mediaPath','format','formatType','header','footer','videoOffsetMs','fileName','originalFileName','savedHash','originalSavedHash','formatChangedByUser','originalHeader','originalFooter','originalFormat','encoding','originalLoaded','originalRows','showOriginal','originalReadOnly','referenceRowsShown','editOriginal','audioTrackId','selectedNativeRows','activeNativeRow','editText','editTextOriginal','editBoxText','originalEditBoxText','rows','generation']);
const types=new Set(['null','undefined','string','number','boolean','object','array','true','false']);
const identifier=value=>typeof value==='string'&&/^[A-Za-z0-9:._-]{1,256}$/.test(value)?value:null;
const count=value=>value===null?null:Number.isSafeInteger(value)&&value>=0?value:null;
function part(value){
  if(!value||typeof value!=='object')return null;
  const name=typeof value.name==='string'&&value.name.length<=160&&/^[A-Za-z][A-Za-z0-9_.\[\]]*$/.test(value.name)&&roots.has(value.name.split(/[.\[]/,1)[0])?value.name:null;
  return {name,kind:types.has(value.kind)?value.kind:null,sha256:typeof value.sha256==='string'&&/^[a-f0-9]{64}$/i.test(value.sha256)?value.sha256:null,count:count(value.count),textLength:count(value.textLength)};
}
function revisionDiagnostics(value){
  return {schema:'OpenCC.SE.RevisionDiagnostics/1',snapshotId:identifier(value.snapshotId),sourceSessionId:identifier(value.sourceSessionId),documentId:identifier(value.documentId),documentGeneration:count(value.documentGeneration),documentRevision:identifier(value.documentRevision),metadataRevision:identifier(value.metadataRevision),mediaPath:part(value.mediaPath),fields:Array.isArray(value.fields)?value.fields.slice(0,256).map(part):[],detailsTruncated:value.detailsTruncated===true};
}
function identityField(source,key){
  const value=source?.[key],type=value===null?'null':typeof value;
  const result={present:!!source&&Object.hasOwn(source,key),type};
  if(value===null)result.value=null;
  else if(typeof value==='string'&&/^[A-Za-z0-9:._-]{1,256}$/.test(value))result.value=value;
  else if(typeof value==='number'&&Number.isFinite(value)||typeof value==='boolean')result.value=value;
  else if(typeof value==='string'){result.redacted=true;result.length=value.length;}
  return result;
}
const hasDiagnostics=source=>source?.revisionDiagnostics?.schema==='OpenCC.SE.RevisionDiagnostics/1';
function sourceIdentity(source){
  return {documentId:identityField(source,'documentId'),documentRevision:identityField(source,'documentRevision'),sourceSessionId:identityField(source,'sourceSessionId'),...(hasDiagnostics(source)?{revisionDiagnostics:revisionDiagnostics(source.revisionDiagnostics)}:{})};
}
function statusValue(value){return typeof value==='string'&&/^[a-z][a-z0-9_-]{0,39}$/.test(value)?value:null;}
export function sourceSnapshotObservation(snapshot,origin){
  if(!hasDiagnostics(snapshot))return null;
  return {schema:'OpenCC.SE.SourceGuardObservation/1',phase:'snapshot',origin:origin==='initial'?'initial':'focus',capturedUtc:new Date().toISOString(),source:sourceIdentity(snapshot)};
}
export function generatedSourceObservation(item){
  if(!hasDiagnostics(item?.source))return null;
  return {schema:'OpenCC.SE.SourceGuardObservation/1',phase:'generated-source',capturedUtc:new Date().toISOString(),requestId:identifier(item.requestId),operationId:identifier(item.operationId),expectedSourceSession:identityField({sourceSessionId:item.sourceSessionId},'sourceSessionId'),source:sourceIdentity(item.source)};
}
export function firstFillSourceObservation(item,latest){
  const source=item?.source,payload=latest?.payload;
  if(!hasDiagnostics(source)&&!hasDiagnostics(payload))return null;
  // These are observations of the existing guard, never a replacement for it.
  const checks={snapshotStatusOk:latest?.status==='ok',documentIdEqual:payload?.documentId===source?.documentId,documentRevisionEqual:payload?.documentRevision===source?.documentRevision,nonNullSessionEqual:payload?.sourceSessionId==null||payload.sourceSessionId===item?.sourceSessionId};
  const reason=!checks.snapshotStatusOk?'snapshot-status-not-ok':!checks.documentIdEqual?'document-id-differs':!checks.documentRevisionEqual?'document-revision-differs':!checks.nonNullSessionEqual?'non-null-session-differs':'matched';
  return {schema:'OpenCC.SE.SourceGuardObservation/1',phase:'first-fill',capturedUtc:new Date().toISOString(),requestId:identifier(item.requestId),operationId:identifier(item.operationId),expectedSourceSession:identityField({sourceSessionId:item.sourceSessionId},'sourceSessionId'),source:sourceIdentity(source),latest:{status:statusValue(latest?.status),statusType:typeof latest?.status,source:sourceIdentity(payload)},checks,reason};
}
