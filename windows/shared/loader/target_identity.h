#pragma once
#include <windows.h>

bool OpenCC_SHA256File(LPCWSTR path,unsigned char hash[32]);
// Exact known 3.11 executable plus a signed Edge WebView2 runtime in its normal
// per-machine/per-user installation directory. No unknown version fallback.
bool OpenCC_IsKnownTargetRuntime(HMODULE runtime);
