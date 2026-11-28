import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {installContextObserver} from './context-observer.mjs';
const require=createRequire(import.meta.url);
let probe=null,context=null,expectedSourceDispatch=null,pendingRef=null;
const observer=installContextObserver(globalThis,v=>{context=v},{onProbe:v=>{probe=v}});
const React=require('react'),Renderer=require('../vendor/react-test-renderer');
const Ctx=React.createContext(null),fn=()=>{};
function Provider({forged=false,missing=false}){
  const [subtitles,setSubtitles]=React.useState([]),[speakers,setSpeakers]=React.useState([]),[markIn]=React.useState(missing?undefined:0),
    [currentSubtitleDocumentFilename,setCurrentSubtitleDocumentFilename]=React.useState(null),[currentSubtitleDocumentSourceName,setCurrentSubtitleDocumentSourceName]=React.useState(null);
  expectedSourceDispatch=setCurrentSubtitleDocumentSourceName;
  pendingRef=React.useRef(null);React.useRef(null);
  const value={subtitles,speakers,markIn,currentSubtitleDocumentFilename,currentSubtitleDocumentSourceName,
    setSubtitles:forged?fn:setSubtitles,setSpeakers,setCurrentSubtitleDocumentFilename,
    processTranscriptionResults:fn,updateSubtitles:fn,flushPendingSubtitleSave:fn};
  return React.createElement(Ctx.Provider,{value},React.createElement('div',null,'fixture'));
}
const rendered=Renderer.create(React.createElement(Provider));
assert(context);assert(probe);assert.equal(probe.contextCount,1);assert.equal(probe.providerCount,1);assert.equal(probe.eligible,true,JSON.stringify(probe));
assert.equal(observer.sourceDispatch(context),expectedSourceDispatch);
assert.equal(probe.contextSourceName,null);assert.equal(probe.hookSourceName,null);assert.equal(probe.contextMarkIn,0);assert.equal(probe.hookMarkIn,0);
rendered.update(React.createElement(Provider,{forged:true}));assert.equal(probe.eligible,false);assert.equal(probe.checks.exposedDispatch,false);assert.equal(observer.sourceDispatch(context),null);
rendered.unmount();
const missing=Renderer.create(React.createElement(Provider,{missing:true}));
assert.equal(context.markIn,undefined);assert.equal(observer.sourceDispatch(context),null);assert.equal(observer.sourceReady(context,false),false);assert.equal(observer.sourceReady(context,true),true);
assert.equal(observer.sourceDispatch(context,true),expectedSourceDispatch);
pendingRef.current={pending:true};assert.equal(observer.sourceReady(context,true),false);pendingRef.current=null;
missing.update(React.createElement(Provider,{missing:true,forged:true}));assert.equal(observer.sourceReady(context,true),false);
missing.unmount();observer.dispose();console.log('React provider identity, missing markIn and pending-write guards passed');
