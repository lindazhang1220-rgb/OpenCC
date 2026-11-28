#include "environment_callback.h"
#include <assert.h>
#include <stdint.h>
static const IID extraIid={0x11223344,0x5566,0x7788,{1,2,3,4,5,6,7,8}};

class Sink final : public ICoreWebView2CreateCoreWebView2ControllerCompletedHandler {
 public:
  LONG refs=1; int* sequence; explicit Sink(int* s):sequence(s){}
  HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid,void** out) override { if(!out)return E_POINTER; *out=nullptr; if(!IsEqualIID(iid,__uuidof(IUnknown))&&!IsEqualIID(iid,__uuidof(ICoreWebView2CreateCoreWebView2ControllerCompletedHandler)))return E_NOINTERFACE; *out=this;AddRef();return S_OK; }
  ULONG STDMETHODCALLTYPE AddRef() override{return static_cast<ULONG>(InterlockedIncrement(&refs));}
  ULONG STDMETHODCALLTYPE Release() override{return static_cast<ULONG>(InterlockedDecrement(&refs));}
  HRESULT STDMETHODCALLTYPE Invoke(HRESULT,ICoreWebView2Controller*) override{*sequence=*sequence*10+2;return S_FALSE;}
};
class FakeEnvironment final : public ICoreWebView2Environment10 {
 public:
  LONG refs=1; int baseCalls=0, optionCalls=0; bool supports10=true;
  HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid,void** out) override {
    if(!out)return E_POINTER;*out=nullptr;
    if(!IsEqualIID(iid,__uuidof(IUnknown))&&!IsEqualIID(iid,__uuidof(ICoreWebView2Environment))&&!IsEqualIID(iid,extraIid)&&!(supports10&&IsEqualIID(iid,__uuidof(ICoreWebView2Environment10))))return E_NOINTERFACE;
    *out=static_cast<ICoreWebView2Environment10*>(this);AddRef();return S_OK;
  }
  ULONG STDMETHODCALLTYPE AddRef() override{return static_cast<ULONG>(InterlockedIncrement(&refs));}
  ULONG STDMETHODCALLTYPE Release() override{return static_cast<ULONG>(InterlockedDecrement(&refs));}
  HRESULT STDMETHODCALLTYPE CreateCoreWebView2Controller(HWND,ICoreWebView2CreateCoreWebView2ControllerCompletedHandler* h) override{++baseCalls;return h?h->Invoke(S_OK,reinterpret_cast<ICoreWebView2Controller*>(uintptr_t{1})):E_INVALIDARG;}
  HRESULT STDMETHODCALLTYPE CreateCoreWebView2ControllerWithOptions(HWND,ICoreWebView2ControllerOptions*,ICoreWebView2CreateCoreWebView2ControllerCompletedHandler* h) override{++optionCalls;return h?h->Invoke(S_OK,reinterpret_cast<ICoreWebView2Controller*>(uintptr_t{1})):E_INVALIDARG;}
#define STUB(name,params) HRESULT STDMETHODCALLTYPE name params override {return E_NOTIMPL;}
  STUB(CreateWebResourceResponse,(IStream*,int,LPCWSTR,LPCWSTR,ICoreWebView2WebResourceResponse**))
  STUB(get_BrowserVersionString,(LPWSTR*))
  STUB(add_NewBrowserVersionAvailable,(ICoreWebView2NewBrowserVersionAvailableEventHandler*,EventRegistrationToken*))
  STUB(remove_NewBrowserVersionAvailable,(EventRegistrationToken))
  STUB(CreateWebResourceRequest,(LPCWSTR,LPCWSTR,IStream*,LPCWSTR,ICoreWebView2WebResourceRequest**))
  STUB(CreateCoreWebView2CompositionController,(HWND,ICoreWebView2CreateCoreWebView2CompositionControllerCompletedHandler*))
  STUB(CreateCoreWebView2PointerInfo,(ICoreWebView2PointerInfo**))
  STUB(GetAutomationProviderForWindow,(HWND,IUnknown**))
  STUB(add_BrowserProcessExited,(ICoreWebView2BrowserProcessExitedEventHandler*,EventRegistrationToken*))
  STUB(remove_BrowserProcessExited,(EventRegistrationToken))
  STUB(CreatePrintSettings,(ICoreWebView2PrintSettings**))
  STUB(get_UserDataFolder,(LPWSTR*))
  STUB(add_ProcessInfosChanged,(ICoreWebView2ProcessInfosChangedEventHandler*,EventRegistrationToken*))
  STUB(remove_ProcessInfosChanged,(EventRegistrationToken))
  STUB(GetProcessInfos,(ICoreWebView2ProcessInfoCollection**))
  STUB(CreateContextMenuItem,(LPCWSTR,IStream*,COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND,ICoreWebView2ContextMenuItem**))
  STUB(CreateCoreWebView2ControllerOptions,(ICoreWebView2ControllerOptions**))
  STUB(CreateCoreWebView2CompositionControllerWithOptions,(HWND,ICoreWebView2ControllerOptions*,ICoreWebView2CreateCoreWebView2CompositionControllerCompletedHandler*))
