Unicode true
!include MUI2.nsh
!include nsDialogs.nsh
!include LogicLib.nsh
!include x64.nsh
Name "OpenCC"
OutFile "${OUTPUT}"
RequestExecutionLevel user
SetCompressor /SOLID lzma
SetCompressorDictSize 32
ShowInstDetails show
BrandingText "OpenCC 1.0.0"
!define MUI_ICON "${__FILEDIR__}\..\..\..\windows\shared\ui\src-tauri\icons\icon.ico"
!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TEXT "Review installed applications and choose an action.$\r$\n$\r$\nSetup identifies applications or plugin sessions that are in use. Save your work and close them normally when prompted, then retry."
Var FinishMessage
!insertmacro MUI_PAGE_WELCOME
Page custom ChoicesCreate ChoicesLeave
!define MUI_PAGE_CUSTOMFUNCTION_SHOW ShowActionProgress
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_TEXT "$FinishMessage"
!define MUI_PAGE_CUSTOMFUNCTION_SHOW ShowApplicationResults
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_LANGUAGE "English"
VIProductVersion "1.0.0.0"
VIAddVersionKey /LANG=1033 "ProductName" "OpenCC"
VIAddVersionKey /LANG=1033 "ProductVersion" "1.0.0"
VIAddVersionKey /LANG=1033 "FileDescription" "OpenCC Installer"
VIAddVersionKey /LANG=1033 "FileVersion" "1.0.0"

Var Action
Var InstallRoot
Var ModelCacheRoot
Var Dialog
Var ActionList
Var RootEdit
Var CacheEdit
Var HostList
Var Status
Var HostCount
Var DiscoveryRoot
Var ReadyCount
Var PreviewReadyCount
Var InstallNative
Var InstallBuzz
Var BuzzReady
Var BuzzStartButton
Var IncludeBeta
Var OwnedCount
Var AppendBlocked
Var CachedSetup
Var NativePowerShell
Var OperationStartedTick
Var PartialOperation
Var FinishResultsEdit
Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "This package requires 64-bit Windows."
    SetErrorLevel 2
    Abort
  ${EndIf}
  SetRegView 64
  StrCpy $NativePowerShell "$WINDIR\Sysnative\WindowsPowerShell\v1.0\powershell.exe"
  StrCpy $Action "Install"
  StrCpy $InstallNative 1
  StrCpy $InstallBuzz 0
  StrCpy $BuzzReady 0
  StrCpy $IncludeBeta 1
  StrCpy $InstallRoot "$LOCALAPPDATA\OpenCCPlugin"
  StrCpy $ModelCacheRoot "D:\OpenCCModels"
  ReadRegStr $0 HKCU "Software\OpenCC\Plugin" "InstallRoot"
  ${If} $0 != ""
    StrCpy $InstallRoot $0
  ${EndIf}
  InitPluginsDir
  SetOutPath "$PLUGINSDIR\Discovery"
  File "${PACKAGE}\Common.ps1"
  File "${PACKAGE}\InstallerDiscovery.ps1"
  File "${PACKAGE}\BuzzConnection.ps1"
  File "${PACKAGE}\WindowsSetup.ps1"
  File "${PACKAGE}\Initialize-WindowsPowerShell.ps1"
FunctionEnd
Function ChoicesCreate
  !insertmacro MUI_HEADER_TEXT "Applications and action" "Setup automatically includes compatible apps."
  nsDialogs::Create 1018
  Pop $Dialog
  ${NSD_CreateDropList} 0 0 120u 90u ""
  Pop $ActionList
  ${NSD_CB_AddString} $ActionList "Install"
  ${NSD_CB_AddString} $ActionList "Repair"
  ${NSD_CB_AddString} $ActionList "Uninstall"
  ${NSD_CB_SelectString} $ActionList "$Action"
  ${NSD_OnChange} $ActionList ActionChanged
  ${NSD_CreateLabel} 0 21u 100% 10u "Plugin location (existing location for maintenance)"
  Pop $0
  ${NSD_CreateText} 0 32u 245u 13u "$InstallRoot"
  Pop $RootEdit
  ${NSD_CreateBrowseButton} 250u 32u 45u 13u "Browse..."
  Pop $0
  ${NSD_OnClick} $0 BrowseRoot
  ${NSD_CreateLabel} 0 50u 100% 10u "Model cache for new installations (outside the system drive)"
  Pop $0
  ${NSD_CreateText} 0 61u 245u 13u "$ModelCacheRoot"
  Pop $CacheEdit
  ${NSD_CreateBrowseButton} 250u 61u 45u 13u "Browse..."
  Pop $0
  ${NSD_OnClick} $0 BrowseCache
  ${NSD_CreateLabel} 0 79u 245u 10u "Supported applications on this computer"
  Pop $0
  ${NSD_CreateButton} 250u 77u 45u 14u "Rescan"
  Pop $0
  ${NSD_OnClick} $0 RescanClicked
  nsDialogs::CreateControl "LISTBOX" ${WS_VISIBLE}|${WS_CHILD}|${WS_VSCROLL}|0x4000|0x0001 ${WS_EX_CLIENTEDGE} 0 91u 100% 48u ""
  Pop $HostList
  ${NSD_CreateLabel} 0 149u 100% 27u "Scanning applications..."
  Pop $Status
  Call ScanApplications
  Call UpdateActionButton
  nsDialogs::Show
