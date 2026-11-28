#include "early_hook.h"
#include <assert.h>
#include <stdint.h>
#include <string.h>

static FARPROC WINAPI original(HMODULE,LPCSTR){return (FARPROC)(uintptr_t)0x1234;}
static FARPROC WINAPI hook(HMODULE,LPCSTR){return (FARPROC)(uintptr_t)0x5678;}
int main(){
  auto b=(unsigned char*)VirtualAlloc(nullptr,8192,MEM_COMMIT|MEM_RESERVE,PAGE_READWRITE);assert(b);
  auto dos=(IMAGE_DOS_HEADER*)b;dos->e_magic=IMAGE_DOS_SIGNATURE;dos->e_lfanew=0x80;
  auto nt=(IMAGE_NT_HEADERS64*)(b+0x80);nt->Signature=IMAGE_NT_SIGNATURE;nt->FileHeader.Machine=IMAGE_FILE_MACHINE_AMD64;nt->OptionalHeader.Magic=IMAGE_NT_OPTIONAL_HDR64_MAGIC;nt->OptionalHeader.SizeOfImage=8192;nt->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_IMPORT]={0x400,40};
  auto desc=(IMAGE_IMPORT_DESCRIPTOR*)(b+0x400);desc->OriginalFirstThunk=0x600;desc->FirstThunk=0x700;desc->Name=0x500;memcpy(b+0x500,"KERNEL32.dll",13);
  auto names=(IMAGE_THUNK_DATA64*)(b+0x600);names[0].u1.AddressOfData=0x800;memcpy(b+0x802,"GetProcAddress",15);
  auto slots=(IMAGE_THUNK_DATA64*)(b+0x700);slots[0].u1.Function=(uint64_t)(uintptr_t)original;
  OpenCCGetProcAddress found=nullptr;unsigned count=0;assert(OpenCC_InstallGetProcHook(b,(FARPROC)hook,&found,&count));assert(count==1&&found==original);assert((OpenCCGetProcAddress)(uintptr_t)slots[0].u1.Function==hook);assert(found(nullptr,nullptr)==(FARPROC)(uintptr_t)0x1234);
  slots[0].u1.Function=(uint64_t)(uintptr_t)original;desc->OriginalFirstThunk=8190;found=nullptr;count=0;assert(!OpenCC_InstallGetProcHook(b,(FARPROC)hook,&found,&count));assert(slots[0].u1.Function==(uint64_t)(uintptr_t)original);
  desc->OriginalFirstThunk=0x600;names[1].u1.AddressOfData=0x800;slots[1].u1.Function=(uint64_t)(uintptr_t)original;found=nullptr;count=0;assert(!OpenCC_InstallGetProcHook(b,(FARPROC)hook,&found,&count));assert(count==0&&slots[0].u1.Function==(uint64_t)(uintptr_t)original&&slots[1].u1.Function==(uint64_t)(uintptr_t)original);names[1].u1.AddressOfData=0;slots[1].u1.Function=0;
  desc->OriginalFirstThunk=0x600;memcpy(b+0x500,"OTHERDLL.dll",13);found=nullptr;count=0;assert(!OpenCC_InstallGetProcHook(b,(FARPROC)hook,&found,&count));assert(slots[0].u1.Function==(uint64_t)(uintptr_t)original);
  VirtualFree(b,0,MEM_RELEASE);return 0;
}
