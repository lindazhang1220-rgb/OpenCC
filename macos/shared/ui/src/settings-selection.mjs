import {processingDevicePreference} from '../../../../integrations/processing-device.mjs';
import {modelCatalogueForRequest} from './catalog-profile-readiness.mjs';
import {OpenCcPolicy} from './shared-policy.mjs';
export const policy=input=>OpenCcPolicy.evaluate(input);
export const languages=policy({kind:'languages'});
export const sameTranslationLanguage = settings =>
  settings.language !== 'auto' && settings.language === settings.targetLanguage;
export const sameTranslationLanguageMessage = '源语言与目标语言相同。请选择不同的语言。';
export function restoreSettings(value) {
  const settings = policy({kind:'settings',action:'restore',value,platform:'macos'});
  settings.devicePreference = processingDevicePreference(value?.devicePreference);
  // A legacy picker index has no record that the user chose the model.
  if (settings.asrChoice.origin === 'legacy-unattributed') {
    settings.asrChoice = {modelId:null,origin:'automatic'};
  }
  return settings;
}
export function patchSettings(state,key,value) {
  const settings = {...state,...policy({kind:'settings',action:'patch',state,key,value})};
  if (key === 'enableGpu') settings.devicePreference = value ? 'gpu' : 'cpu';
  return settings;
}
export function translationScopes(snapshot){const c=snapshot?.capabilities;if(!c?.translate)return [];return Array.isArray(c.translationScopes)?c.translationScopes:['all',...(c.translateSelected?['selected']:[])];}
export function selectedTranslationAvailability(snapshot, host) {
  const capabilities = snapshot?.capabilities;
  const indices = snapshot?.selectedIndices;
  if (translationScopes(snapshot).includes('selected')) {
    return Array.isArray(indices) && indices.length > 0 ? 'available' : 'selection-required';
  }
  // SE's legacy boolean describes the current editable selection. An explicit
  // scope list is authoritative, including a list that excludes selection.
  if (host === 'Subtitle Edit' && capabilities?.translate === true &&
      !Array.isArray(capabilities.translationScopes) && capabilities.translateSelected === false &&
      Array.isArray(indices) && indices.length === 0) return 'selection-required';
  return 'unsupported';
}
const matches=(runtime,task,id,gpu)=>runtime.profiles.filter(p=>p.task===task&&p.model_id===id&&p.accepted===true&&gpu&&p.backend==='metal'&&p.delivery_ready!==false&&p.product_available!==false);
export function subtitleDependencyControls(profile, settings, runtime) {
  const availableModel = (task, id) => id && policy({
    kind:'auxiliary',task,runtime,gpu:settings.enableGpu,asrId:profile.model_id,language:settings.language,
  }).models.some(model=>model.id===id) ? id : null;
  const segmentation = profile?.subtitle_segmentation;
  const baseVad = segmentation?.mode;
  const vad = !['required','native','automatic'].includes(baseVad)
    ? { mode: 'optional' }
    : settings.customPrompt?.trim() ? { mode: 'automatic' }
    : settings.enableDiarize && segmentation.speakers_can_replace === true ? { mode: 'native' }
    : { mode: baseVad, model: baseVad === 'required' ? availableModel('vad', segmentation.default_model) : null };
  const alignment = segmentation?.alignment_mode === 'native' ? { mode: 'native' }
    : segmentation?.alignment_mode === 'required'
      ? { mode: 'required', model: availableModel('align', profile.source_aligner_defaults?.[settings.language]) }
      : { mode: 'optional' };
  return { vad, alignment };
}
export function buildPlan(runtime,settings,hostSnapshot){
  runtime=modelCatalogueForRequest(runtime,settings.language,settings.customPrompt);
  if(!runtime?.configured||!Array.isArray(runtime.profiles))return {error:'正在读取模型目录'};
  const gpu=settings.enableGpu,language=settings.language,target=settings.targetLanguage;
  const echoProfiles=runtime.profiles.filter(profile=>profile.family==='index_echo');
  if(echoProfiles.length){
    runtime={...runtime,profiles:runtime.profiles.filter(profile=>profile.family!=='index_echo'
      || (settings.translate && profile.sources?.includes(language) && profile.targets?.includes(target)))};
  }
  const common={runtime,gpu,language,output:'subtitles',sort:'recommended'};
  const asr=policy({...common,kind:'asr',choice:settings.asrChoice,customPrompt:settings.customPrompt});
  const id=asr.resolution.modelId,row=asr.models.find(x=>x.id===id);
  const profiles=matches(runtime,'asr',id,gpu),profile=profiles.length===1?profiles[0]:null;
  if(!asr.resolution.eligible||!row?.eligible||!profile)return {asr,error:'请选择当前语言和设备可用的识别模型'};
  if(settings.translate&&language==='auto'&&profile.source_language_required_for_translation===true)
    return {asr,error:'请选择实际的源语言后再翻译',
      sourceLanguageReason:`${row.label} 的当前识别路线不报告源语言标签。`};
  const speechTranslation = settings.translate && profile.family === 'index_echo';
  let diar=null;
  if(settings.enableDiarize&&!speechTranslation){
    if(!hostSnapshot?.capabilities?.diarization)return {asr,error:'当前宿主尚不能回填说话人信息，请关闭说话人分离'};
    diar=policy({...common,kind:'auxiliary',task:'diar',asrId:id,choices:settings.auxiliaryChoices,maxSpeakers:settings.maxSpeakers});
    if(!diar.valid)return {asr,diar,error:'请选择当前设备可用的说话人模型'};
  }
  if(!Number.isInteger(profile.device))return {asr,error:'识别设备信息不可用'};
  const lr=row.languageRequest??{lang:language};
  const options={modelId:id,sourceLanguage:language,backend:profile.backend,device:profile.device,
    enableVad:!speechTranslation&&!!settings.enableVad,enableDiarize:!speechTranslation&&!!settings.enableDiarize,
    enableForcedAlignment:!speechTranslation&&!!settings.enableForcedAlignment};
  if(settings.enableDiarize&&!speechTranslation){options.maxSpeakers=settings.maxSpeakers;options.diarizeBackend=settings.diarizeBackend;
    if(settings.auxiliaryChoices?.diar?.origin!=='automatic')options.diarModel=settings.auxiliaryChoices.diar.modelId;}
  if(lr.lang!==language)options.decoderLanguage=lr.lang;
  if(lr.sourceLanguageHint)options.sourceLanguageHint=lr.sourceLanguageHint;
  if(settings.customPrompt?.trim()){
    if(!profile.prompt_channel||Array.isArray(profile.prompt_languages)&&!profile.prompt_languages.includes(language))return {asr,error:'当前识别模型或语言不支持提示词'};
    options.advanced={initPrompt:settings.customPrompt};
  }
  const formatting={density:settings.textDensity==='custom'?null:settings.textDensity,maxLines:settings.maxLinesPerSubtitle,
    maxCharsPerLine:settings.textDensity==='custom'&&settings.customDensityUnit==='chars'?settings.customMaxCharsPerLine:null,
    maxWordsPerLine:settings.textDensity==='custom'&&settings.customDensityUnit==='words'?settings.customMaxWordsPerLine:null,
    textCase:settings.textCase,removePunctuation:!!settings.removePunctuation,
    censoredWords:policy({kind:'censor',settings}),censorStyle:settings.censorStyle};
  let mt=null,translation=null;
  if(settings.translate){
    if(sameTranslationLanguage(settings))return {asr,error:sameTranslationLanguageMessage};
    if(speechTranslation){
      translation={modelId:id,targetLanguage:target};
    } else {
      mt=policy({...common,kind:'mt',target,asrId:id,choice:settings.translationChoice});
      const mtId=mt.resolution.modelId,mtProfiles=matches(runtime,'mt',mtId,gpu),mp=mtProfiles.length===1?mtProfiles[0]:null;
      if(!mt.resolution.eligible||!mt.plan.valid||mt.plan.method!=='offline'||!mp)return {asr,mt,error:'请选择当前语言组合可用的翻译模型'};
      if(mp.backend!==profile.backend||mp.device!==profile.device)return {asr,mt,error:'识别和翻译设备不匹配'};
      translation={modelId:mt.plan.requestModelId,targetLanguage:target};
    }
  }
  return {asr,mt,diar,speechTranslation,subtitleDependencies:subtitleDependencyControls(profile,settings,runtime),
    selection:{options,translation,formatting},error:null};
}
export function buildTextPlan(runtime,settings){
  runtime=modelCatalogueForRequest(runtime,settings.language,settings.customPrompt);
  if(!runtime?.configured||!Array.isArray(runtime.profiles))return {error:'正在读取模型目录'};
  const language=settings.language,target=settings.targetLanguage,gpu=settings.enableGpu;
  if(sameTranslationLanguage(settings))return {error:sameTranslationLanguageMessage};
  const mt=policy({kind:'mt',runtime,gpu,language,target,output:'subtitles',sort:'recommended',choice:settings.translationChoice});
  const id=mt.resolution.modelId,profiles=matches(runtime,'mt',id,gpu),profile=profiles.length===1?profiles[0]:null;
  if(language==='auto')return {mt,error:'翻译已有字幕时请选择明确的源语言'};
  if(!mt.resolution.eligible||!mt.plan.valid||mt.plan.method!=='offline'||!profile||!Number.isInteger(profile.device))return {mt,error:'请选择当前语言组合和设备可用的翻译模型'};
  return {mt,error:null,options:{modelId:id,sourceLanguage:language,targetLanguage:target,backend:profile.backend,device:profile.device}};
}
