import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {installContextObserver} from './context-observer.mjs';
const require=createRequire(import.meta.url);let context=null,pick;
const hostRelease=process.argv[2]??'3.11.0';
const observer=installContextObserver(globalThis,c=>{context=c},{hostRelease});
const React=require('react'),Renderer=require('../vendor/react-test-renderer'),{act}=Renderer,Ctx=React.createContext(null);
function SubtitleList(){return React.createElement('div',null,'source selection');}
function Selection(){const [selectedIndex,setSelectedIndex]=React.useState(null);pick=setSelectedIndex;
  // Exact official 3.8 SubtitleContent call has no onMatchCountChange.
  return React.createElement(SubtitleList,{selectedIndex,onSelectedIndexChange:setSelectedIndex,onJumpToTime(){},...(hostRelease==='3.8.0'?{}:{onMatchCountChange(){}}),itemClassName:'host-row',searchQuery:'',searchCaseSensitive:false,searchWholeWord:false});}
function Provider(){
  const [subtitles,setSubtitles]=React.useState([{start:0,end:1,text:'one'},{start:1,end:2,text:'two'}]),[speakers,setSpeakers]=React.useState([]),[markIn]=React.useState(0),[currentSubtitleDocumentFilename,setCurrentSubtitleDocumentFilename]=React.useState('source.json'),[currentSubtitleDocumentSourceName]=React.useState('source.wav');
  const timer=React.useRef(null),pending=React.useRef(null);
  return React.createElement(Ctx.Provider,{value:{subtitles,speakers,markIn,currentSubtitleDocumentFilename,currentSubtitleDocumentSourceName,setSubtitles,setSpeakers,setCurrentSubtitleDocumentFilename,processTranscriptionResults:async()=>{},updateSubtitles:async()=>{},flushPendingSubtitleSave:async()=>{}}},React.createElement(Selection));
}
let tree;await act(async()=>{tree=Renderer.create(React.createElement(Provider))});
assert.deepEqual(observer.selection(context),{supported:true,indices:[]});
await act(async()=>pick(1));assert.deepEqual(observer.selection(context),{supported:true,indices:[1]});
await act(async()=>pick(7));assert.deepEqual(observer.selection(context),{supported:false,indices:[]});
await act(async()=>pick(null));assert.deepEqual(observer.selection(context),{supported:true,indices:[]});
assert.deepEqual(observer.selection({...context}),{supported:false,indices:[]});
await act(async()=>tree.unmount());observer.dispose();assert.deepEqual(observer.selection(context),{supported:false,indices:[]});
console.log(`PASS ${hostRelease}: actual React 18 with exact versioned SubtitleList props, empty selection, invalid index/foreign context refusal and disposal; no host/model.`);
