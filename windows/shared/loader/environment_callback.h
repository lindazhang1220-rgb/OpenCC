#pragma once
#include "environment_proxy.h"

// Experimental only: native identity can bypass wrapped environment methods.
HRESULT OpenCC_WrapEnvironmentCallback(
    ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler* downstream,
    OpenCCControllerObserver observer, void* context,
    ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler** result);
