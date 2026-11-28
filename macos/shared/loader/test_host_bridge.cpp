#include "host_bridge.h"
#include <oleauto.h>
#include <assert.h>
#include <wchar.h>

struct FakeCore {void** table;LONG refs=1;IDispatch* bridge=nullptr;LPCWSTR origin=L"https://evil.invalid/";};
struct FakeController {void** table;LONG refs=1;FakeCore* core;};
static ULONG STDMETHODCALLTYPE coreAddRef(FakeCore* p){return static_cast<ULONG>(InterlockedIncrement(&p->refs));}
static ULONG STDMETHODCALLTYPE coreRelease(FakeCore* p){return static_cast<ULONG>(InterlockedDecrement(&p->refs));}
static HRESULT STDMETHODCALLTYPE source(FakeCore* p,LPWSTR* out){size_t bytes=(wcslen(p->origin)+1)*sizeof(wchar_t);*out=static_cast<LPWSTR>(CoTaskMemAlloc(bytes));memcpy(*out,p->origin,bytes);return S_OK;}
static HRESULT STDMETHODCALLTYPE addObject(FakeCore* p,LPCWSTR name,VARIANT* v){assert(wcscmp(name,L"opencc")==0&&v->vt==VT_DISPATCH);p->bridge=v->pdispVal;p->bridge->AddRef();return S_OK;}
static HRESULT STDMETHODCALLTYPE core(FakeController* p,ICoreWebView2** out){coreAddRef(p->core);*out=reinterpret_cast<ICoreWebView2*>(p->core);return S_OK;}
int main(){
  void* cv[50]={};cv[1]=reinterpret_cast<void*>(coreAddRef);cv[2]=reinterpret_cast<void*>(coreRelease);cv[4]=reinterpret_cast<void*>(source);cv[49]=reinterpret_cast<void*>(addObject);
  void* wv[26]={};wv[25]=reinterpret_cast<void*>(core);
  FakeCore c{cv};FakeController w{wv,1,&c};OpenCC_AddHostBridge(reinterpret_cast<ICoreWebView2Controller*>(&w),GetModuleHandleW(nullptr));assert(c.bridge&&c.refs==1);
  wchar_t eventName[100];swprintf_s(eventName,L"Local\\OpenCCContextTest-%lu",static_cast<unsigned long>(GetCurrentProcessId()));
  HANDLE event=CreateEventW(nullptr,TRUE,FALSE,eventName);assert(event);
  wchar_t replyEventName[110];swprintf_s(replyEventName,L"%s-reply",eventName);HANDLE replyEvent=CreateEventW(nullptr,TRUE,FALSE,replyEventName);assert(replyEvent);
  VARIANT argument;VariantInit(&argument);argument.vt=VT_BSTR;argument.bstrVal=SysAllocString(eventName);assert(argument.bstrVal);
  DISPPARAMS parameters{&argument,nullptr,1,0};
  assert(c.bridge->Invoke(1,IID_NULL,0,DISPATCH_METHOD,&parameters,nullptr,nullptr,nullptr)==E_ACCESSDENIED);
  c.origin=L"https://tauri.localhost/";
  assert(c.bridge->Invoke(1,IID_NULL,0,DISPATCH_METHOD,&parameters,nullptr,nullptr,nullptr)==S_OK);
  assert(WaitForSingleObject(event,5000)==WAIT_OBJECT_0);
  DISPPARAMS noArguments{};VARIANT frame;VariantInit(&frame);
  assert(c.bridge->Invoke(2,IID_NULL,0,DISPATCH_METHOD,&noArguments,&frame,nullptr,nullptr)==S_OK&&frame.vt==VT_BSTR&&wcscmp(frame.bstrVal,L"{\"kind\":\"request\"}")==0);VariantClear(&frame);
  VariantClear(&argument);argument.vt=VT_BSTR;argument.bstrVal=SysAllocString(L"{\"status\":\"ok\"}");
  assert(c.bridge->Invoke(3,IID_NULL,0,DISPATCH_METHOD,&parameters,nullptr,nullptr,nullptr)==S_OK);
  assert(WaitForSingleObject(replyEvent,5000)==WAIT_OBJECT_0);
  VariantClear(&argument);CloseHandle(event);CloseHandle(replyEvent);c.bridge->Release();assert(c.refs==1);
}
