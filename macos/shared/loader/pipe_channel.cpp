#include "pipe_channel.h"
#include <algorithm>
#include <new>
#include <string.h>
namespace { constexpr size_t MAX_FRAME=16u*1024u*1024u; }
OpenCCPipeChannel::~OpenCCPipeChannel(){if(read_)CloseHandle(read_);if(write_)CloseHandle(write_);}
HRESULT OpenCCPipeChannel::Create(OpenCCPipeChannel** channel,HANDLE* childRead,HANDLE* childWrite){
  if(!channel||!childRead||!childWrite)return E_POINTER;*channel=nullptr;*childRead=nullptr;*childWrite=nullptr;
  SECURITY_ATTRIBUTES security{sizeof(security),nullptr,TRUE};HANDLE parentRead=nullptr,parentWrite=nullptr,reader=nullptr,writer=nullptr;
  if(!CreatePipe(&parentRead,&writer,&security,65536))return HRESULT_FROM_WIN32(GetLastError());
  if(!CreatePipe(&reader,&parentWrite,&security,65536)){DWORD e=GetLastError();CloseHandle(parentRead);CloseHandle(writer);return HRESULT_FROM_WIN32(e);}
  DWORD nowait=PIPE_NOWAIT;
  if(!SetHandleInformation(parentRead,HANDLE_FLAG_INHERIT,0)||!SetHandleInformation(parentWrite,HANDLE_FLAG_INHERIT,0)||
     !SetNamedPipeHandleState(parentWrite,&nowait,nullptr,nullptr)){
    DWORD e=GetLastError();CloseHandle(parentRead);CloseHandle(parentWrite);CloseHandle(reader);CloseHandle(writer);return HRESULT_FROM_WIN32(e);
  }
  auto p=new(std::nothrow) OpenCCPipeChannel;if(!p){CloseHandle(parentRead);CloseHandle(parentWrite);CloseHandle(reader);CloseHandle(writer);return E_OUTOFMEMORY;}
  p->read_=parentRead;p->write_=parentWrite;*channel=p;*childRead=reader;*childWrite=writer;return S_OK;
}
HRESULT OpenCCPipeChannel::flush(){
  while(sent_<outgoing_.size()){
    DWORD written=0;DWORD count=static_cast<DWORD>((std::min)(outgoing_.size()-sent_,static_cast<size_t>(65536)));
    if(!WriteFile(write_,outgoing_.data()+sent_,count,&written,nullptr)){
      DWORD e=GetLastError();if(e==ERROR_NO_DATA||e==ERROR_PIPE_BUSY)return S_OK;return HRESULT_FROM_WIN32(e);
    }
    if(!written)return S_OK;sent_+=written;
  }
  outgoing_.clear();sent_=0;return S_OK;
}
HRESULT OpenCCPipeChannel::Reply(BSTR frame){
  if(!frame||!SysStringLen(frame))return E_INVALIDARG;
  HRESULT hr=flush();if(FAILED(hr))return hr;if(!outgoing_.empty())return E_PENDING;
  const UINT chars=SysStringLen(frame);if(chars>MAX_FRAME)return E_INVALIDARG;
  int bytes=WideCharToMultiByte(CP_UTF8,WC_ERR_INVALID_CHARS,frame,static_cast<int>(chars),nullptr,0,nullptr,nullptr);
  if(bytes<=0||static_cast<size_t>(bytes)+1>MAX_FRAME)return E_INVALIDARG;
  try{outgoing_.resize(static_cast<size_t>(bytes)+1);}catch(...){return E_OUTOFMEMORY;}
  if(WideCharToMultiByte(CP_UTF8,WC_ERR_INVALID_CHARS,frame,static_cast<int>(chars),outgoing_.data(),bytes,nullptr,nullptr)!=bytes){outgoing_.clear();return E_INVALIDARG;}
  if(memchr(outgoing_.data(),'\n',bytes)||memchr(outgoing_.data(),'\r',bytes)){outgoing_.clear();return E_INVALIDARG;}
  outgoing_[bytes]='\n';return flush();
}
HRESULT OpenCCPipeChannel::Poll(BSTR* frame){
  if(!frame)return E_POINTER;*frame=nullptr;HRESULT hr=flush();if(FAILED(hr))return hr;
  try{
    size_t budget=256*1024;
    while(budget){
      DWORD available=0;if(!PeekNamedPipe(read_,nullptr,0,nullptr,&available,nullptr))return HRESULT_FROM_WIN32(GetLastError());
      if(!available)break;
      char buffer[32768];DWORD count=(std::min)(available,static_cast<DWORD>((std::min)(budget,sizeof(buffer))));DWORD got=0;
      if(!ReadFile(read_,buffer,count,&got,nullptr))return HRESULT_FROM_WIN32(GetLastError());
      if(!got)break;incoming_.insert(incoming_.end(),buffer,buffer+got);budget-=got;
      if(incoming_.size()>MAX_FRAME)return HRESULT_FROM_WIN32(ERROR_MORE_DATA);
      if(std::find(incoming_.begin(),incoming_.end(),'\n')!=incoming_.end())break;
    }
    auto end=std::find(incoming_.begin(),incoming_.end(),'\n');if(end==incoming_.end()){*frame=SysAllocStringLen(nullptr,0);return *frame?S_OK:E_OUTOFMEMORY;}
    size_t bytes=static_cast<size_t>(end-incoming_.begin());
    int chars=MultiByteToWideChar(CP_UTF8,MB_ERR_INVALID_CHARS,incoming_.data(),static_cast<int>(bytes),nullptr,0);
    if(chars<=0)return E_INVALIDARG;BSTR result=SysAllocStringLen(nullptr,static_cast<UINT>(chars));if(!result)return E_OUTOFMEMORY;
    if(MultiByteToWideChar(CP_UTF8,MB_ERR_INVALID_CHARS,incoming_.data(),static_cast<int>(bytes),result,chars)!=chars){SysFreeString(result);return E_INVALIDARG;}
    incoming_.erase(incoming_.begin(),end+1);*frame=result;return S_OK;
  }catch(...){return E_OUTOFMEMORY;}
}
