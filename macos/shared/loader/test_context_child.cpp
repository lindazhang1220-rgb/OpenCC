#include <windows.h>
#include <stdlib.h>
#include <string>
int wmain(int argc,wchar_t** argv){
  if(argc!=9||wcscmp(argv[1],L"--context-handle")||wcscmp(argv[3],L"--context-bytes")||wcscmp(argv[5],L"--bridge-read")||wcscmp(argv[7],L"--bridge-write"))return 1;
  auto handle=reinterpret_cast<HANDLE>(static_cast<ULONG_PTR>(_wcstoui64(argv[2],nullptr,10)));unsigned long bytes=wcstoul(argv[4],nullptr,10);
  if(!handle||!bytes||bytes>2048||bytes%2)return 2;
  auto view=static_cast<unsigned char*>(MapViewOfFile(handle,FILE_MAP_READ,0,0,bytes+4));if(!view)return 3;
  auto stored=*reinterpret_cast<DWORD*>(view);if(stored!=bytes){UnmapViewOfFile(view);CloseHandle(handle);return 4;}
  std::wstring eventName(reinterpret_cast<wchar_t*>(view+4),bytes/2);UnmapViewOfFile(view);CloseHandle(handle);
  auto reader=reinterpret_cast<HANDLE>(static_cast<ULONG_PTR>(_wcstoui64(argv[6],nullptr,10)));auto writer=reinterpret_cast<HANDLE>(static_cast<ULONG_PTR>(_wcstoui64(argv[8],nullptr,10)));
  DWORD count=0;if(!WriteFile(writer,"{\"kind\":\"request\"}\n",19,&count,nullptr)||count!=19)return 6;
  HANDLE event=OpenEventW(EVENT_MODIFY_STATE,FALSE,eventName.c_str());if(!event)return 5;SetEvent(event);CloseHandle(event);
  char response[128]={};if(!ReadFile(reader,response,sizeof(response),&count,nullptr)||count!=16||memcmp(response,"{\"status\":\"ok\"}\n",16))return 7;
  event=OpenEventW(EVENT_MODIFY_STATE,FALSE,(eventName+L"-reply").c_str());if(!event)return 8;SetEvent(event);CloseHandle(event);CloseHandle(reader);CloseHandle(writer);return 0;
}
