import {uiMessage} from './ui-message.mjs';
export function hostName(source) {
  if (source === 'Standalone') return '独立模式';
  if (['Buzz', 'Aegisub', 'IINA', 'VLC', 'PotPlayer'].includes(source)) return source;
  return source === 'AutoSubs' ? 'AutoSubs' : source === 'Subtitle Edit' ? 'Subtitle Edit' : '宿主应用';
}

// Match the native observation's 512-byte UTF-8 limit without cutting a character.
export function hostErrorDetail(reply) {
  const body=reply?.payload;
  const value=[body?.error,body?.message,body?.receipt?.message].find(value=>typeof value==='string'&&value.trim());
  if(!value)return null;
  let detail='',bytes=0;
  for(const character of value.trim()){
    const point=character.codePointAt(0),width=point<=0x7f?1:point<=0x7ff?2:point<=0xffff?3:4;
    if(bytes+width>512)break;
    detail+=character;bytes+=width;
  }
  return detail||null;
}

export function describeApply(source, reply, operationId, target=null) {
  const identityValid=['Subtitle Edit','AutoSubs','Buzz'].includes(source) && typeof operationId==='string' && operationId.length>0 && reply?.payload?.operationId===operationId;
  const currentDocument=source==='Subtitle Edit'&&target==='current-new-document';
  const currentVerified=currentDocument&&['ok','unknown'].includes(reply?.status)&&identityValid&&reply.payload.status==='applied'&&reply.payload.displayed===true&&reply.payload.persisted===false&&reply.payload.saveAsRequired===true&&reply.payload.undoAvailable===true&&typeof reply.payload.afterRevision==='string'&&!!reply.payload.afterRevision&&typeof reply.payload.afterDocumentId==='string'&&!!reply.payload.afterDocumentId;
  const buzzSaved=source==='Buzz'&&target==='new-document'&&identityValid&&reply.status==='ok'&&reply.payload.status==='applied'&&reply.payload.displayed===true&&reply.payload.persisted===true&&typeof reply.payload.afterDocumentId==='string'&&Boolean(reply.payload.afterDocumentId);
  const displayed=source==='Buzz'?buzzSaved?true:null:currentDocument?currentVerified?true:null:identityValid && typeof reply?.payload?.displayed==='boolean' ? reply.payload.displayed : null;
  const persisted=identityValid && typeof reply?.payload?.persisted==='boolean' ? reply.payload.persisted : null;
  const status=reply?.status==='ok'?'ok':reply?.status==='conflict'?'conflict':'unknown';
  const seIdentity=source==='Subtitle Edit' && identityValid && reply?.payload?.status==='applied';
  const saved=status==='ok'&&displayed===true&&persisted===true&&(source!=='Subtitle Edit'||seIdentity)&&(source!=='Buzz'||reply.payload.status==='applied');
  const shownUnsaved=status==='unknown'&&seIdentity&&displayed===true&&persisted===false;
  let message='结果已生成，送回状态需要核实。';
  if(status==='conflict') message='来源已变化，结果未覆盖原文档。';
  else if(currentVerified) message='已在当前窗口生成新文档，可撤销；请在 Subtitle Edit 中另存。';
  else if(saved) message='字幕已送回并确认保存。';
  else if(shownUnsaved) message='已送回 Subtitle Edit 显示，请在编辑器保存。';
  const hostError=saved||shownUnsaved||currentVerified?null:hostErrorDetail(reply);
  const presentation=hostError?uiMessage(message,{key:' 原因：{0}',args:[hostError]}):uiMessage(message);
  if(hostError)message+=` 原因：${hostError}`;
  return {status,displayed,persisted,message,hostError,presentation,...(currentVerified?{saveAsRequired:true,suggestedFileName:typeof reply.payload.suggestedFileName==='string'?reply.payload.suggestedFileName:null}:{})};
}

// Translation is the default for a translated result.
export function singleTrackChoice(value) {
  return value === 'source' || value === 'bilingual' ? value : 'output';
}

export function generatedResultChoice(variants, requestedChoice) {
  const choice = singleTrackChoice(requestedChoice);
  return variants[choice] ? choice : 'output';
}
