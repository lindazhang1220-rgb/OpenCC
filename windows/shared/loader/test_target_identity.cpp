#include "target_identity.h"
#include <assert.h>
#include <string.h>
int wmain(int argc,wchar_t** argv){
  assert(argc==3);unsigned char current[32],old[32];
  const unsigned char expected[32]={0x13,0x3c,0xcf,0xd2,0x17,0x0b,0x74,0xc2,0x5f,0x07,0x87,0x7a,0x3c,0xc7,0x06,0xc0,0x06,0x00,0x12,0x0c,0x67,0xdc,0xac,0xb7,0x9a,0x46,0x9c,0xf5,0x64,0x62,0x2b,0x4e};
  assert(OpenCC_SHA256File(argv[1],current)&&memcmp(current,expected,32)==0);
  assert(OpenCC_SHA256File(argv[2],old)&&memcmp(old,expected,32)!=0);
  assert(!OpenCC_SHA256File(L"Z:\\opencc-nonexistent-fixture.bin",old));
  assert(!OpenCC_IsKnownTargetRuntime(GetModuleHandleW(nullptr)));
}
