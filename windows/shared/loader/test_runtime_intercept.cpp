#include "runtime_intercept.h"
#include <assert.h>
#include <stdint.h>
#include <string.h>
using CreateInternal=HRESULT(WINAPI*)(bool,int,LPCWSTR,IUnknown*,ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler*);
class Sink final : public ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler {
 public:LONG refs=1;int calls=0;
  HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid,void** out) override{if(!out)return E_POINTER;*out=nullptr;if(!IsEqualIID(iid,__uuidof(IUnknown))&&!IsEqualIID(iid,__uuidof(ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler)))return E_NOINTERFACE;*out=this;AddRef();return S_OK;}
  ULONG STDMETHODCALLTYPE AddRef() override{return static_cast<ULONG>(InterlockedIncrement(&refs));}
  ULONG STDMETHODCALLTYPE Release() override{return static_cast<ULONG>(InterlockedDecrement(&refs));}
  HRESULT STDMETHODCALLTYPE Invoke(HRESULT code,ICoreWebView2Environment* environment) override{assert(code==E_FAIL&&!environment);++calls;return S_FALSE;}
};
static Sink* expected=nullptr;
static HRESULT WINAPI create(bool check,int type,LPCWSTR data,IUnknown* options,ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler* cb){
  assert(check&&type==42&&wcscmp(data,L"data")==0&&!options&&cb&&cb!=expected);return cb->Invoke(E_FAIL,nullptr);
}
static FARPROC WINAPI get(HMODULE,LPCSTR){return reinterpret_cast<FARPROC>(create);}
static bool allowed(HMODULE module){return module==reinterpret_cast<HMODULE>(uintptr_t{1});}
int main(){
  auto module=reinterpret_cast<HMODULE>(uintptr_t{1});auto other=reinterpret_cast<HMODULE>(uintptr_t{2});
  const char* name="CreateWebViewEnvironmentWithOptionsInternal";static constexpr wchar_t script[]=L"fixture";
  assert(OpenCC_ResolveRuntime(module,"different",get,allowed,nullptr,nullptr,script)==reinterpret_cast<FARPROC>(create));
  assert(OpenCC_ResolveRuntime(other,name,get,allowed,nullptr,nullptr,script)==reinterpret_cast<FARPROC>(create));
  assert(OpenCC_ResolveRuntime(module,reinterpret_cast<LPCSTR>(uintptr_t{4}),get,allowed,nullptr,nullptr,script)==reinterpret_cast<FARPROC>(create));
  auto wrapped=reinterpret_cast<CreateInternal>(OpenCC_ResolveRuntime(module,name,get,allowed,nullptr,nullptr,script));
  assert(wrapped!=create);Sink sink;expected=&sink;assert(wrapped(true,42,L"data",nullptr,&sink)==S_FALSE);assert(sink.calls==1&&sink.refs==1);
  OpenCC_SetControllerScript(nullptr);
}
