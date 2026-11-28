#include "environment_callback.h"
#include <wrl/client.h>
#include <new>
using Microsoft::WRL::ComPtr;

namespace {
class EnvironmentCallback final : public ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler {
  volatile LONG references_=1;
  ComPtr<ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler> downstream_;
  OpenCCControllerObserver observer_; void* context_;
public:
  EnvironmentCallback(ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler* d,OpenCCControllerObserver o,void* c)
    : downstream_(d),observer_(o),context_(c) {}
  HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid,void** out) override {
    if(!out)return E_POINTER;*out=nullptr;
    if(IsEqualIID(iid,__uuidof(IUnknown)))return downstream_->QueryInterface(iid,out);
    if(!IsEqualIID(iid,__uuidof(ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler)))return downstream_->QueryInterface(iid,out);
    *out=static_cast<ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler*>(this);AddRef();return S_OK;
  }
  ULONG STDMETHODCALLTYPE AddRef() override{return static_cast<ULONG>(InterlockedIncrement(&references_));}
  ULONG STDMETHODCALLTYPE Release() override{auto n=InterlockedDecrement(&references_);if(!n)delete this;return static_cast<ULONG>(n);}
  HRESULT STDMETHODCALLTYPE Invoke(HRESULT code,ICoreWebView2Environment* environment) override {
    if(FAILED(code)||!environment)return downstream_->Invoke(code,environment);
    ComPtr<ICoreWebView2Environment> proxy;
    HRESULT hr=OpenCC_WrapEnvironment(environment,observer_,context_,proxy.GetAddressOf());
    if(FAILED(hr))return downstream_->Invoke(hr,nullptr);
    return downstream_->Invoke(code,proxy.Get());
  }
};
}
HRESULT OpenCC_WrapEnvironmentCallback(ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler* downstream,OpenCCControllerObserver observer,void* context,ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler** result){
  if(!result)return E_POINTER;*result=nullptr;if(!downstream)return E_INVALIDARG;
  auto p=new(std::nothrow) EnvironmentCallback(downstream,observer,context);if(!p)return E_OUTOFMEMORY;*result=p;return S_OK;
}
