export function undoOffer(source,reply,operationId,documentId,target=null){
  const p=reply?.payload;
  if(!['Subtitle Edit','AutoSubs'].includes(source)||!operationId||!documentId||!['ok','unknown'].includes(reply?.status)||p?.operationId!==operationId||p?.displayed!==true||p?.undoAvailable!==true||typeof p?.afterRevision!=='string'||!p.afterRevision)return null;
  if(source==='Subtitle Edit'&&p?.status!=='applied')return null;
  if(source==='Subtitle Edit'&&target==='current-new-document'&&(p.saveAsRequired!==true||typeof p.afterDocumentId!=='string'||!p.afterDocumentId))return null;
  if(source==='AutoSubs'&&(reply.status!=='ok'||p?.persisted!==true||typeof p?.afterDocumentId!=='string'||!p.afterDocumentId))return null;
  return {targetOperationId:operationId,documentId:source==='AutoSubs'||target==='current-new-document'?p.afterDocumentId:documentId,afterRevision:p.afterRevision,source};
}
export function undoSnapshotMatches(offer,response){return !!offer&&response?.status==='ok'&&response.payload?.documentId===offer.documentId&&response.payload?.documentRevision===offer.afterRevision;}
export function undoConfirmed(reply,undoId,source='Subtitle Edit'){const p=reply?.payload;return ['ok','unknown'].includes(reply?.status)&&p?.operationId===undoId&&p?.status==='undone'&&p?.displayed===true&&p?.persisted===false&&(source!=='AutoSubs'||p?.historyRetained===true);}
