#pragma once
#include "environment_callback.h"
#include "early_hook.h"

using OpenCCAllowedModule = bool (*)(HMODULE);
// Experimental. verifier must prove the host and runtime identity before true.
// Function pointer, script and context must remain valid for process lifetime.
FARPROC OpenCC_ResolveRuntime(HMODULE module,LPCSTR name,OpenCCGetProcAddress real,
                              OpenCCAllowedModule verifier,OpenCCControllerObserver observer,
                              void* context,LPCWSTR script);
