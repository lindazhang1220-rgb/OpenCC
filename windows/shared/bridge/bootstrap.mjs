import {entryFailureMessage} from './entry-locale.mjs';
import {installContextObserver} from './context-observer.mjs';
import {createEntry} from './entry.mjs';
import {createHostRuntime} from './host-runtime.mjs';
import {startDesktopAutoSubs} from './desktop-receiver.mjs';

// Installed only after a pinned host and local WebView2 runtime are verified.
// Native host-object code independently verifies the currently loaded origin.
(() => {
  try {
    const hostRelease=__OPENCC_HOST_RELEASE__;
    const {protocol,hostname}=window.location;
    if (!((protocol==='http:'||protocol==='https:')&&hostname==='tauri.localhost') &&
        !(protocol==='tauri:'&&hostname==='localhost')) return;
    const native=window.chrome?.webview?.hostObjects?.opencc;
    if (!native) return;
    let media=null,context=null,panel=null,probe=null,sessionId=null,runtime=null,timer=null,polling=false,opening=false;
    const makeSession=()=>[...crypto.getRandomValues(new Uint8Array(16))].map(v=>v.toString(16).padStart(2,'0')).join('');
    const runtimeFor=id=>createHostRuntime({hostRelease,sessionId:id,getContext:()=>context,getPresentation:()=>observer.presentation(),getMedia:()=>media,getPanel:()=>panel,getMediaControl:current=>observer.mediaControl(current),getSourceOwner:current=>observer.sourceOwner(current),getSelection:current=>observer.selection(current),getSelectionDispatch:current=>observer.selectionDispatch(current),getSourceDispatch:(current,allowMissing)=>observer.sourceDispatch(current,allowMissing),getSourceReady:(current,allowMissing)=>observer.sourceReady(current,allowMissing),invoke:(...args)=>window.__TAURI_INTERNALS__.invoke(...args)});
    const pump=async()=>{
      if(polling||!runtime)return;polling=true;
      try{
        const raw=await native.Poll();
        if(raw){const request=JSON.parse(raw);const result=await runtime.handle(request);await native.Reply(JSON.stringify(result));}
      }catch(error){console.warn('OpenCC host channel closed',String(error));clearInterval(timer);timer=null;sessionId=null;runtime=null;}
      finally{polling=false;}
    };
    const entry=createEntry(document, async current => {
      if(opening)return;opening=true;
      const nextSession=sessionId??makeSession();
      const snapshot={source:'AutoSubs',filename:current.currentSubtitleDocumentFilename,
        sourceName:current.currentSubtitleDocumentSourceName ?? null,markIn:current.markIn ?? 0,
        subtitles:current.subtitles,speakers:current.speakers,media,sessionId:nextSession,providerProbe:probe,presentation:observer.presentation()};
      try {
        const json=JSON.stringify(snapshot);
        await native.Open(json);
        if(!sessionId){sessionId=nextSession;runtime=runtimeFor(sessionId);timer=setInterval(pump,50);}
      } catch(error) { console.warn('OpenCC entry failed',String(error));window.alert(entryFailureMessage(observer.presentation())); }
      finally{opening=false;}
    });
    const observer=installContextObserver(window, value => {context=value;entry.update(value);},{hostRelease,onMedia:value=>{media=value;},onPanel:value=>{panel=value;},onProbe:value=>{probe=value;}});
    const desktop=makeSession();
    const stopDesktop=hostRelease==='3.11.0'?startDesktopAutoSubs(desktop,runtimeFor(desktop),
      data=>native.DesktopPoll(data),data=>native.DesktopReply(data)):()=>{};
    window.addEventListener('pagehide',()=>{if(timer)clearInterval(timer);stopDesktop();entry.dispose();observer.dispose();},{once:true});
  } catch (error) { console.warn('OpenCC entry unavailable',String(error)); }
})();
