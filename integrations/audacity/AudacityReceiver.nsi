Unicode true
!include LogicLib.nsh
!include x64.nsh

Name "OpenCC Receiver for Audacity"
OutFile "${OUTPUT}"
RequestExecutionLevel admin
SilentInstall silent
VIProductVersion "1.2.0.0"
VIAddVersionKey /LANG=1033 "ProductName" "OpenCC Receiver for Audacity"
VIAddVersionKey /LANG=1033 "FileVersion" "1.2.0"
VIAddVersionKey /LANG=1033 "FileDescription" "OpenCC Receiver for Audacity"
VIAddVersionKey /LANG=1033 "LegalCopyright" "OpenCC contributors"

Section
  ${IfNot} ${RunningX64}
    SetErrorLevel 1
    Quit
  ${EndIf}
  StrCpy $R0 "$PROGRAMFILES64\Audacity"
  StrCpy $R1 "$R0\modules"
  StrCpy $R2 11
  IfFileExists "$R0\Audacity.exe" 0 Unsupported
  IfFileExists "$R1\*.*" 0 Unsupported

  StrCpy $R2 12
  System::Call 'kernel32::GetFileAttributesW(w "$R0") i .r0'
  IntOp $0 $0 & 0x400
  ${If} $0 != 0
    Goto Unsupported
  ${EndIf}
  System::Call 'kernel32::GetFileAttributesW(w "$R1") i .r0'
  IntOp $0 $0 & 0x400
  ${If} $0 != 0
    Goto Unsupported
  ${EndIf}

  StrCpy $R2 13
  InitPluginsDir
  SetOutPath "$PLUGINSDIR"
  File "${__FILEDIR__}\Check-AudacityReceiver.ps1"
  nsExec::Exec /TIMEOUT=12000 '"$SYSDIR\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$PLUGINSDIR\Check-AudacityReceiver.ps1" -Root "$R0" -AudacitySha256 "${AUDACITY_SHA256}" -ModuleSha256 "${MODULE_SHA256}"'
  Pop $0
  ${If} $0 == 73
    SetErrorLevel 73
    Quit
  ${EndIf}
  ${If} $0 != 0
    ${If} $0 == 14
    ${OrIf} $0 == 15
      StrCpy $R2 $0
    ${EndIf}
    Goto Unsupported
  ${EndIf}

  StrCpy $R2 16
  SetOutPath "$R1"
  SetOverwrite off
  ClearErrors
  File /oname=mod-opencc-stems.dll "${MODULE_DLL}"
  IfErrors Unsupported
  IfFileExists "$R1\mod-opencc-stems.dll" 0 Unsupported
  SetErrorLevel 0
  Quit

  Unsupported:
    SetErrorLevel $R2
    Quit
SectionEnd