FunctionEnd
Function ActionChanged
  Pop $0
  Call ShowApplicationScope
FunctionEnd
Function ReadInstallChoices
  StrCpy $InstallBuzz 0
  ${If} $BuzzReady > 0
    StrCpy $InstallBuzz 1
  ${EndIf}
FunctionEnd
Function CountNativeTargets
  IntOp $1 $ReadyCount + $PreviewReadyCount
  ${If} $InstallBuzz == 1
  ${AndIf} $BuzzReady > 0
    IntOp $1 $1 + 1
  ${EndIf}
FunctionEnd
Function UpdateActionButton
  ${NSD_GetText} $ActionList $Action
  Call ReadInstallChoices
  GetDlgItem $0 $HWNDPARENT 1
  ${NSD_SetText} $0 "&$Action"
  ${If} $Action == "Install"
    Call CountNativeTargets
    ${If} $AppendBlocked == 1
      EnableWindow $0 0
    ${ElseIf} $1 == 0
      EnableWindow $0 0
    ${Else}
      EnableWindow $0 1
    ${EndIf}
  ${Else}
    ${If} $OwnedCount == 0
      EnableWindow $0 0
    ${Else}
      EnableWindow $0 1
    ${EndIf}
  ${EndIf}
FunctionEnd
Function ShowApplicationScope
  Call UpdateActionButton
  ${If} $Action == "Install"
    ${If} $AppendBlocked == 1
      ${NSD_SetText} $Status "This installation needs attention. Choose Repair or Uninstall."
    ${ElseIf} $1 == 0
      ${NSD_SetText} $Status "Install a supported app separately, then click Rescan."
    ${ElseIf} $OwnedCount > 0
      ${NSD_SetText} $Status "Ready to add OpenCC to $1 new locations. Existing integrations and the model cache are retained."
    ${Else}
      ${NSD_SetText} $Status "Ready to add OpenCC to $1 compatible locations. Close those apps first."
    ${EndIf}
  ${Else}
    ${NSD_SetText} $Status "Maintenance affects $OwnedCount owned application locations. Models and user documents are retained."
  ${EndIf}
