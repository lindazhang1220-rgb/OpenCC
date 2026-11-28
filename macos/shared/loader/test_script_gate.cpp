#include "script_gate.h"
#include <assert.h>

class Sink final : public ICoreWebView2CreateCoreWebView2ControllerCompletedHandler {
 public:
  LONG refs=1; int calls=0; HRESULT received=E_FAIL;
  HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid,void** out) override{if(!out)return E_POINTER;*out=nullptr;if(!IsEqualIID(iid,__uuidof(IUnknown))&&!IsEqualIID(iid,__uuidof(ICoreWebView2CreateCoreWebView2ControllerCompletedHandler)))return E_NOINTERFACE;*out=this;AddRef();return S_OK;}
  ULONG STDMETHODCALLTYPE AddRef() override{return static_cast<ULONG>(InterlockedIncrement(&refs));}
  ULONG STDMETHODCALLTYPE Release() override{return static_cast<ULONG>(InterlockedDecrement(&refs));}
  HRESULT STDMETHODCALLTYPE Invoke(HRESULT code,ICoreWebView2Controller*) override{++calls;received=code;return S_FALSE;}
};
struct Result {int calls=0;HRESULT code=S_OK;};
static void observe(HRESULT code,void* context){auto p=static_cast<Result*>(context);++p->calls;p->code=code;}
int main(){
  Sink sink;Result result;ICoreWebView2AddScriptToExecuteOnDocumentCreatedCompletedHandler* gate=nullptr;
  assert(OpenCC_CreateScriptGate(&sink,S_OK,nullptr,observe,&result,&gate)==S_OK&&sink.refs==2);
  assert(sink.calls==0);
  assert(gate->Invoke(E_FAIL,nullptr)==S_FALSE&&sink.calls==1&&sink.received==S_OK&&result.calls==1&&result.code==E_FAIL);
  assert(gate->Invoke(S_OK,L"duplicate")==S_OK&&sink.calls==1&&result.calls==1);
  assert(gate->Release()==0&&sink.refs==1);
  assert(OpenCC_QueueInitialScript(&sink,E_FAIL,nullptr,L"x",observe,&result)==S_FALSE&&sink.calls==2&&sink.received==E_FAIL);
  gate=nullptr;assert(OpenCC_CreateScriptGate(&sink,S_OK,nullptr,observe,&result,&gate)==S_OK);
  assert(OpenCC_ArmScriptGateForTest(gate,30)==S_OK);
  const auto deadline=GetTickCount64()+2000;
  while(sink.calls<3&&GetTickCount64()<deadline){
    MsgWaitForMultipleObjects(0,nullptr,FALSE,100,QS_ALLINPUT);MSG message;
    while(PeekMessageW(&message,nullptr,0,0,PM_REMOVE)){TranslateMessage(&message);DispatchMessageW(&message);}
  }
  assert(sink.calls==3&&sink.received==S_OK&&result.code==HRESULT_FROM_WIN32(ERROR_TIMEOUT));
  assert(gate->Invoke(S_OK,L"late")==S_OK&&sink.calls==3);assert(gate->Release()==0&&sink.refs==1);
  gate=nullptr;assert(OpenCC_CreateScriptGate(&sink,S_OK,nullptr,observe,&result,&gate)==S_OK);
  assert(OpenCC_ArmScriptGateForTest(gate,50)==S_OK);assert(gate->Invoke(S_OK,L"ok")==S_FALSE&&sink.calls==4);
  assert(gate->Release()==0&&sink.refs==1);
}
