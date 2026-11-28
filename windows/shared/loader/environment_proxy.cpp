#include "environment_proxy.h"
#include <wrl/client.h>
#include <new>
using Microsoft::WRL::ComPtr;

namespace {
class EnvironmentProxy final : public ICoreWebView2Environment10 {
  volatile LONG references_ = 1;
  ComPtr<ICoreWebView2Environment> native_;
  OpenCCControllerObserver observer_;
  void* context_;
  template<class T> HRESULT get(ComPtr<T>& p) { return native_.As(&p); }
  HRESULT wrap(ICoreWebView2CreateCoreWebView2ControllerCompletedHandler* h,
               ComPtr<ICoreWebView2CreateCoreWebView2ControllerCompletedHandler>& out) {
    if (!h) return E_INVALIDARG;
    return OpenCC_WrapControllerCallback(h, observer_, context_, out.GetAddressOf());
  }
public:
  EnvironmentProxy(ICoreWebView2Environment* e, OpenCCControllerObserver o, void* c)
    : native_(e), observer_(o), context_(c) {}
  HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid, void** out) override {
    if (!out) return E_POINTER;
    *out = nullptr;
    if (IsEqualIID(iid, __uuidof(IUnknown))) return native_->QueryInterface(iid,out);
    bool supported = IsEqualIID(iid, __uuidof(ICoreWebView2Environment));
    const IID* versions[] = { &__uuidof(ICoreWebView2Environment2), &__uuidof(ICoreWebView2Environment3),
      &__uuidof(ICoreWebView2Environment4), &__uuidof(ICoreWebView2Environment5), &__uuidof(ICoreWebView2Environment6),
      &__uuidof(ICoreWebView2Environment7), &__uuidof(ICoreWebView2Environment8), &__uuidof(ICoreWebView2Environment9),
      &__uuidof(ICoreWebView2Environment10) };
    for (const IID* version : versions) if (IsEqualIID(iid, *version)) {
      ComPtr<IUnknown> probe;
      supported = SUCCEEDED(native_->QueryInterface(iid, reinterpret_cast<void**>(probe.GetAddressOf())));
      break;
    }
    if (!supported) return native_->QueryInterface(iid,out);
    *out = static_cast<ICoreWebView2Environment10*>(this); AddRef(); return S_OK;
  }
  ULONG STDMETHODCALLTYPE AddRef() override { return static_cast<ULONG>(InterlockedIncrement(&references_)); }
  ULONG STDMETHODCALLTYPE Release() override { auto n=InterlockedDecrement(&references_); if(!n) delete this; return static_cast<ULONG>(n); }
  HRESULT STDMETHODCALLTYPE CreateCoreWebView2Controller(HWND w, ICoreWebView2CreateCoreWebView2ControllerCompletedHandler* h) override {
    if (!h) return native_->CreateCoreWebView2Controller(w,h);
    ComPtr<ICoreWebView2CreateCoreWebView2ControllerCompletedHandler> c; HRESULT hr=wrap(h,c); return FAILED(hr)?hr:native_->CreateCoreWebView2Controller(w,c.Get());
  }
  HRESULT STDMETHODCALLTYPE CreateWebResourceResponse(IStream* s,int c,LPCWSTR r,LPCWSTR h,ICoreWebView2WebResourceResponse** v) override { return native_->CreateWebResourceResponse(s,c,r,h,v); }
  HRESULT STDMETHODCALLTYPE get_BrowserVersionString(LPWSTR* v) override { return native_->get_BrowserVersionString(v); }
  HRESULT STDMETHODCALLTYPE add_NewBrowserVersionAvailable(ICoreWebView2NewBrowserVersionAvailableEventHandler* h,EventRegistrationToken* t) override { return native_->add_NewBrowserVersionAvailable(h,t); }
  HRESULT STDMETHODCALLTYPE remove_NewBrowserVersionAvailable(EventRegistrationToken t) override { return native_->remove_NewBrowserVersionAvailable(t); }
#define ENV_FORWARD(N, method, params, args) HRESULT STDMETHODCALLTYPE method params override { ComPtr<ICoreWebView2Environment##N> p; HRESULT hr=get(p); return FAILED(hr)?hr:p->method args; }
  ENV_FORWARD(2,CreateWebResourceRequest,(LPCWSTR u,LPCWSTR m,IStream* d,LPCWSTR h,ICoreWebView2WebResourceRequest** v),(u,m,d,h,v))
  ENV_FORWARD(3,CreateCoreWebView2CompositionController,(HWND w,ICoreWebView2CreateCoreWebView2CompositionControllerCompletedHandler* h),(w,h))
  ENV_FORWARD(3,CreateCoreWebView2PointerInfo,(ICoreWebView2PointerInfo** v),(v))
  ENV_FORWARD(4,GetAutomationProviderForWindow,(HWND w,IUnknown** v),(w,v))
  ENV_FORWARD(5,add_BrowserProcessExited,(ICoreWebView2BrowserProcessExitedEventHandler* h,EventRegistrationToken* t),(h,t))
  ENV_FORWARD(5,remove_BrowserProcessExited,(EventRegistrationToken t),(t))
  ENV_FORWARD(6,CreatePrintSettings,(ICoreWebView2PrintSettings** v),(v))
  ENV_FORWARD(7,get_UserDataFolder,(LPWSTR* v),(v))
  ENV_FORWARD(8,add_ProcessInfosChanged,(ICoreWebView2ProcessInfosChangedEventHandler* h,EventRegistrationToken* t),(h,t))
  ENV_FORWARD(8,remove_ProcessInfosChanged,(EventRegistrationToken t),(t))
  ENV_FORWARD(8,GetProcessInfos,(ICoreWebView2ProcessInfoCollection** v),(v))
  ENV_FORWARD(9,CreateContextMenuItem,(LPCWSTR l,IStream* s,COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND k,ICoreWebView2ContextMenuItem** v),(l,s,k,v))
  ENV_FORWARD(10,CreateCoreWebView2ControllerOptions,(ICoreWebView2ControllerOptions** v),(v))
  ENV_FORWARD(10,CreateCoreWebView2CompositionControllerWithOptions,(HWND w,ICoreWebView2ControllerOptions* o,ICoreWebView2CreateCoreWebView2CompositionControllerCompletedHandler* h),(w,o,h))
#undef ENV_FORWARD
  HRESULT STDMETHODCALLTYPE CreateCoreWebView2ControllerWithOptions(HWND w,ICoreWebView2ControllerOptions* o,ICoreWebView2CreateCoreWebView2ControllerCompletedHandler* h) override {
    ComPtr<ICoreWebView2Environment10> p; HRESULT hr=get(p); if(FAILED(hr))return hr;
    if(!h)return p->CreateCoreWebView2ControllerWithOptions(w,o,h);
    ComPtr<ICoreWebView2CreateCoreWebView2ControllerCompletedHandler> c; hr=wrap(h,c); return FAILED(hr)?hr:p->CreateCoreWebView2ControllerWithOptions(w,o,c.Get());
  }
};
}
HRESULT OpenCC_WrapEnvironment(ICoreWebView2Environment* environment, OpenCCControllerObserver observer, void* context, ICoreWebView2Environment** result) {
  if(!result)return E_POINTER; *result=nullptr; if(!environment)return E_INVALIDARG;
  auto p=new(std::nothrow) EnvironmentProxy(environment,observer,context); if(!p)return E_OUTOFMEMORY;
  *result=static_cast<ICoreWebView2Environment*>(p); return S_OK;
}