FunctionEnd
Function ScanApplications
  ${NSD_GetText} $RootEdit $InstallRoot
  SendMessage $HostList 0x0184 0 0
  StrCpy $HostCount 0
  StrCpy $ReadyCount 0
  StrCpy $PreviewReadyCount 0
  StrCpy $BuzzReady 0
  StrCpy $OwnedCount 0
  StrCpy $AppendBlocked 0
  StrCpy $DiscoveryRoot ""
  Call UpdateActionButton
  ${NSD_SetText} $Status "Scanning registered applications, shortcuts and standard folders..."
  ClearErrors
  FileOpen $0 "$PLUGINSDIR\discovery-options.ini" w
  IfErrors discovery_failed
  FileWriteWord $0 0xFEFF
  FileClose $0
  WriteINIStr "$PLUGINSDIR\discovery-options.ini" "Settings" "InstallRoot" "$InstallRoot"
  IfErrors discovery_failed
  nsExec::Exec '"$NativePowerShell" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$PLUGINSDIR\Discovery\WindowsSetup.ps1" -DiscoveryPath "$PLUGINSDIR\discovered.ini" -DiscoveryOptionsPath "$PLUGINSDIR\discovery-options.ini"'
  Pop $0
  ${If} $0 == 0
    ReadINIStr $HostCount "$PLUGINSDIR\discovered.ini" "Hosts" "Count"
    ReadINIStr $ReadyCount "$PLUGINSDIR\discovered.ini" "Hosts" "Ready"
    ReadINIStr $PreviewReadyCount "$PLUGINSDIR\discovered.ini" "Hosts" "PreviewReady"
    ReadINIStr $BuzzReady "$PLUGINSDIR\discovered.ini" "Hosts" "BuzzReady"
    ReadINIStr $OwnedCount "$PLUGINSDIR\discovered.ini" "Hosts" "Owned"
    ReadINIStr $AppendBlocked "$PLUGINSDIR\discovered.ini" "Hosts" "AppendBlocked"
    ReadINIStr $2 "$PLUGINSDIR\discovered.ini" "Hosts" "ModelCache"
    ${If} $2 != ""
      ${NSD_SetText} $CacheEdit $2
    ${EndIf}
    StrCpy $DiscoveryRoot $InstallRoot
    StrCpy $3 0
    ${DoWhile} $3 < $HostCount
      ReadINIStr $4 "$PLUGINSDIR\discovered.ini" "Hosts" "Label$3"
      SendMessage $HostList 0x0180 0 "STR:$4"
      IntOp $3 $3 + 1
    ${Loop}
    Call ShowApplicationScope
    Return
  ${EndIf}
  discovery_failed:
  ${NSD_SetText} $Status "Discovery failed. Enter a full plugin folder path, check access, then click Rescan."
FunctionEnd
Function RescanClicked
  Pop $0
  Call ScanApplications
FunctionEnd
Function BrowseRoot
  Pop $0
  nsDialogs::SelectFolderDialog "Select plugin location" "$InstallRoot"
  Pop $0
  ${If} $0 != error
    ${NSD_SetText} $RootEdit $0
    Call ScanApplications
  ${EndIf}
FunctionEnd
Function BrowseCache
  Pop $0
  nsDialogs::SelectFolderDialog "Select model cache" "$ModelCacheRoot"
  Pop $0
  ${If} $0 != error
    ${NSD_SetText} $CacheEdit $0
  ${EndIf}
FunctionEnd
Function ChoicesLeave
  ${NSD_GetText} $RootEdit $InstallRoot
  ${NSD_GetText} $CacheEdit $ModelCacheRoot
  ${NSD_GetText} $ActionList $Action
  ${If} $InstallRoot == ""
    MessageBox MB_OK|MB_ICONEXCLAMATION "Choose a plugin location."
    Abort
  ${EndIf}
  ${If} $InstallRoot != $DiscoveryRoot
    Call ScanApplications
    ${If} $DiscoveryRoot != ""
      MessageBox MB_OK|MB_ICONINFORMATION "The plugin location changed. Review the refreshed installed application list."
    ${EndIf}
    Abort
  ${EndIf}
  FileOpen $0 "$PLUGINSDIR\choices.ini" w
  FileWriteWord $0 0xFEFF
  FileClose $0
  WriteINIStr "$PLUGINSDIR\choices.ini" "Settings" "Action" "$Action"
  WriteINIStr "$PLUGINSDIR\choices.ini" "Settings" "InstallRoot" "$InstallRoot"
  WriteINIStr "$PLUGINSDIR\choices.ini" "Settings" "ModelCacheRoot" "$ModelCacheRoot"
  WriteINIStr "$PLUGINSDIR\choices.ini" "Settings" "DiscoveryFile" "$PLUGINSDIR\discovered.ini.json"
  Call ReadInstallChoices
  WriteINIStr "$PLUGINSDIR\choices.ini" "Settings" "InstallNative" "$InstallNative"
  WriteINIStr "$PLUGINSDIR\choices.ini" "Settings" "InstallBuzz" "$InstallBuzz"
  WriteINIStr "$PLUGINSDIR\choices.ini" "Settings" "IncludeBeta" "$IncludeBeta"
  Call CountNativeTargets
  ${If} $Action == "Install"
  ${AndIf} $AppendBlocked == 1
    MessageBox MB_OK|MB_ICONEXCLAMATION "This installation needs attention. Choose Repair or Uninstall."
    Abort
  ${EndIf}
  ${If} $Action == "Install"
  ${AndIf} $1 == 0
    MessageBox MB_OK|MB_ICONEXCLAMATION "No compatible installed apps were found. Install one separately, then click Rescan."
    Abort
  ${EndIf}
  ${If} $Action != "Install"
  ${AndIf} $OwnedCount == 0
    MessageBox MB_OK|MB_ICONEXCLAMATION "No owned applications at this plugin location."
    Abort
  ${EndIf}
