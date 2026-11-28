#include "script_gate.h"
#include <assert.h>
#include <string.h>

// Minimal COM-ABI fixture; no browser or AutoSubs process is started.
struct FakeCore { void** vtable; LONG refs=1; ICoreWebView2AddScriptToExecuteOnDocumentCreatedCompletedHandler* pending=nullptr; int removed=0; };
struct FakeController { void** vtable; LONG refs=1; FakeCore* core; };
static ULONG STDMETHODCALLTYPE coreAddRef(FakeCore* p){return static_cast<ULONG>(InterlockedIncrement(&p->refs));}
static ULONG STDMETHODCALLTYPE coreRelease(FakeCore* p){return static_cast<ULONG>(InterlockedDecrement(&p->refs));}
static ULONG STDMETHODCALLTYPE ctrlAddRef(FakeController* p){return static_cast<ULONG>(InterlockedIncrement(&p->refs));}
static ULONG STDMETHODCALLTYPE ctrlRelease(FakeController* p){return static_cast<ULONG>(InterlockedDecrement(&p->refs));}
static HRESULT STDMETHODCALLTYPE getCore(FakeController* p,ICoreWebView2** out){coreAddRef(p->core);*out=reinterpret_cast<ICoreWebView2*>(p->core);return S_OK;}
static HRESULT STDMETHODCALLTYPE addScript(FakeCore* p,LPCWSTR,ICoreWebView2AddScriptToExecuteOnDocumentCreatedCompletedHandler* h){h->AddRef();p->pending=h;return S_OK;}
static HRESULT STDMETHODCALLTYPE removeScript(FakeCore* p,LPCWSTR id){assert(wcscmp(id,L"late-script")==0);++p->removed;return S_OK;}
class Sink final : public ICoreWebView2CreateCoreWebView2ControllerCompletedHandler {
 public:LONG refs=1;int calls=0;
  HRESULT STDMETHODCALLTYPE QueryInterface(REFIID,void**) override{return E_NOINTERFACE;}
  ULONG STDMETHODCALLTYPE AddRef() override{return static_cast<ULONG>(InterlockedIncrement(&refs));}
  ULONG STDMETHODCALLTYPE Release() override{return static_cast<ULONG>(InterlockedDecrement(&refs));}
  HRESULT STDMETHODCALLTYPE Invoke(HRESULT code,ICoreWebView2Controller* controller) override{assert(code==S_OK&&controller);++calls;return S_OK;}
};
int main(){
  void* coreVtable[29]={};coreVtable[1]=reinterpret_cast<void*>(coreAddRef);coreVtable[2]=reinterpret_cast<void*>(coreRelease);coreVtable[27]=reinterpret_cast<void*>(addScript);coreVtable[28]=reinterpret_cast<void*>(removeScript);
  void* controllerVtable[26]={};controllerVtable[1]=reinterpret_cast<void*>(ctrlAddRef);controllerVtable[2]=reinterpret_cast<void*>(ctrlRelease);controllerVtable[25]=reinterpret_cast<void*>(getCore);
  FakeCore core{coreVtable};FakeController controller{controllerVtable,1,&core};Sink sink;
  assert(OpenCC_QueueInitialScript(&sink,S_OK,reinterpret_cast<ICoreWebView2Controller*>(&controller),L"fixture",nullptr,nullptr)==S_OK);
  assert(sink.calls==0&&core.pending);
  const auto deadline=GetTickCount64()+5000;
  while(sink.calls==0&&GetTickCount64()<deadline){MsgWaitForMultipleObjects(0,nullptr,FALSE,100,QS_ALLINPUT);MSG m;while(PeekMessageW(&m,nullptr,0,0,PM_REMOVE)){TranslateMessage(&m);DispatchMessageW(&m);}}
  assert(sink.calls==1);assert(core.pending->Invoke(S_OK,L"late-script")==S_OK);assert(core.removed==1&&sink.calls==1);
  core.pending->Release();core.pending=nullptr;assert(core.refs==1&&controller.refs==1&&sink.refs==1);
}
