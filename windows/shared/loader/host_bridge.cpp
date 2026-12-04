#include "host_bridge.h"
#include "pipe_channel.h"
#include "desktop_receiver.h"
#include <oleauto.h>
#include <wrl/client.h>
#include <new>
#include <stdint.h>
#include <wchar.h>
using Microsoft::WRL::ComPtr;

namespace {
bool localOrigin(ICoreWebView2* core){
  LPWSTR source=nullptr;if(!core||FAILED(core->get_Source(&source))||!source)return false;
  const wchar_t* allowed[]={L"http://tauri.localhost",L"https://tauri.localhost",L"tauri://localhost"};
  bool match=false;for(auto prefix:allowed){size_t n=wcslen(prefix);if(_wcsnicmp(source,prefix,n)==0&&(source[n]==0||source[n]==L'/'||source[n]==L'?'||source[n]==L'#')){match=true;break;}}
  CoTaskMemFree(source);return match;
}
BOOL CALLBACK focusChild(HWND window,LPARAM parameter){
  DWORD pid=0;GetWindowThreadProcessId(window,&pid);
  if(pid==static_cast<DWORD>(parameter)&&IsWindowVisible(window)&&GetWindow(window,GW_OWNER)==nullptr){ShowWindow(window,SW_RESTORE);SetForegroundWindow(window);return FALSE;}
  return TRUE;
}
class HostBridge final : public IDispatch {
  volatile LONG references_=1;
  ICoreWebView2* core_; // WebView owns this object; no owning cycle.
  HMODULE module_; HANDLE child_=nullptr;OpenCCPipeChannel* channel_=nullptr;
  OpenCCDesktopReceiver desktop_;
  HRESULT open(BSTR payload){
    if(!localOrigin(core_))return E_ACCESSDENIED;
    if(!payload)return E_INVALIDARG;
    const UINT chars=SysStringLen(payload);if(!chars||chars>1024*1024)return E_INVALIDARG;
    if(child_&&WaitForSingleObject(child_,0)==WAIT_TIMEOUT){EnumWindows(focusChild,static_cast<LPARAM>(GetProcessId(child_)));return S_OK;}
    if(child_){CloseHandle(child_);child_=nullptr;}delete channel_;channel_=nullptr;
    wchar_t executable[32768];DWORD n=GetModuleFileNameW(module_,executable,static_cast<DWORD>(_countof(executable)));
    if(!n||n>=_countof(executable))return E_FAIL;
    wchar_t* slash=wcsrchr(executable,L'\\');if(!slash)return E_FAIL;slash[1]=0;
    if(wcscat_s(executable,L"opencc\\OpenCC.exe")!=0)return E_FAIL;
    DWORD attributes=GetFileAttributesW(executable);if(attributes==INVALID_FILE_ATTRIBUTES||(attributes&FILE_ATTRIBUTE_DIRECTORY))return HRESULT_FROM_WIN32(ERROR_FILE_NOT_FOUND);
    const DWORD bytes=chars*sizeof(wchar_t);const DWORD total=sizeof(uint32_t)+bytes;
    SECURITY_ATTRIBUTES security{sizeof(security),nullptr,TRUE};
    HANDLE mapping=CreateFileMappingW(INVALID_HANDLE_VALUE,&security,PAGE_READWRITE,0,total,nullptr);if(!mapping)return HRESULT_FROM_WIN32(GetLastError());
    auto view=static_cast<unsigned char*>(MapViewOfFile(mapping,FILE_MAP_WRITE,0,0,total));
    if(!view){DWORD error=GetLastError();CloseHandle(mapping);return HRESULT_FROM_WIN32(error);}
    memcpy(view,&bytes,sizeof(bytes));memcpy(view+sizeof(bytes),payload,bytes);UnmapViewOfFile(view);
    HANDLE childRead=nullptr,childWrite=nullptr;OpenCCPipeChannel* nextChannel=nullptr;
    HRESULT pipeResult=OpenCCPipeChannel::Create(&nextChannel,&childRead,&childWrite);
    if(FAILED(pipeResult)){CloseHandle(mapping);return pipeResult;}
    SIZE_T size=0;InitializeProcThreadAttributeList(nullptr,1,0,&size);
    auto list=static_cast<LPPROC_THREAD_ATTRIBUTE_LIST>(HeapAlloc(GetProcessHeap(),0,size));
    if(!list){delete nextChannel;CloseHandle(childRead);CloseHandle(childWrite);CloseHandle(mapping);return E_OUTOFMEMORY;}
    HRESULT result=S_OK;
    if(!InitializeProcThreadAttributeList(list,1,0,&size)){result=HRESULT_FROM_WIN32(GetLastError());HeapFree(GetProcessHeap(),0,list);delete nextChannel;CloseHandle(childRead);CloseHandle(childWrite);CloseHandle(mapping);return result;}
    HANDLE inherited[]={mapping,childRead,childWrite};
    if(!UpdateProcThreadAttribute(list,0,PROC_THREAD_ATTRIBUTE_HANDLE_LIST,inherited,sizeof(inherited),nullptr,nullptr))result=HRESULT_FROM_WIN32(GetLastError());
    if(SUCCEEDED(result)){
      wchar_t command[32768];int written=swprintf_s(command,L"\"%s\" --context-handle %llu --context-bytes %lu --bridge-read %llu --bridge-write %llu",executable,static_cast<unsigned long long>(reinterpret_cast<ULONG_PTR>(mapping)),static_cast<unsigned long>(bytes),static_cast<unsigned long long>(reinterpret_cast<ULONG_PTR>(childRead)),static_cast<unsigned long long>(reinterpret_cast<ULONG_PTR>(childWrite)));
      if(written<0)result=E_FAIL;
      else {STARTUPINFOEXW startup{};startup.StartupInfo.cb=sizeof(startup);startup.lpAttributeList=list;PROCESS_INFORMATION process{};
        if(!CreateProcessW(executable,command,nullptr,nullptr,TRUE,EXTENDED_STARTUPINFO_PRESENT,nullptr,nullptr,&startup.StartupInfo,&process))result=HRESULT_FROM_WIN32(GetLastError());
        else {CloseHandle(process.hThread);child_=process.hProcess;channel_=nextChannel;nextChannel=nullptr;}
      }
    }
    DeleteProcThreadAttributeList(list);HeapFree(GetProcessHeap(),0,list);delete nextChannel;CloseHandle(childRead);CloseHandle(childWrite);CloseHandle(mapping);return result;
  }
public:
  HostBridge(ICoreWebView2* core,HMODULE module):core_(core),module_(module){}
  ~HostBridge(){delete channel_;if(child_)CloseHandle(child_);}
  HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid,void** out) override {if(!out)return E_POINTER;*out=nullptr;if(!IsEqualIID(iid,__uuidof(IUnknown))&&!IsEqualIID(iid,__uuidof(IDispatch)))return E_NOINTERFACE;*out=static_cast<IDispatch*>(this);AddRef();return S_OK;}
  ULONG STDMETHODCALLTYPE AddRef() override{return static_cast<ULONG>(InterlockedIncrement(&references_));}
  ULONG STDMETHODCALLTYPE Release() override{auto n=InterlockedDecrement(&references_);if(!n)delete this;return static_cast<ULONG>(n);}
  HRESULT STDMETHODCALLTYPE GetTypeInfoCount(UINT* count) override{if(!count)return E_POINTER;*count=0;return S_OK;}
  HRESULT STDMETHODCALLTYPE GetTypeInfo(UINT,LCID,ITypeInfo**) override{return E_NOTIMPL;}
  HRESULT STDMETHODCALLTYPE GetIDsOfNames(REFIID iid,LPOLESTR* names,UINT count,LCID,DISPID* ids) override{
    if(!IsEqualIID(iid,IID_NULL))return DISP_E_UNKNOWNINTERFACE;if(!names||!ids)return E_POINTER;
    if(count!=1)return DISP_E_UNKNOWNNAME;
    if(!_wcsicmp(names[0],L"Open"))ids[0]=1;else if(!_wcsicmp(names[0],L"Poll"))ids[0]=2;else if(!_wcsicmp(names[0],L"Reply"))ids[0]=3;
    else if(!_wcsicmp(names[0],L"DesktopPoll"))ids[0]=4;else if(!_wcsicmp(names[0],L"DesktopReply"))ids[0]=5;else return DISP_E_UNKNOWNNAME;return S_OK;
  }
  HRESULT STDMETHODCALLTYPE Invoke(DISPID id,REFIID iid,LCID,WORD flags,DISPPARAMS* parameters,VARIANT* result,EXCEPINFO*,UINT*) override{
    if(!IsEqualIID(iid,IID_NULL))return DISP_E_UNKNOWNINTERFACE;
    if(!(flags&DISPATCH_METHOD))return DISP_E_MEMBERNOTFOUND;
    if(result)VariantInit(result);
    if(id==4||id==5){
      if(!localOrigin(core_))return E_ACCESSDENIED;
      if(!parameters||parameters->cArgs!=1||parameters->cNamedArgs||parameters->rgvarg[0].vt!=VT_BSTR)return DISP_E_TYPEMISMATCH;
      if(id==5)return desktop_.reply(parameters->rgvarg[0].bstrVal);
      if(!result)return E_INVALIDARG;
      BSTR value=nullptr;auto hr=desktop_.poll(parameters->rgvarg[0].bstrVal,&value);
      if(SUCCEEDED(hr)){result->vt=VT_BSTR;result->bstrVal=value;}
      return hr;
    }
    if(id==2){if(!parameters||parameters->cArgs||!result||!channel_)return E_INVALIDARG;BSTR frame=nullptr;HRESULT hr=channel_->Poll(&frame);if(SUCCEEDED(hr)){result->vt=VT_BSTR;result->bstrVal=frame;}return hr;}
    if((id!=1&&id!=3)||!parameters||parameters->cArgs!=1||parameters->cNamedArgs||parameters->rgvarg[0].vt!=VT_BSTR)return DISP_E_TYPEMISMATCH;
    return id==1?open(parameters->rgvarg[0].bstrVal):(channel_?channel_->Reply(parameters->rgvarg[0].bstrVal):E_UNEXPECTED);
  }
};
}
void OpenCC_AddHostBridge(ICoreWebView2Controller* controller,void* proxyModule){
  if(!controller||!proxyModule)return;ComPtr<ICoreWebView2> core;if(FAILED(controller->get_CoreWebView2(core.GetAddressOf()))||!core)return;
  auto bridge=new(std::nothrow) HostBridge(core.Get(),static_cast<HMODULE>(proxyModule));if(!bridge)return;
  VARIANT value;VariantInit(&value);value.vt=VT_DISPATCH;value.pdispVal=bridge;
  core->AddHostObjectToScript(L"opencc",&value);VariantClear(&value);
}
