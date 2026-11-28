#include "early_hook.h"
#include <stdint.h>
#include <string.h>

namespace {
bool within(uint32_t rva, size_t n, uint32_t size) { return rva <= size && n <= size - rva; }
bool image_string_equal(const unsigned char* b,uint32_t rva,uint32_t size,const char* wanted,bool insensitive) {
  if(!within(rva,1,size))return false;
  for(size_t n=0;n<128;n++) {
    if(!within(rva,n+1,size))return false;
    unsigned char a=b[rva+n],c=(unsigned char)wanted[n];
    if(insensitive){if(a>='A'&&a<='Z')a+=32;if(c>='A'&&c<='Z')c+=32;}
    if(a!=c)return false;if(!a)return true;
  }
  return false;
}
}
bool OpenCC_InstallGetProcHook(void* image, FARPROC hook, OpenCCGetProcAddress* original, unsigned* replaced) {
  if(!image||!hook||!original||!replaced)return false;*original=nullptr;*replaced=0;
  const auto b=(unsigned char*)image;const auto dos=(const IMAGE_DOS_HEADER*)b;
  if(dos->e_magic!=IMAGE_DOS_SIGNATURE||dos->e_lfanew<0||dos->e_lfanew>0x100000)return false;
  const auto nt=(const IMAGE_NT_HEADERS64*)(b+dos->e_lfanew);
  if(nt->Signature!=IMAGE_NT_SIGNATURE||nt->FileHeader.Machine!=IMAGE_FILE_MACHINE_AMD64||nt->OptionalHeader.Magic!=IMAGE_NT_OPTIONAL_HDR64_MAGIC)return false;
  const uint32_t size=nt->OptionalHeader.SizeOfImage;const auto dir=nt->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_IMPORT];
  // The supported executable has one import slot. Reject duplicates before
  // changing anything: multiple writes cannot be rolled back reliably under
  // loader lock if page protection or another hook changes concurrently.
  IMAGE_THUNK_DATA64* candidate=nullptr;OpenCCGetProcAddress expected=nullptr;
  if(!dir.VirtualAddress||!within(dir.VirtualAddress,dir.Size,size)||dir.Size<sizeof(IMAGE_IMPORT_DESCRIPTOR))return false;
  for(uint32_t at=0;at+sizeof(IMAGE_IMPORT_DESCRIPTOR)<=dir.Size;at+=sizeof(IMAGE_IMPORT_DESCRIPTOR)) {
    const auto d=(const IMAGE_IMPORT_DESCRIPTOR*)(b+dir.VirtualAddress+at);if(!d->Name)break;
    if(!image_string_equal(b,d->Name,size,"kernel32.dll",true)||!d->OriginalFirstThunk||!d->FirstThunk)continue;
    for(uint32_t i=0;i<8192;i++) {
      uint64_t no=(uint64_t)d->OriginalFirstThunk+(uint64_t)i*sizeof(IMAGE_THUNK_DATA64);
      uint64_t io=(uint64_t)d->FirstThunk+(uint64_t)i*sizeof(IMAGE_THUNK_DATA64);
      if(no>UINT32_MAX||io>UINT32_MAX||!within((uint32_t)no,sizeof(IMAGE_THUNK_DATA64),size)||!within((uint32_t)io,sizeof(IMAGE_THUNK_DATA64),size))return false;
      const auto name=(const IMAGE_THUNK_DATA64*)(b+no);auto slot=(IMAGE_THUNK_DATA64*)(b+io);
      const uint64_t value=name->u1.AddressOfData;if(!value)break;if(IMAGE_SNAP_BY_ORDINAL64(value)||value>UINT32_MAX-2)continue;
      if(!image_string_equal(b,(uint32_t)value+2,size,"GetProcAddress",false))continue;
      auto current=(OpenCCGetProcAddress)(uintptr_t)slot->u1.Function;if(!current||candidate)return false;
      expected=current;candidate=slot;
    }
  }
  if(!candidate)return false;
  // Publish the true target before any slot can expose the forwarding thunk.
  *original=expected;MemoryBarrier();
  DWORD old=0;
  if(!VirtualProtect(&candidate->u1.Function,sizeof(candidate->u1.Function),PAGE_READWRITE,&old))return false;
  auto prior=(OpenCCGetProcAddress)InterlockedCompareExchangePointer((PVOID volatile*)&candidate->u1.Function,(PVOID)hook,(PVOID)expected);
  DWORD ignored=0;const bool restored=!!VirtualProtect(&candidate->u1.Function,sizeof(candidate->u1.Function),old,&ignored);
  // A protection restore failure is observable even though the atomic swap
  // already happened. Retain the original pointer and report the slot as
  // installed so the caller never treats a live hook as absent.
  if(prior!=expected)return false;
  *replaced=1;
  return restored;
}
