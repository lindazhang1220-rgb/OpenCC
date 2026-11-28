#include "pipe_channel.h"
#include <assert.h>
#include <string.h>
int main(){
  OpenCCPipeChannel* channel=nullptr;HANDLE childRead=nullptr,childWrite=nullptr;
  HRESULT hr=OpenCCPipeChannel::Create(&channel,&childRead,&childWrite);if(FAILED(hr))return static_cast<int>(HRESULT_CODE(hr));
  DWORD count=0;assert(WriteFile(childWrite,"{\"x\":",5,&count,nullptr)&&count==5);
  BSTR frame=nullptr;assert(channel->Poll(&frame)==S_OK&&SysStringLen(frame)==0);SysFreeString(frame);
  assert(WriteFile(childWrite,"1}\n",3,&count,nullptr)&&count==3);assert(channel->Poll(&frame)==S_OK&&wcscmp(frame,L"{\"x\":1}")==0);SysFreeString(frame);
  BSTR reply=SysAllocString(L"{\"ok\":true}");assert(channel->Reply(reply)==S_OK);SysFreeString(reply);
  char data[64]={};assert(ReadFile(childRead,data,sizeof(data),&count,nullptr)&&count==12&&memcmp(data,"{\"ok\":true}\n",12)==0);
  reply=SysAllocString(L"bad\nframe");assert(channel->Reply(reply)==E_INVALIDARG);SysFreeString(reply);
  CloseHandle(childRead);CloseHandle(childWrite);delete channel;
}
