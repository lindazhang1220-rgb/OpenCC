#include "controller_callback.h"
#include <assert.h>
#include <stdint.h>

class Sink final : public ICoreWebView2CreateCoreWebView2ControllerCompletedHandler {
public:
  LONG refs = 1;
  int invocations = 0;
  int* order;
  explicit Sink(int* sequence) : order(sequence) {}
  HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid, void** out) override {
    if (!out) return E_POINTER;
    *out = nullptr;
    if (!IsEqualIID(iid, __uuidof(IUnknown)) &&
        !IsEqualIID(iid, __uuidof(ICoreWebView2CreateCoreWebView2ControllerCompletedHandler))) return E_NOINTERFACE;
    *out = static_cast<ICoreWebView2CreateCoreWebView2ControllerCompletedHandler*>(this);
    AddRef(); return S_OK;
  }
  ULONG STDMETHODCALLTYPE AddRef() override { return static_cast<ULONG>(InterlockedIncrement(&refs)); }
  ULONG STDMETHODCALLTYPE Release() override { return static_cast<ULONG>(InterlockedDecrement(&refs)); }
  HRESULT STDMETHODCALLTYPE Invoke(HRESULT, ICoreWebView2Controller*) override {
    ++invocations; *order = *order * 10 + 2; return S_FALSE;
  }
};
static void observe(ICoreWebView2Controller*, void* context) {
  auto order = static_cast<int*>(context); *order = *order * 10 + 1;
}
int main() {
  int order = 0; Sink sink(&order);
  ICoreWebView2CreateCoreWebView2ControllerCompletedHandler* wrapper = nullptr;
  assert(OpenCC_WrapControllerCallback(nullptr, observe, &order, &wrapper) == E_INVALIDARG);
  assert(OpenCC_WrapControllerCallback(&sink, observe, &order, &wrapper) == S_OK && sink.refs == 2);
  void* identity = nullptr;
  assert(wrapper->QueryInterface(__uuidof(IUnknown), &identity) == S_OK && identity == static_cast<IUnknown*>(&sink));
  static_cast<IUnknown*>(identity)->Release();
  auto controller = reinterpret_cast<ICoreWebView2Controller*>(uintptr_t{1});
  assert(wrapper->Invoke(S_OK, controller) == S_FALSE && order == 12 && sink.invocations == 1);
  order = 0; assert(wrapper->Invoke(E_FAIL, nullptr) == S_FALSE && order == 2 && sink.invocations == 2);
  assert(wrapper->Release() == 0 && sink.refs == 1);
}
