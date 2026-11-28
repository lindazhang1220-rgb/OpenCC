#pragma once
#include "controller_callback.h"

// Experimental in-memory component only; not wired to the loader or host.
// IUnknown and unknown interfaces use the native COM object's identity.
// Re-querying through native interfaces can bypass interception; exact Wry
// capture and compatibility remain unproven until actual-host validation.
HRESULT OpenCC_WrapEnvironment(ICoreWebView2Environment* environment,
                               OpenCCControllerObserver observer, void* context,
                               ICoreWebView2Environment** result);
