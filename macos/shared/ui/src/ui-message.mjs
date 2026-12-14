// Owned UI templates remain separate from native errors and user text.
export function uiMessage(...parts){return {kind:'opencc-ui-message',parts};}
// The operation log retains the native error. Show only localized actions here.
export function generationErrorMessage(error) {
  if (typeof error === 'string' && /^(?:OpenCC status \d+: )?Source checkpoint has an invalid language value(?:$|[:\r\n])/.test(error))
    return uiMessage('无法确定源语言。请手动选择源语言后重试。');
  return uiMessage('请检查资源后重试。');
}
export function retainedTranslationLanguageUiMessage(result, t) {
  if (result?.status !== 'failed' || result.sourceRetained !== true ||
      result.error !== 'Actual ASR language has no selected MT source-language mapping') return null;
  return uiMessage({ key: '原文已保留。所选翻译模型不支持识别出的源语言。请更换为支持该语言的翻译模型，再点击「{0}」。', args: [t('仅重试翻译')] });
}
export function translateUiMessage(value,t=value=>value){
  if(typeof value==='string')return t(value);
  if(value?.kind!=='opencc-ui-message'||!Array.isArray(value.parts))return '';
  return value.parts.map(part=>typeof part==='string'?t(part):t(part.key).replace(/\{([0-9]+)\}/g,(_token,index)=>String(part.args?.[Number(index)]??''))).join('');
}
