import {OpenCcPolicy} from './shared-policy.mjs';
export const policy=input=>OpenCcPolicy.evaluate(input);
export const languages=policy({kind:'languages'});
export const restoreSettings=value=>policy({kind:'settings',action:'restore',value,platform:'windows'});
export function patchSettings(state,key,value){return {...state,...policy({kind:'settings',action:'patch',state,key,value})};}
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
const matches=(runtime,task,id,gpu)=>runtime.profiles.filter(p=>p.task===task&&p.model_id===id&&p.accepted===true&&(p.backend!=='cpu')===gpu&&p.delivery_ready!==false&&p.product_available!==false);
export function usesWhisperNativeTimestamps(runtime, asr) {
  const resolution = asr?.resolution;
  if (!resolution?.eligible || resolution.modelId !== 'large-v3-turbo') return false;
  const profiles = matches(runtime, 'asr', resolution.modelId, true);
  if (profiles.length !== 1) return false;

  const [profile] = profiles;
  return profile.platform === 'windows-x86_64'
    && profile.backend === 'cuda'
    && profile.family === 'whisper'
    && profile.native_subtitle_intervals === true
    && profile.request_options?.timestamps === 'token'
    && profile.load_options?.dtw_preset === 'none';
}
export function buildPlan(runtime,settings,hostSnapshot){
  if(!runtime?.configured||!Array.isArray(runtime.profiles))return {error:'正在读取模型目录'};
  const gpu=settings.enableGpu,language=settings.language,target=settings.targetLanguage;
  const common={runtime,gpu,language,output:'subtitles',sort:'recommended'};
  const asr=policy({...common,kind:'asr',choice:settings.asrChoice,customPrompt:settings.customPrompt});
  const choice=settings.asrChoice;
  const explicit=choice?.origin==='manual'||choice?.origin==='restored-manual';
  const picked=explicit?asr.models.find(model=>model.id===choice.modelId):null;
  if(picked&&!picked.eligible){
    const listedForGpu=gpu&&runtime.profiles.some(p=>p.task==='asr'&&p.model_id===picked.id&&p.backend!=='cpu');
    const cpu=gpu&&!listedForGpu?matches(runtime,'asr',picked.id,false):[];
    const cpuOnly=cpu.length===1&&Number.isInteger(cpu[0].device);
    // A language change can recommend another model on a valid device route.
    // It cannot recover a manual model that the current device cannot run.
    const deviceBlockedFallback=asr.resolution.modelId!==picked.id&&(!picked.asrRoute||matches(runtime,'asr',picked.id,gpu).length!==1);
    if(cpuOnly||deviceBlockedFallback){
      const unavailable={...asr,nextChoice:choice,resolution:{modelId:picked.id,origin:choice.origin,
        eligible:false,reason:'manual-unavailable'}};
      if(!cpuOnly)return {asr:unavailable,error:'请选择当前语言和设备可用的识别模型'};
      const reason=picked.label+' 当前仅支持 CPU。';
      const recovery='请切回 CPU，或选择支持 GPU 的识别模型。';
      return {asr:unavailable,asrDeviceHint:{reason,recovery},error:reason};
    }
  }
  const id=asr.resolution.modelId,row=asr.models.find(x=>x.id===id);
  const profiles=matches(runtime,'asr',id,gpu),profile=profiles.length===1?profiles[0]:null;
  if(!asr.resolution.eligible||!row?.eligible||!profile)return {asr,error:'请选择当前语言和设备可用的识别模型'};
  if(settings.translate&&language==='auto'&&profile.source_language_required_for_translation===true)
    return {asr,error:'请选择实际的源语言后再翻译'};
  let diar=null;
  if(settings.enableDiarize){
    if(!hostSnapshot?.capabilities?.diarization)return {asr,error:'当前宿主尚不能回填说话人信息，请关闭说话人分离'};
    diar=policy({...common,kind:'auxiliary',task:'diar',asrId:id,choices:settings.auxiliaryChoices,maxSpeakers:settings.maxSpeakers});
    if(!diar.valid)return {asr,diar,error:'请选择当前设备可用的说话人模型'};
  }
  if(!Number.isInteger(profile.device))return {asr,error:'识别设备信息不可用'};
  const lr=row.languageRequest??{lang:language};
  const options={modelId:id,sourceLanguage:language,backend:profile.backend,device:profile.device,
    enableVad:!!settings.enableVad,enableDiarize:!!settings.enableDiarize,enableForcedAlignment:!!settings.enableForcedAlignment};
  if(settings.enableDiarize){options.maxSpeakers=settings.maxSpeakers;options.diarizeBackend=settings.diarizeBackend;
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
    mt=policy({...common,kind:'mt',target,asrId:id,choice:settings.translationChoice});
    const mtId=mt.resolution.modelId,mtProfiles=matches(runtime,'mt',mtId,gpu),mp=mtProfiles.length===1?mtProfiles[0]:null;
    if(!mt.resolution.eligible||!mt.plan.valid||mt.plan.method!=='offline'||!mp)return {asr,mt,error:'请选择当前语言组合可用的翻译模型'};
    if(mp.backend!==profile.backend||mp.device!==profile.device)return {asr,mt,error:'识别和翻译设备不匹配'};
    translation={modelId:mt.plan.requestModelId,targetLanguage:target};
  }
  return {asr,mt,diar,selection:{options,translation,formatting},error:null};
}
export function buildTextPlan(runtime,settings){
  if(!runtime?.configured||!Array.isArray(runtime.profiles))return {error:'正在读取模型目录'};
  const language=settings.language,target=settings.targetLanguage,gpu=settings.enableGpu;
  const mt=policy({kind:'mt',runtime,gpu,language,target,output:'subtitles',sort:'recommended',choice:settings.translationChoice});
  const id=mt.resolution.modelId,profiles=matches(runtime,'mt',id,gpu),profile=profiles.length===1?profiles[0]:null;
  if(language==='auto')return {mt,error:'翻译已有字幕时请选择明确的源语言'};
  if(!mt.resolution.eligible||!mt.plan.valid||mt.plan.method!=='offline'||!profile||!Number.isInteger(profile.device))return {mt,error:'请选择当前语言组合和设备可用的翻译模型'};
  return {mt,error:null,options:{modelId:id,sourceLanguage:language,targetLanguage:target,backend:profile.backend,device:profile.device}};
}
