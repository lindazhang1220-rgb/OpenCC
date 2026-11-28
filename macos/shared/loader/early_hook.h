#pragma once
#include <windows.h>

// Loader-lock-safe import-slot installation. This never loads a library,
// waits, allocates, hashes files, calls COM or starts another thread.
typedef FARPROC (WINAPI *OpenCCGetProcAddress)(HMODULE, LPCSTR);
bool OpenCC_InstallGetProcHook(void* image, FARPROC hook, OpenCCGetProcAddress* original, unsigned* replaced);
