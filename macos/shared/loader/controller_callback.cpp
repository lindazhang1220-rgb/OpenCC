#include "controller_callback.h"
#include "script_gate.h"
#include <new>

namespace {
PVOID volatile controllerScript=nullptr;
class ControllerCallback final : public ICoreWebView2CreateCoreWebView2ControllerCompletedHandler {
  volatile LONG references_ = 1;
  ICoreWebView2CreateCoreWebView2ControllerCompletedHandler* downstream_;
  OpenCCControllerObserver observer_;
  void* context_;
public:
  ControllerCallback(ICoreWebView2CreateCoreWebView2ControllerCompletedHandler* downstream,
                     OpenCCControllerObserver observer, void* context)
      : downstream_(downstream), observer_(observer), context_(context) { downstream_->AddRef(); }
  ~ControllerCallback() { downstream_->Release(); }
  HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid, void** out) override {
    if (!out) return E_POINTER;
    *out = nullptr;
    if (IsEqualIID(iid, __uuidof(IUnknown))) return downstream_->QueryInterface(iid,out);
    if (IsEqualIID(iid, __uuidof(ICoreWebView2CreateCoreWebView2ControllerCompletedHandler))) {
      *out = static_cast<ICoreWebView2CreateCoreWebView2ControllerCompletedHandler*>(this);
      AddRef();
      return S_OK;
    }
    return downstream_->QueryInterface(iid,out);
  }
  ULONG STDMETHODCALLTYPE AddRef() override { return static_cast<ULONG>(InterlockedIncrement(&references_)); }
  ULONG STDMETHODCALLTYPE Release() override {
    auto n = InterlockedDecrement(&references_);
    if (!n) delete this;
    return static_cast<ULONG>(n);
  }
  HRESULT STDMETHODCALLTYPE Invoke(HRESULT code, ICoreWebView2Controller* controller) override {
    if (SUCCEEDED(code) && controller && observer_) observer_(controller, context_);
    auto script=static_cast<LPCWSTR>(InterlockedCompareExchangePointer(&controllerScript,nullptr,nullptr));
    if(script)return OpenCC_QueueInitialScript(downstream_,code,controller,script,nullptr,nullptr);
    return downstream_->Invoke(code, controller);
  }
};
}

void OpenCC_SetControllerScript(LPCWSTR script) {
  InterlockedExchangePointer(&controllerScript,const_cast<LPWSTR>(script));
}

HRESULT OpenCC_WrapControllerCallback(
    ICoreWebView2CreateCoreWebView2ControllerCompletedHandler* downstream,
    OpenCCControllerObserver observer, void* context,
    ICoreWebView2CreateCoreWebView2ControllerCompletedHandler** result) {
  if (!result) return E_POINTER;
  *result = nullptr;
  if (!downstream) return E_INVALIDARG;
  auto callback = new (std::nothrow) ControllerCallback(downstream, observer, context);
  if (!callback) return E_OUTOFMEMORY;
  *result = callback;
  return S_OK;
}
