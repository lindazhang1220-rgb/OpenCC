import assert from 'node:assert/strict';
import fs from 'node:fs';
import {createRequire} from 'node:module';
import {installContextObserver} from './context-observer.mjs';
import {readI18nextPresentation} from './host-presentation.mjs';
import {createHostRuntime} from './host-runtime.mjs';
const require=createRequire(import.meta.url),observer=installContextObserver(globalThis,()=>{});
const React=require('react'),Renderer=require('../vendor/react-test-renderer'),i18next=require('i18next'),{initReactI18next,useTranslation}=require('react-i18next');
const fn=()=>{},context={currentSubtitleDocumentFilename:'kept.json',currentSubtitleDocumentSourceName:'keep.wav',markIn:0,subtitles:[{start:0,end:1,text:'取消处理 · user subtitle'}],speakers:[],processTranscriptionResults:fn,updateSubtitles:fn,setSubtitles:fn,setSpeakers:fn,flushPendingSubtitleSave:fn};
const media={mode:'file',filePath:'fixture.wav'},panel={};
const runtime=createHostRuntime({sessionId:'locale-fixture',getContext:()=>context,getMedia:()=>media,getPanel:()=>panel,getPresentation:()=>observer.presentation(),invoke:fn});
const resources={};for(const locale of ['en','de','ja','zh','ru'])resources[locale]={translation:JSON.parse(fs.readFileSync(new URL('../../../host-locale-resources/autosubs/3.11.0/'+locale+'.json',import.meta.url)))};
const instance=i18next.createInstance();await instance.use(initReactI18next).init({lng:'de',fallbackLng:'en',resources,initImmediate:false,react:{useSuspense:false}});
function View(){const {t}=useTranslation();return React.createElement('div',null,t('common.cancel'));}
let rendered;await Renderer.act(async()=>{rendered=Renderer.create(React.createElement(View));});
assert.equal(observer.presentation().uiLocale,'de');assert.equal(observer.presentation().resolution,'host-i18next');
const beforeReply=await runtime.handle({protocolVersion:1,kind:'request',sessionId:'locale-fixture',messageId:'before',action:'snapshot'});assert.equal(beforeReply.status,'ok');const before=beforeReply.payload;
await Renderer.act(async()=>{await instance.changeLanguage('ja');});
assert.equal(observer.presentation().uiLocale,'ja');
const afterReply=await runtime.handle({protocolVersion:1,kind:'request',sessionId:'locale-fixture',messageId:'after',action:'snapshot'});assert.equal(afterReply.status,'ok');const after=afterReply.payload;
const strip=({presentation,...rest})=>rest;
assert.deepEqual(strip(before),strip(after));assert.equal(after.visible.subtitles[0].text,'取消处理 · user subtitle');
assert.equal(readI18nextPresentation({...instance,resolvedLanguage:'ru'},'3.8.0').uiLocale,null);
assert.equal(readI18nextPresentation({isInitialized:true,language:'zh',resolvedLanguage:'zh',t:fn,on:fn,off:fn,store:{data:{zh:{translation:{}}}}}).uiLocale,null);
rendered.unmount();assert.equal(observer.presentation().uiLocale,null);observer.dispose();
console.log('Actual React/i18next locale switch and full non-presentation snapshot invariance passed; App/model runs=0.');

