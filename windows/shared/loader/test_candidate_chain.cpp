#include "runtime_intercept.h"
#include "host_bridge.h"
#include <oleauto.h>
#include <assert.h>
#include <stdint.h>
#include <wchar.h>

struct FakeCore{void** table;LONG refs=1;IDispatch* bridge=nullptr;int scripts=0;};
struct FakeController{void** table;LONG refs=1;FakeCore* core;};
static ULONG STDMETHODCALLTYPE coreAdd(FakeCore* c){return static_cast<ULONG>(InterlockedIncrement(&c->refs));}
static ULONG STDMETHODCALLTYPE coreDrop(FakeCore* c){return static_cast<ULONG>(InterlockedDecrement(&c->refs));}
static ULONG STDMETHODCALLTYPE ctrlAdd(FakeController* c){return static_cast<ULONG>(InterlockedIncrement(&c->refs));}
static ULONG STDMETHODCALLTYPE ctrlDrop(FakeController* c){return static_cast<ULONG>(InterlockedDecrement(&c->refs));}
static HRESULT STDMETHODCALLTYPE ctrlGet(FakeController* c,ICoreWebView2** out){coreAdd(c->core);*out=reinterpret_cast<ICoreWebView2*>(c->core);return S_OK;}
static HRESULT STDMETHODCALLTYPE addObject(FakeCore* c,LPCWSTR name,VARIANT* object){assert(wcscmp(name,L"opencc")==0&&object->vt==VT_DISPATCH);c->bridge=object->pdispVal;c->bridge->AddRef();return S_OK;}
static HRESULT STDMETHODCALLTYPE addScript(FakeCore* c,LPCWSTR script,ICoreWebView2AddScriptToExecuteOnDocumentCreatedCompletedHandler* callback){assert(c->bridge&&wcscmp(script,L"fixture bootstrap")==0);++c->scripts;assert(callback->Invoke(S_OK,L"script-id")==S_OK);return S_OK;}
class FakeEnvironment final : public ICoreWebView2Environment{
 public:LONG refs=1;FakeController* controller;explicit FakeEnvironment(FakeController* c):controller(c){}
  HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid,void** out) override{if(!out)return E_POINTER;*out=nullptr;if(!IsEqualIID(iid,__uuidof(IUnknown))&&!IsEqualIID(iid,__uuidof(ICoreWebView2Environment)))return E_NOINTERFACE;*out=this;AddRef();return S_OK;}
  ULONG STDMETHODCALLTYPE AddRef() override{return static_cast<ULONG>(InterlockedIncrement(&refs));}ULONG STDMETHODCALLTYPE Release() override{return static_cast<ULONG>(InterlockedDecrement(&refs));}
  HRESULT STDMETHODCALLTYPE CreateCoreWebView2Controller(HWND,ICoreWebView2CreateCoreWebView2ControllerCompletedHandler* cb) override{return cb->Invoke(S_OK,reinterpret_cast<ICoreWebView2Controller*>(controller));}
  HRESULT STDMETHODCALLTYPE CreateWebResourceResponse(IStream*,int,LPCWSTR,LPCWSTR,ICoreWebView2WebResourceResponse**) override{return E_NOTIMPL;}
  HRESULT STDMETHODCALLTYPE get_BrowserVersionString(LPWSTR*) override{return E_NOTIMPL;}
  HRESULT STDMETHODCALLTYPE add_NewBrowserVersionAvailable(ICoreWebView2NewBrowserVersionAvailableEventHandler*,EventRegistrationToken*) override{return E_NOTIMPL;}
  HRESULT STDMETHODCALLTYPE remove_NewBrowserVersionAvailable(EventRegistrationToken) override{return E_NOTIMPL;}
};
class ControllerSink final : public ICoreWebView2CreateCoreWebView2ControllerCompletedHandler{
 public:LONG refs=1;int calls=0;
  HRESULT STDMETHODCALLTYPE QueryInterface(REFIID,void**) override{return E_NOINTERFACE;}
  ULONG STDMETHODCALLTYPE AddRef() override{return static_cast<ULONG>(InterlockedIncrement(&refs));}ULONG STDMETHODCALLTYPE Release() override{return static_cast<ULONG>(InterlockedDecrement(&refs));}
  HRESULT STDMETHODCALLTYPE Invoke(HRESULT hr,ICoreWebView2Controller* c) override{assert(hr==S_OK&&c);++calls;return S_OK;}
};
class EnvironmentSink final : public ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler{
 public:LONG refs=1;ControllerSink* sink;explicit EnvironmentSink(ControllerSink* s):sink(s){}
  HRESULT STDMETHODCALLTYPE QueryInterface(REFIID,void**) override{return E_NOINTERFACE;}
  ULONG STDMETHODCALLTYPE AddRef() override{return static_cast<ULONG>(InterlockedIncrement(&refs));}ULONG STDMETHODCALLTYPE Release() override{return static_cast<ULONG>(InterlockedDecrement(&refs));}
  HRESULT STDMETHODCALLTYPE Invoke(HRESULT hr,ICoreWebView2Environment* env) override{assert(hr==S_OK&&env);return env->CreateCoreWebView2Controller(nullptr,sink);}
};
static FakeEnvironment* source=nullptr;
static HRESULT WINAPI create(bool,int,LPCWSTR,IUnknown*,ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler* cb){return cb->Invoke(S_OK,source);}
static FARPROC WINAPI resolve(HMODULE,LPCSTR){return reinterpret_cast<FARPROC>(create);}
static bool allow(HMODULE){return true;}
int main(){
  void* coreTable[50]={};coreTable[1]=reinterpret_cast<void*>(coreAdd);coreTable[2]=reinterpret_cast<void*>(coreDrop);coreTable[27]=reinterpret_cast<void*>(addScript);coreTable[49]=reinterpret_cast<void*>(addObject);
  void* controllerTable[26]={};controllerTable[1]=reinterpret_cast<void*>(ctrlAdd);controllerTable[2]=reinterpret_cast<void*>(ctrlDrop);controllerTable[25]=reinterpret_cast<void*>(ctrlGet);
  FakeCore core{coreTable};FakeController controller{controllerTable,1,&core};FakeEnvironment env(&controller);source=&env;ControllerSink cs;EnvironmentSink es(&cs);
  static constexpr wchar_t script[]=L"fixture bootstrap";
  auto fn=reinterpret_cast<decltype(&create)>(OpenCC_ResolveRuntime(reinterpret_cast<HMODULE>(uintptr_t{1}),"CreateWebViewEnvironmentWithOptionsInternal",resolve,allow,OpenCC_AddHostBridge,GetModuleHandleW(nullptr),script));
  assert(fn&&fn!=create);assert(fn(true,0,nullptr,nullptr,&es)==S_OK);
  assert(core.scripts==1&&core.bridge&&cs.calls==1&&core.refs==1&&controller.refs==1&&env.refs==1&&es.refs==1&&cs.refs==1);
  core.bridge->Release();OpenCC_SetControllerScript(nullptr);
}
