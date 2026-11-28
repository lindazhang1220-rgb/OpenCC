// AutoSubs and SE encode their receipt envelopes differently. An asserted
// applied state is useful only when the receipt binds the same operation.
export function queryApplyState(reply,operationId){
  if(reply?.status!=='ok')return 'unknown';
  const body=reply.payload??{},state=body.state??body.status;
  if(state==='applied'){
    const receipt=body.receipt??body.reply?.payload;
    return receipt?.operationId===operationId&&receipt?.displayed===true?'applied':'unknown';
  }
  return ['not_found','in_progress','unknown'].includes(state)?state:'unknown';
}
