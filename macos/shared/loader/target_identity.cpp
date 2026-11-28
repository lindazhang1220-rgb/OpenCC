#include "target_identity.h"
#include <bcrypt.h>
#include <shlobj.h>
#include <softpub.h>
#include <wintrust.h>
#include <stdint.h>
#include <wchar.h>
#pragma comment(lib,"bcrypt.lib")
#pragma comment(lib,"shell32.lib")
#pragma comment(lib,"wintrust.lib")

bool OpenCC_SHA256File(LPCWSTR path,unsigned char hash[32]){
  if(!path||!hash)return false;
  HANDLE file=CreateFileW(path,GENERIC_READ,FILE_SHARE_READ|FILE_SHARE_DELETE,nullptr,OPEN_EXISTING,FILE_FLAG_SEQUENTIAL_SCAN,nullptr);
  if(file==INVALID_HANDLE_VALUE)return false;
  BCRYPT_ALG_HANDLE algorithm=nullptr;BCRYPT_HASH_HANDLE digest=nullptr;PUCHAR object=nullptr;DWORD length=0,out=0;bool ok=false;
  if(BCryptOpenAlgorithmProvider(&algorithm,BCRYPT_SHA256_ALGORITHM,nullptr,0)>=0 &&
     BCryptGetProperty(algorithm,BCRYPT_OBJECT_LENGTH,reinterpret_cast<PUCHAR>(&length),sizeof(length),&out,0)>=0 && length>0 &&
     (object=static_cast<PUCHAR>(HeapAlloc(GetProcessHeap(),0,length))) &&
     BCryptCreateHash(algorithm,&digest,object,length,nullptr,0,0)>=0){
    unsigned char buffer[65536];DWORD count=0;bool readOk=true;
    for(;;){if(!ReadFile(file,buffer,sizeof(buffer),&count,nullptr)){readOk=false;break;}if(!count)break;if(BCryptHashData(digest,buffer,count,0)<0){readOk=false;break;}}
    ok=readOk&&BCryptFinishHash(digest,hash,32,0)>=0;
  }
  if(digest)BCryptDestroyHash(digest);if(object)HeapFree(GetProcessHeap(),0,object);if(algorithm)BCryptCloseAlgorithmProvider(algorithm,0);CloseHandle(file);return ok;
}
namespace {
INIT_ONCE hostOnce=INIT_ONCE_STATIC_INIT;bool hostMatches=false;
BOOL CALLBACK checkHost(PINIT_ONCE,PVOID,PVOID*){
  wchar_t path[32768];DWORD n=GetModuleFileNameW(nullptr,path,static_cast<DWORD>(_countof(path)));
  const unsigned char expected[32]={0x13,0x3c,0xcf,0xd2,0x17,0x0b,0x74,0xc2,0x5f,0x07,0x87,0x7a,0x3c,0xc7,0x06,0xc0,0x06,0x00,0x12,0x0c,0x67,0xdc,0xac,0xb7,0x9a,0x46,0x9c,0xf5,0x64,0x62,0x2b,0x4e};
  unsigned char actual[32];hostMatches=n&&n<_countof(path)&&OpenCC_SHA256File(path,actual)&&memcmp(expected,actual,32)==0;return TRUE;
}
bool signedFile(LPCWSTR path){
  WINTRUST_FILE_INFO file{};file.cbStruct=sizeof(file);file.pcwszFilePath=path;
  WINTRUST_DATA data{};data.cbStruct=sizeof(data);data.dwUIChoice=WTD_UI_NONE;data.fdwRevocationChecks=WTD_REVOKE_NONE;
  data.dwUnionChoice=WTD_CHOICE_FILE;data.pFile=&file;data.dwStateAction=WTD_STATEACTION_VERIFY;data.dwProvFlags=WTD_CACHE_ONLY_URL_RETRIEVAL;
  GUID action=WINTRUST_ACTION_GENERIC_VERIFY_V2;LONG status=WinVerifyTrust(nullptr,&action,&data);
  data.dwStateAction=WTD_STATEACTION_CLOSE;WinVerifyTrust(nullptr,&action,&data);return status==ERROR_SUCCESS;
}
bool allowedRoot(LPCWSTR path,int csidl){
  wchar_t root[MAX_PATH];if(FAILED(SHGetFolderPathW(nullptr,csidl,nullptr,SHGFP_TYPE_CURRENT,root)))return false;
  if(wcscat_s(root,L"\\Microsoft\\EdgeWebView\\Application\\")!=0)return false;
  const size_t n=wcslen(root);return _wcsnicmp(path,root,n)==0;
}
}
bool OpenCC_IsKnownTargetRuntime(HMODULE runtime){
  if(!runtime)return false;InitOnceExecuteOnce(&hostOnce,checkHost,nullptr,nullptr);if(!hostMatches)return false;
  wchar_t path[32768];DWORD n=GetModuleFileNameW(runtime,path,static_cast<DWORD>(_countof(path)));
  const wchar_t suffix[]=L"\\EBWebView\\x64\\EmbeddedBrowserWebView.dll";const size_t suffixLength=_countof(suffix)-1;
  if(!n||n>=_countof(path)||n<suffixLength||_wcsicmp(path+n-suffixLength,suffix)!=0)return false;
  if(!allowedRoot(path,CSIDL_PROGRAM_FILESX86)&&!allowedRoot(path,CSIDL_LOCAL_APPDATA))return false;
  return signedFile(path);
}
