#pragma once
#include "controller_callback.h"

// Experimental, never installed. A WebView2 script registration callback
// forwards the original controller exactly once after registration completes.
// A message-pump timer limits waiting in the queue path; this still requires
// real WebView2/UI-thread and recovery validation before any installation.
using OpenCCScriptOutcome = void (*)(HRESULT, void*);
HRESULT OpenCC_CreateScriptGate(
    ICoreWebView2CreateCoreWebView2ControllerCompletedHandler* downstream,
    HRESULT controllerCode, ICoreWebView2Controller* controller,
    OpenCCScriptOutcome outcome, void* context,
    ICoreWebView2AddScriptToExecuteOnDocumentCreatedCompletedHandler** result);
HRESULT OpenCC_ArmScriptGateForTest(
    ICoreWebView2AddScriptToExecuteOnDocumentCreatedCompletedHandler* gate,
    unsigned timeoutMs);

HRESULT OpenCC_QueueInitialScript(
    ICoreWebView2CreateCoreWebView2ControllerCompletedHandler* downstream,
    HRESULT controllerCode, ICoreWebView2Controller* controller,
    LPCWSTR script, OpenCCScriptOutcome outcome, void* context);
