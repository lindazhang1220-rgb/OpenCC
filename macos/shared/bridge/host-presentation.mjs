import sentinels from './host-locale-sentinels.json' with {type:'json'};
const unresolved=()=>({uiLocale:null,configuredLanguage:null,source:'autosubs',resolution:'unresolved'});
export function readI18nextPresentation(instance,hostRelease='3.11.0'){
  try{
    if(!instance||instance.isInitialized!==true||typeof instance.t!=='function'||typeof instance.on!=='function'||typeof instance.off!=='function')return unresolved();
    const locale=instance.resolvedLanguage,allowed=hostRelease==='3.8.0'?['en','de','es','fr','ja','ko','zh']:Object.keys(sentinels);
    if(typeof locale!=='string'||!allowed.includes(locale))return unresolved();
    const resource=instance.store?.data?.[locale]?.translation,expected=sentinels[locale];
    // Verify the loaded host namespace using original release resources; do not
    // infer UI language from the OS, ASR settings or arbitrary hook strings.
    if(!resource||resource.common?.cancel!==expected.cancel||resource.settings?.title!==expected.settings)return unresolved();
    return {uiLocale:locale,configuredLanguage:typeof instance.language==='string'?instance.language:null,source:'autosubs',resolution:'host-i18next'};
  }catch{return unresolved();}
}
export function findI18nextInstances(fiber,hostRelease){
  const found=new Set(),visit=value=>{
    if(value&&typeof value==='object'&&readI18nextPresentation(value,hostRelease).resolution==='host-i18next')found.add(value.__original??value);
  };
  if(fiber?.tag!==0&&fiber?.tag!==11&&fiber?.tag!==14&&fiber?.tag!==15)return found;
  let hook=fiber.memoizedState;const hooks=new Set();
  for(let n=0;hook&&typeof hook==='object'&&n<128&&!hooks.has(hook);n++,hook=hook.next){
    hooks.add(hook);const state=hook.memoizedState;
    if(Array.isArray(state))for(const item of state.slice(0,12))visit(item);
    if(Array.isArray(state?.deps))for(const item of state.deps.slice(0,12))visit(item);
  }
  return found;
}