#undef STUB
};
static void observed(ICoreWebView2Controller*,void* c){auto sequence=static_cast<int*>(c);*sequence=*sequence*10+1;}
class EnvironmentSink final : public ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler {
 public:
  LONG refs=1; Sink* sink; HRESULT last=S_OK; int calls=0;
  explicit EnvironmentSink(Sink* s):sink(s){}
  HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid,void** out) override{if(!out)return E_POINTER;*out=nullptr;if(!IsEqualIID(iid,__uuidof(IUnknown))&&!IsEqualIID(iid,__uuidof(ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler)))return E_NOINTERFACE;*out=this;AddRef();return S_OK;}
  ULONG STDMETHODCALLTYPE AddRef() override{return static_cast<ULONG>(InterlockedIncrement(&refs));}
  ULONG STDMETHODCALLTYPE Release() override{return static_cast<ULONG>(InterlockedDecrement(&refs));}
  HRESULT STDMETHODCALLTYPE Invoke(HRESULT code,ICoreWebView2Environment* env) override{last=code;++calls;return env?env->CreateCoreWebView2Controller(nullptr,sink):S_FALSE;}
};
int main(){
  int sequence=0; FakeEnvironment native; Sink sink(&sequence); ICoreWebView2Environment* proxy=nullptr;
  assert(OpenCC_WrapEnvironment(&native,observed,&sequence,&proxy)==S_OK&&native.refs==2);
  assert(proxy->CreateCoreWebView2Controller(nullptr,&sink)==S_FALSE&&sequence==12&&native.baseCalls==1&&sink.refs==1);
  ICoreWebView2Environment10* ten=nullptr;assert(proxy->QueryInterface(__uuidof(ICoreWebView2Environment10),reinterpret_cast<void**>(&ten))==S_OK);
  sequence=0;assert(ten->CreateCoreWebView2ControllerWithOptions(nullptr,nullptr,&sink)==S_FALSE&&sequence==12&&native.optionCalls==1);
  IUnknown* identity=nullptr;assert(ten->QueryInterface(__uuidof(IUnknown),reinterpret_cast<void**>(&identity))==S_OK&&identity==static_cast<IUnknown*>(&native));identity->Release();ten->Release();
  void* unsupported=reinterpret_cast<void*>(uintptr_t{1});assert(proxy->QueryInterface(__uuidof(IMarshal),&unsupported)==E_NOINTERFACE&&unsupported==nullptr);
  void* extra=nullptr;assert(proxy->QueryInterface(extraIid,&extra)==S_OK&&extra==static_cast<IUnknown*>(&native));static_cast<IUnknown*>(extra)->Release();
  native.supports10=false;ten=nullptr;assert(proxy->QueryInterface(__uuidof(ICoreWebView2Environment10),reinterpret_cast<void**>(&ten))==E_NOINTERFACE&&ten==nullptr);
  assert(proxy->Release()==0&&native.refs==1);
  EnvironmentSink downstream(&sink);ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler* callback=nullptr;
  assert(OpenCC_WrapEnvironmentCallback(&downstream,observed,&sequence,&callback)==S_OK&&downstream.refs==2);
  sequence=0;assert(callback->Invoke(S_OK,&native)==S_FALSE&&sequence==12&&downstream.calls==1&&native.refs==1);
  sequence=0;assert(callback->Invoke(E_FAIL,nullptr)==S_FALSE&&sequence==0&&downstream.calls==2&&downstream.last==E_FAIL);
  assert(callback->Release()==0&&downstream.refs==1);
}
