#include <windows.h>
#include <assert.h>
#include <wchar.h>

extern "C" __declspec(dllimport) void* __cdecl _Aligned_get_default_resource();
int main() {
  // This helper is a synthetic component fixture, never AutoSubs or a model.
  assert(_Aligned_get_default_resource()!=nullptr);
  HMODULE proxy=GetModuleHandleW(L"msvcp140_1.dll"),real=GetModuleHandleW(L"opencc_msvcp140_1_original.dll");
  assert(proxy&&real&&proxy!=real);
  for(WORD ordinal=1;ordinal<=7;ordinal++) {
    FARPROC a=GetProcAddress(proxy,MAKEINTRESOURCEA(ordinal));
    FARPROC b=GetProcAddress(real,MAKEINTRESOURCEA(ordinal));
    assert(a&&a==b);
  }
  return 0;
}
