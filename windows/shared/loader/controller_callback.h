#pragma once
#include <windows.h>
#include "../vendor/WebView2.h"

// Component only. The observer must not retain the controller without AddRef.
// Ownership: the returned callback has one reference; it retains downstream.
using OpenCCControllerObserver = void (*)(ICoreWebView2Controller*, void*);
HRESULT OpenCC_WrapControllerCallback(
    ICoreWebView2CreateCoreWebView2ControllerCompletedHandler* downstream,
    OpenCCControllerObserver observer, void* context,
    ICoreWebView2CreateCoreWebView2ControllerCompletedHandler** result);
// Script storage must outlive every callback; nullptr disables registration.
void OpenCC_SetControllerScript(LPCWSTR script);
