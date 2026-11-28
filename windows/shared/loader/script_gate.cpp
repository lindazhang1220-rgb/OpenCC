#include "script_gate.h"
#include <wrl/client.h>
#include <new>
using Microsoft::WRL::ComPtr;

namespace {
class ScriptGate;
struct TimerSlot { UINT_PTR id; DWORD thread; ScriptGate* gate; };
TimerSlot timers[32]={};
SRWLOCK timersLock=SRWLOCK_INIT;
void cancelTimer(ScriptGate* gate);
bool armTimer(ScriptGate* gate,unsigned timeoutMs);
class ScriptGate final : public ICoreWebView2AddScriptToExecuteOnDocumentCreatedCompletedHandler {
  volatile LONG references_=1, delivered_=0;
  ComPtr<ICoreWebView2CreateCoreWebView2ControllerCompletedHandler> downstream_;
  ComPtr<ICoreWebView2Controller> controller_;
  ComPtr<ICoreWebView2> core_;
  volatile LONG lateRemoved_=0;
  HRESULT controllerCode_; OpenCCScriptOutcome outcome_; void* context_;
public:
  ScriptGate(ICoreWebView2CreateCoreWebView2ControllerCompletedHandler* d,HRESULT code,
             ICoreWebView2Controller* controller,OpenCCScriptOutcome outcome,void* context)
    : downstream_(d),controller_(controller),controllerCode_(code),outcome_(outcome),context_(context){}
  HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid,void** out) override {
    if(!out)return E_POINTER;*out=nullptr;
    if(!IsEqualIID(iid,__uuidof(IUnknown))&&!IsEqualIID(iid,__uuidof(ICoreWebView2AddScriptToExecuteOnDocumentCreatedCompletedHandler)))return E_NOINTERFACE;
    *out=static_cast<ICoreWebView2AddScriptToExecuteOnDocumentCreatedCompletedHandler*>(this);AddRef();return S_OK;
  }
  ULONG STDMETHODCALLTYPE AddRef() override{return static_cast<ULONG>(InterlockedIncrement(&references_));}
  ULONG STDMETHODCALLTYPE Release() override{auto n=InterlockedDecrement(&references_);if(!n)delete this;return static_cast<ULONG>(n);}
  void setCore(ICoreWebView2* core){core_=core;}
  HRESULT complete(HRESULT result,LPCWSTR scriptId,bool timedOut) {
    const LONG existing=InterlockedCompareExchange(&delivered_,timedOut?2:1,0);
    if(existing!=0){
      if(existing==2 && SUCCEEDED(result) && scriptId && core_ && InterlockedCompareExchange(&lateRemoved_,1,0)==0)
        core_->RemoveScriptToExecuteOnDocumentCreated(scriptId);
      return S_OK;
    }
    cancelTimer(this);
    if(outcome_)outcome_(result,context_);
    return downstream_->Invoke(controllerCode_,controller_.Get());
  }
  HRESULT STDMETHODCALLTYPE Invoke(HRESULT result,LPCWSTR scriptId) override {return complete(result,scriptId,false);}
};
void CALLBACK timerProc(HWND,UINT,UINT_PTR id,DWORD){
  ScriptGate* gate=nullptr; const DWORD thread=GetCurrentThreadId();
  AcquireSRWLockExclusive(&timersLock);
  for(auto& slot:timers)if(slot.id==id&&slot.thread==thread){gate=slot.gate;slot={};break;}
  ReleaseSRWLockExclusive(&timersLock);
  if(gate){KillTimer(nullptr,id);gate->complete(HRESULT_FROM_WIN32(ERROR_TIMEOUT),nullptr,true);gate->Release();}
}
bool armTimer(ScriptGate* gate,unsigned timeoutMs){
  if(!timeoutMs)return false;
  const UINT_PTR id=SetTimer(nullptr,0,timeoutMs,timerProc);if(!id)return false;
  bool installed=false;AcquireSRWLockExclusive(&timersLock);
  for(auto& slot:timers)if(!slot.gate){gate->AddRef();slot={id,GetCurrentThreadId(),gate};installed=true;break;}
  ReleaseSRWLockExclusive(&timersLock);
  if(!installed)KillTimer(nullptr,id);
  return installed;
}
void cancelTimer(ScriptGate* gate){
  UINT_PTR id=0;AcquireSRWLockExclusive(&timersLock);
  for(auto& slot:timers)if(slot.gate==gate && slot.thread==GetCurrentThreadId()){id=slot.id;slot={};break;}
  ReleaseSRWLockExclusive(&timersLock);
  if(id){KillTimer(nullptr,id);gate->Release();}
}
}
HRESULT OpenCC_CreateScriptGate(ICoreWebView2CreateCoreWebView2ControllerCompletedHandler* downstream,
                                HRESULT code,ICoreWebView2Controller* controller,OpenCCScriptOutcome outcome,void* context,
                                ICoreWebView2AddScriptToExecuteOnDocumentCreatedCompletedHandler** result){
  if(!result)return E_POINTER;*result=nullptr;if(!downstream)return E_INVALIDARG;
  auto p=new(std::nothrow) ScriptGate(downstream,code,controller,outcome,context);if(!p)return E_OUTOFMEMORY;*result=p;return S_OK;
}
HRESULT OpenCC_ArmScriptGateForTest(ICoreWebView2AddScriptToExecuteOnDocumentCreatedCompletedHandler* gate,unsigned timeoutMs){
  if(!gate)return E_INVALIDARG;
  // This helper is only for a gate created by OpenCC_CreateScriptGate.
  return armTimer(static_cast<ScriptGate*>(gate),timeoutMs)?S_OK:E_FAIL;
}
HRESULT OpenCC_QueueInitialScript(ICoreWebView2CreateCoreWebView2ControllerCompletedHandler* downstream,
                                  HRESULT code,ICoreWebView2Controller* controller,LPCWSTR script,OpenCCScriptOutcome outcome,void* context){
  if(!downstream)return E_INVALIDARG;
  if(FAILED(code)||!controller||!script)return downstream->Invoke(code,controller);
  ComPtr<ICoreWebView2AddScriptToExecuteOnDocumentCreatedCompletedHandler> gate;
  HRESULT hr=OpenCC_CreateScriptGate(downstream,code,controller,outcome,context,gate.GetAddressOf());
  if(FAILED(hr))return downstream->Invoke(code,controller);
  ComPtr<ICoreWebView2> core;
  hr=controller->get_CoreWebView2(core.GetAddressOf());
  if(SUCCEEDED(hr)&&core){
    auto impl=static_cast<ScriptGate*>(gate.Get());impl->setCore(core.Get());
    if(!armTimer(impl,3000))hr=E_FAIL;
    else hr=core->AddScriptToExecuteOnDocumentCreated(script,gate.Get());
  } else if(SUCCEEDED(hr))hr=E_POINTER;
  if(FAILED(hr))return gate->Invoke(hr,nullptr);
  return S_OK;
}
