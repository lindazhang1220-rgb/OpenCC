import resources from './ui-resources.json' with {type:'json'};
const english=resources.en;
export const uiLocalePreferenceKey = 'opencc.ui-language.v1';
const supportedLocales = Object.keys(resources).filter(locale =>
  locale === 'en' || locale === 'ar' || (locale.includes('-') && locale !== 'en-US'));
const englishLanguageNames = new Intl.DisplayNames(['en'], { type: 'language' });
export const uiLocaleOptions = supportedLocales
  .sort((a, b) => englishLanguageNames.of(a).localeCompare(englishLanguageNames.of(b), 'en'))
  .map(value => ({ value, label: new Intl.DisplayNames([value], { type: 'language' }).of(value) }));

export function readUiLocalePreference(key = uiLocalePreferenceKey) {
  try {
    const value = globalThis.localStorage?.getItem(key) ?? globalThis.localStorage?.getItem(uiLocalePreferenceKey);
    return supportedLocales.includes(value) ? value : 'auto';
  } catch {
    return 'auto';
  }
}

function supportedSystemLocale(systemLocale) {
  try {
    const locale = new Intl.Locale(systemLocale);
    if (Object.hasOwn(resources, locale.baseName)) return locale.baseName;
    if (locale.language === 'zh') return locale.maximize().script === 'Hant' ? 'zh-Hant' : 'zh-Hans';
    if (Object.hasOwn(resources, locale.language)) return locale.language;
    return supportedLocales.find(value => new Intl.Locale(value).language === locale.language);
  } catch {
    return undefined;
  }
}
const escape=value=>value.replace(/[.*+?^$()|[\]\\]/g,'\\$&');
const patterns=Object.keys(english).filter(key=>/\{[0-9]+\}/.test(key)).map(key=>{
 const tokens=key.split(/(\{[0-9]+\})/),indices=[];
 const source=tokens.map(value=>/^\{[0-9]+\}$/.test(value)?(indices.push(Number(value.slice(1,-1))),'([\\s\\S]*?)'):escape(value)).join('');
 return {key,indices,regex:new RegExp('^'+source+'$'),specificity:key.replace(/\{[0-9]+\}/g,'').length};
}).sort((a,b)=>b.specificity-a.specificity);
export function resolveUiLocale(presentation){
 if(!presentation||!['native-culture','host-i18next'].includes(presentation.resolution)||!['subtitle-edit','autosubs','buzz'].includes(presentation.source)||typeof presentation.uiLocale!=='string')return null;
 try{
  const locale=Intl.getCanonicalLocales(presentation.uiLocale)[0];
  if(presentation.source==='autosubs')return ['en','de','es','fr','ja','ko','ru','zh'].includes(locale)?locale:null;
  return Object.hasOwn(resources,locale)?locale:null;
 }catch{return null;}
}
export function createUiTranslator(presentation, preferredLocale = 'auto', systemLocales = []){
 const resolved = supportedLocales.includes(preferredLocale) ? preferredLocale
   : resolveUiLocale(presentation) ?? systemLocales.map(supportedSystemLocale).find(Boolean) ?? null;
 const locale=resolved??'en',data=resources[locale]??{},fallbacks=new Set();
 const exact=key=>{if(Object.hasOwn(data,key))return data[key];if(Object.hasOwn(english,key)){fallbacks.add(key);return english[key];}return key;};
 function t(value){
  if(value===null||value===undefined)return '';if(typeof value!=='string')return value;
  if(Object.hasOwn(english,value))return exact(value);
  for(const pattern of patterns){const match=pattern.regex.exec(value);if(!match)continue;const args={};pattern.indices.forEach((id,i)=>args[id]=Object.hasOwn(english,match[i+1])?exact(match[i+1]):match[i+1]);return exact(pattern.key).replace(/\{([0-9]+)\}/g,(_,id)=>args[id]??'{'+id+'}');}
  return value;
 }
 t.locale=locale;
 t.languageLabel=language=>{
  if(language.value==='auto')return t('自动');
  try{return new Intl.DisplayNames([locale],{type:'language'}).of(language.value)??language.label;}catch{return language.label;}
 };
 return {t,locale,resolved,dir:/^(ar|fa|he|ckb)(-|$)/.test(locale)?'rtl':'ltr',fallbacks,complete:resolved!==null&&Object.keys(english).every(key=>Object.hasOwn(data,key))};
}

