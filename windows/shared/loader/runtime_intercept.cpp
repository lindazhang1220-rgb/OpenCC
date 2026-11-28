#include "runtime_intercept.h"
#include <wrl/client.h>
#include <string.h>
using Microsoft::WRL::ComPtr;
namespace {
// Signature checked against the pinned WebView2LoaderStatic.lib x64 disassembly.
using CreateInternal = HRESULT (WINAPI*)(bool,int,LPCWSTR,IUnknown*,ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler*);
PVOID volatile originalCreate=nullptr;
OpenCCControllerObserver runtimeObserver=nullptr;
void* runtimeContext=nullptr;
LPCWSTR runtimeScript=nullptr;
SRWLOCK runtimeLock=SRWLOCK_INIT;
HRESULT WINAPI wrappedCreate(bool check,int type,LPCWSTR data,IUnknown* options,ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler* downstream){
  AcquireSRWLockShared(&runtimeLock);
  auto real=reinterpret_cast<CreateInternal>(InterlockedCompareExchangePointer(&originalCreate,nullptr,nullptr));
  auto observer=runtimeObserver;auto context=runtimeContext;
  ReleaseSRWLockShared(&runtimeLock);
  if(!real)return E_UNEXPECTED;
  if(!downstream)return real(check,type,data,options,downstream);
  ComPtr<ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler> callback;
  HRESULT hr=OpenCC_WrapEnvironmentCallback(downstream,observer,context,callback.GetAddressOf());
  return FAILED(hr)?real(check,type,data,options,downstream):real(check,type,data,options,callback.Get());
}
}
FARPROC OpenCC_ResolveRuntime(HMODULE module,LPCSTR name,OpenCCGetProcAddress real,
                              OpenCCAllowedModule verifier,OpenCCControllerObserver observer,
                              void* context,LPCWSTR script){
  if(!real)return nullptr;
  FARPROC target=real(module,name);
  if(!target||!name||reinterpret_cast<ULONG_PTR>(name)<=0xffff||
     strcmp(name,"CreateWebViewEnvironmentWithOptionsInternal")!=0||!verifier||!script||!verifier(module))return target;
  // This prototype supports one runtime and one bootstrap per process.
  AcquireSRWLockExclusive(&runtimeLock);
  PVOID prior=InterlockedCompareExchangePointer(&originalCreate,nullptr,nullptr);
  if(prior&&(prior!=reinterpret_cast<PVOID>(target)||runtimeObserver!=observer||runtimeContext!=context||runtimeScript!=script)){
    ReleaseSRWLockExclusive(&runtimeLock);return target;
  }
  if(!prior){runtimeObserver=observer;runtimeContext=context;runtimeScript=script;OpenCC_SetControllerScript(script);
    InterlockedExchangePointer(&originalCreate,reinterpret_cast<PVOID>(target));}
  ReleaseSRWLockExclusive(&runtimeLock);
  return reinterpret_cast<FARPROC>(wrappedCreate);
}
