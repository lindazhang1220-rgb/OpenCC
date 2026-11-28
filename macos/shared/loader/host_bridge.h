#pragma once
#include "controller_callback.h"

// Observer context is the proxy HMODULE. The native host object accepts only a
// local Tauri origin and passes bounded JSON via an inherited memory handle.
// Experimental; not yet verified with real WebView2 or a hostile page.
void OpenCC_AddHostBridge(ICoreWebView2Controller* controller,void* proxyModule);
