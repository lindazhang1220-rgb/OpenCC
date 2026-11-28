#pragma once
#include <windows.h>
#include <oleauto.h>
#include <vector>

// Two anonymous pipes; only returned child ends are inheritable. Calls on this
// object belong to the creating WebView STA. No payload is written to disk.
class OpenCCPipeChannel {
  HANDLE read_=nullptr,write_=nullptr;
  std::vector<char> incoming_,outgoing_;size_t sent_=0;
  HRESULT flush();
public:
  ~OpenCCPipeChannel();
  static HRESULT Create(OpenCCPipeChannel** channel,HANDLE* childRead,HANDLE* childWrite);
  HRESULT Poll(BSTR* frame);
  HRESULT Reply(BSTR frame);
};