FunctionEnd
Function ShowActionProgress
  ${If} $Action == "Uninstall"
    !insertmacro MUI_HEADER_TEXT "Uninstalling" "Removing the OpenCC plugin and restoring application entry points."
  ${ElseIf} $Action == "Repair"
    !insertmacro MUI_HEADER_TEXT "Repairing" "Checking and restoring OpenCC plugin files."
  ${EndIf}
FunctionEnd

Function ShowApplicationResults
  ShowWindow $mui.FinishPage.Text ${SW_HIDE}
  ${NSD_CreateLabel} 120u 47u 193u 26u "$FinishMessage"
  Pop $0
  SetCtlColors $0 "${MUI_TEXTCOLOR}" "${MUI_BGCOLOR}"
  ${If} ${FileExists} "$InstallRoot\connections\Buzz\connection.json"
    ${NSD_CreateButton} 190u 64u 123u 12u "Start Buzz connection"
    Pop $BuzzStartButton
    ${NSD_OnClick} $BuzzStartButton StartBuzzConnection
  ${EndIf}
  ${NSD_CreateLabel} 120u 76u 193u 10u "Application results"
  Pop $0
  SetCtlColors $0 "${MUI_TEXTCOLOR}" "${MUI_BGCOLOR}"
  nsDialogs::CreateControl "EDIT" "${WS_CHILD}|${WS_VISIBLE}|${WS_TABSTOP}|${WS_VSCROLL}|${ES_MULTILINE}|${ES_AUTOVSCROLL}" ${WS_EX_CLIENTEDGE} 120u 88u 193u 99u ""
  Pop $FinishResultsEdit
  SendMessage $FinishResultsEdit ${EM_LIMITTEXT} 2147483646 0
  ClearErrors
  FileOpen $0 "$PLUGINSDIR\choices.ini.results.txt" r
  IfErrors finish_missing
  FileReadWord $0 $1
  StrCmp $1 65279 finish_read
  FileSeek $0 0 SET
  finish_read:
  ClearErrors
  FileReadUTF16LE $0 $1
  IfErrors finish_read_done
  SendMessage $FinishResultsEdit ${EM_SETSEL} -1 -1
  SendMessage $FinishResultsEdit ${EM_REPLACESEL} 0 "STR:$1"
  Goto finish_read
  finish_read_done:
  FileClose $0
  Goto finish_ready
  finish_missing:
  ${NSD_SetText} $FinishResultsEdit "Application results could not be displayed."
  finish_ready:
  SendMessage $FinishResultsEdit ${EM_SETSEL} 0 0
  SendMessage $FinishResultsEdit ${EM_SCROLLCARET} 0 0
  SendMessage $FinishResultsEdit ${EM_SETREADONLY} 1 0
  ClearErrors
FunctionEnd
Function StartBuzzConnection
  Pop $0
  Exec '"$InstallRoot\connections\Buzz\OpenCC.BuzzBridge.exe" --connect "$InstallRoot\connections\Buzz\connection.json"'
