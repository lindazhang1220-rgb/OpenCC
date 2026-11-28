#include "early_hook.h"
#include "runtime_intercept.h"
#include "host_bridge.h"
#include "target_identity.h"
#include "bootstrap_script.h"

// Incomplete isolated candidate. Never distribute/install as the final plugin:
// independent UI, installation/recovery and real host validation remain open.
static OpenCCGetProcAddress real_get_proc=nullptr;
static unsigned replaced_slots=0;
static HMODULE proxy_module=nullptr;

static FARPROC WINAPI intercept_get_proc(HMODULE module,LPCSTR name) {
  return OpenCC_ResolveRuntime(module,name,real_get_proc,OpenCC_IsKnownTargetRuntime,
                               OpenCC_AddHostBridge,proxy_module,kOpenCCBootstrap);
}
static bool same_directory_official_name(HMODULE self) {
  WCHAR exe[2048],dll[2048];DWORD a=GetModuleFileNameW(nullptr,exe,2048),b=GetModuleFileNameW(self,dll,2048);
  if(!a||!b||a>=2048||b>=2048)return false;
  WCHAR* e=exe+a;while(e>exe&&e[-1]!=L'\\'&&e[-1]!=L'/')--e;
  WCHAR* d=dll+b;while(d>dll&&d[-1]!=L'\\'&&d[-1]!=L'/')--d;
  if(CompareStringOrdinal(e,-1,L"autosubs.exe",-1,TRUE)!=CSTR_EQUAL)return false;
  return CompareStringOrdinal(exe,(int)(e-exe),dll,(int)(d-dll),TRUE)==CSTR_EQUAL;
}
BOOL WINAPI DllMain(HINSTANCE self,DWORD reason,LPVOID) {
  if(reason==DLL_PROCESS_ATTACH){proxy_module=self;DisableThreadLibraryCalls(self);if(same_directory_official_name(self))OpenCC_InstallGetProcHook(GetModuleHandleW(nullptr),(FARPROC)intercept_get_proc,&real_get_proc,&replaced_slots);}
  return TRUE;
}