FunctionEnd
Section "OpenCC"
  System::Call 'kernel32::GetTickCount() i .r0'
  StrCpy $OperationStartedTick $0
  SetOutPath "$PLUGINSDIR\Package"
  File "${PACKAGE}\*.ps1"
  File "${PACKAGE}\CORE-MANIFEST.json"
  File "${PACKAGE}\CORE-ARCHIVE.json"
  File "${PACKAGE}\Core.store.zip"
  SetOutPath "$PLUGINSDIR\Package\Support"
  File /r "${PACKAGE}\Support\*"
  retry_operation:
  StrCpy $PartialOperation 0
  DetailPrint "Checking installed applications and owned plugin files..."
  nsExec::ExecToLog '"$NativePowerShell" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$PLUGINSDIR\Package\WindowsSetup.ps1" -OptionsPath "$PLUGINSDIR\choices.ini" -ProgressWindow $HWNDPARENT -ProgressLabel $mui.InstFilesPage.Text -ProgressBar $mui.InstFilesPage.ProgressBar -ProgressStartedTick $OperationStartedTick'
  Pop $0
  ${If} $0 == 74
    StrCpy $PartialOperation 1
  ${ElseIf} $0 != 0
    StrCpy $2 0
    ${If} $0 == 73
      StrCpy $2 1
    ${EndIf}
    nsExec::Exec '"$NativePowerShell" -STA -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$PLUGINSDIR\Package\Show-InstallerFailure.ps1" -ErrorPath "$PLUGINSDIR\choices.ini.error.ini" -ResultsPath "$PLUGINSDIR\choices.ini.results.txt" -OwnerWindow $HWNDPARENT -Retryable $2'
    Pop $1
    ${If} $2 == 1
    ${AndIf} $1 == 10
      Goto retry_operation
    ${EndIf}
    SetErrorLevel 1
    Abort
  ${EndIf}
  DetailPrint "Registering maintenance and installation records..."
  ${If} $Action == "Uninstall"
${AndIf} $PartialOperation == 0
    StrCpy $CachedSetup "$LOCALAPPDATA\OpenCC\Installer\OpenCCPluginSetup.exe"
    ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenCCPlugin" "UninstallString"
    StrCpy $2 0
    ${If} $0 == '$\"$CachedSetup$\"'
      StrCpy $2 1
    ${EndIf}
    DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenCCPlugin"
    DeleteRegKey HKCU "Software\OpenCC\Plugin"
    Delete "$SMPROGRAMS\OpenCC Plugin Maintenance.lnk"
    Delete "$SMPROGRAMS\OpenCC Buzz Connection.lnk"
    Delete "$SMPROGRAMS\OpenCC 插件维护.lnk"
    System::Call 'kernel32::GetCurrentProcessId() i .r3'
    nsExec::ExecToLog '"$NativePowerShell" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$PLUGINSDIR\Package\Retire-MaintenanceInstaller.ps1" -SetupPid $3 -SetupPath "$EXEPATH" -WasRegistered $2'
    Pop $0
    ${If} $0 != 0
      DetailPrint "The previous maintenance copy could not be verified for cleanup."
    ${EndIf}
    StrCpy $FinishMessage "Uninstall completed. Models, subtitles and processing history were retained."
  ${ElseIf} $Action != "Uninstall"
    CreateDirectory "$LOCALAPPDATA\OpenCC\Installer"
    StrCpy $CachedSetup "$LOCALAPPDATA\OpenCC\Installer\OpenCCPluginSetup.exe"
    ${If} $EXEPATH != $CachedSetup
      CopyFiles /SILENT "$EXEPATH" "$CachedSetup"
    ${EndIf}
    WriteRegStr HKCU "Software\OpenCC\Plugin" "InstallRoot" "$InstallRoot"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenCCPlugin" "DisplayName" "OpenCC Plugin"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenCCPlugin" "Publisher" "OpenStems"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenCCPlugin" "UninstallString" '$\"$CachedSetup$\"'
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenCCPlugin" "ModifyPath" '$\"$CachedSetup$\"'
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenCCPlugin" "InstallLocation" "$InstallRoot"
    CreateShortcut "$SMPROGRAMS\OpenCC Plugin Maintenance.lnk" "$CachedSetup"
    ${If} ${FileExists} "$InstallRoot\connections\Buzz\connection.json"
      CreateShortcut "$SMPROGRAMS\OpenCC Buzz Connection.lnk" "$InstallRoot\connections\Buzz\OpenCC.BuzzBridge.exe" '--connect "$InstallRoot\connections\Buzz\connection.json"'
    ${EndIf}
    Delete "$SMPROGRAMS\OpenCC 插件维护.lnk"
    StrCpy $FinishMessage "Operation completed. Open the plugin from OpenCC in the installed applications."
  ${EndIf}
  ${If} $PartialOperation == 1
    StrCpy $FinishMessage "Some application locations need attention. Review the results below."
    SetErrorLevel 74
  ${EndIf}
  System::Call 'kernel32::GetTickCount() i .r0'
  IntOp $0 $0 - $OperationStartedTick
  IntOp $0 $0 / 1000
  DetailPrint "Operation completed. Total elapsed: $0 seconds."
SectionEnd

