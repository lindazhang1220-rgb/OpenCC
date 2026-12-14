Unicode true
!include MUI2.nsh
!include nsDialogs.nsh
!include LogicLib.nsh
!include x64.nsh
!include FileFunc.nsh
!ifdef OPENCC_LIVE
!ifndef OPENCC_PLAYER_CHECKS
  !error "Live requires player checks bound to the verified OpenCC desktop"
!endif
!else
!define OPENCC_PLAYER_CHECKS "${PACKAGE}"
!endif
!macro IncludeOfflinePlayerChecks
  File "${OPENCC_PLAYER_CHECKS}\VlcIntegration.ps1"
  File "${OPENCC_PLAYER_CHECKS}\PotPlayerIntegration.ps1"
!macroend
Name "OpenCC"
OutFile "${OUTPUT}"
RequestExecutionLevel user
SetCompressor /SOLID lzma
SetCompressorDictSize 64
ShowInstDetails nevershow
!define OPENCC_SETUP_PRODUCT "OpenCC 2.0.0"
BrandingText "${OPENCC_SETUP_PRODUCT}"
!define MUI_ICON "${__FILEDIR__}\..\..\..\windows\shared\ui\src-tauri\icons\icon.ico"
!define MUI_ABORTWARNING
!define MUI_LANGDLL_ALLLANGUAGES
!define MUI_LANGDLL_WINDOWTITLE "OpenCC"
!define MUI_LANGDLL_INFO "Language"
Var BusyPrograms
!define MUI_WELCOMEPAGE_TEXT "$(OC_busy)$\r$\n$BusyPrograms"
Var FinishMessage
Var HostToInstall
!insertmacro MUI_PAGE_WELCOME
Page custom ChoicesCreate ChoicesLeave
!define MUI_PAGE_CUSTOMFUNCTION_SHOW ShowActionProgress
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_TEXT "$FinishMessage"
!define MUI_PAGE_CUSTOMFUNCTION_SHOW ShowApplicationResults
!insertmacro MUI_PAGE_FINISH
!include "${__FILEDIR__}\InstallerLanguages.nsh"
VIProductVersion "2.0.0.0"
VIAddVersionKey /LANG=1033 "ProductName" "OpenCC"
VIAddVersionKey /LANG=1033 "ProductVersion" "2.0.0"
VIAddVersionKey /LANG=1033 "FileDescription" "OpenCC Installer"
VIAddVersionKey /LANG=1033 "FileVersion" "2.0.0"

Var Action
Var InstallRoot
Var ModelCacheRoot
Var Dialog
Var ActionIndex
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
Var HasInstallation
Var AppendBlocked
Var CachedSetup
Var NativePowerShell
Var OperationStartedTick
Var PartialOperation
Var FinishResultsEdit
Var ProductShortcutMode
!ifdef OPENCC_LIVE
Function CheckProductShortcuts
  StrCpy $ProductShortcutMode "SetLive"
  ${If} $Action == "Uninstall"
    ${IfNot} ${FileExists} "$LOCALAPPDATA\OpenCC\Installer\LiveStartMenu.json"
      Return
    ${EndIf}
    StrCpy $ProductShortcutMode "Retire"
  ${EndIf}
  check_menu_again:
  nsExec::ExecToLog '"$NativePowerShell" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$PLUGINSDIR\Package\LiveStartMenu.ps1" -Mode "$ProductShortcutMode" -ProgramsDirectory "$SMPROGRAMS" -InstallRoot "$InstallRoot" -OwnershipPath "$LOCALAPPDATA\OpenCC\Installer\LiveStartMenu.json" -CheckOnly'
  Pop $0
  ${If} $0 != 0
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(OC_menuConflict)" /SD IDCANCEL IDRETRY check_menu_again
    SetErrorLevel 74
    Abort
  ${EndIf}
FunctionEnd
!endif
Function UpdateProductShortcuts
  StrCpy $ProductShortcutMode "Retire"
!ifdef OPENCC_LIVE
  ${If} $Action != "Uninstall"
    StrCpy $ProductShortcutMode "SetLive"
  ${EndIf}
!endif
  ${If} $ProductShortcutMode == "Retire"
  ${AndIfNot} ${FileExists} "$LOCALAPPDATA\OpenCC\Installer\LiveStartMenu.json"
    Return
  ${EndIf}
  nsExec::ExecToLog '"$NativePowerShell" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$PLUGINSDIR\Package\LiveStartMenu.ps1" -Mode "$ProductShortcutMode" -ProgramsDirectory "$SMPROGRAMS" -InstallRoot "$InstallRoot" -OwnershipPath "$LOCALAPPDATA\OpenCC\Installer\LiveStartMenu.json"'
  Pop $0
  ${If} $0 != 0
    StrCpy $FinishMessage "$(OC_hold)"
    SetErrorLevel 74
    Quit
  ${EndIf}
FunctionEnd
Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "This package requires 64-bit Windows."
    SetErrorLevel 2
    Abort
  ${EndIf}
  SetRegView 64
  ; Windows PowerShell must initialize its own module paths when setup starts from PowerShell 7.
  System::Call 'kernel32::SetEnvironmentVariableW(w "PSModulePath", p 0)'
  StrCpy $NativePowerShell "$WINDIR\Sysnative\WindowsPowerShell\v1.0\powershell.exe"
  StrCpy $Action "Install"
  StrCpy $ActionIndex 0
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
  ${GetParameters} $0
  ${GetOptions} $0 "/HOST=" $HostToInstall
  ${If} $HostToInstall != ""
    SetSilent silent
  ${EndIf}
  InitPluginsDir
  SetOutPath "$PLUGINSDIR\Discovery"
  File "${PACKAGE}\Common.ps1"
  File "${__FILEDIR__}\..\setup-locales.json"
  File "${PACKAGE}\InstallerDiscovery.ps1"
  File "${PACKAGE}\AegisubIntegration.ps1"
  !insertmacro IncludeOfflinePlayerChecks
  File "${PACKAGE}\BuzzConnection.ps1"
  File "${PACKAGE}\WindowsSetup.ps1"
  File "${PACKAGE}\Initialize-WindowsPowerShell.ps1"
  File "${PACKAGE}\Resolve-SetupRoot.ps1"
  File "${PACKAGE}\StemHostIntegration.ps1"
  File "${PACKAGE}\SetupBusy.ps1"
  File "${PACKAGE}\CORE-MANIFEST.json"
  SetOutPath "$PLUGINSDIR\Discovery\StemDiscovery\stemdeck"
  File "${__FILEDIR__}\..\..\stemdeck\*.py"
  File "${__FILEDIR__}\..\..\stemdeck\opencc-stems.js"
  File "${__FILEDIR__}\..\..\stemdeck\desktop-profiles.json"
  File "${__FILEDIR__}\..\..\stemdeck\windows-release.json"
  SetOutPath "$PLUGINSDIR\Discovery"
  nsExec::Exec '"$NativePowerShell" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$PLUGINSDIR\Discovery\Resolve-SetupRoot.ps1" -RegisteredRoot "$InstallRoot" -OutputPath "$PLUGINSDIR\owner.ini"'
  Pop $0
  ReadINIStr $0 "$PLUGINSDIR\owner.ini" "Location" "Root"
  ${If} $0 != ""
    StrCpy $InstallRoot $0
  ${EndIf}
  IfSilent setup_language
  Call ReadBusyPrograms
  ${GetParameters} $0
  ${GetOptions} $0 "/OPENCC_SETUP_SID=" $2
  ReadINIStr $1 "$PLUGINSDIR\busy.ini" "Setup" "AccountSid"
  ${If} $2 != ""
  ${AndIf} $2 != $1
    MessageBox MB_OK|MB_ICONSTOP "Use the same Windows account to authorize changes to Subtitle Edit."
    SetErrorLevel 1
    Abort
  ${EndIf}
  ReadINIStr $0 "$PLUGINSDIR\busy.ini" "Setup" "SubtitleEditNeedsElevation"
  ${If} $0 == "1"
    ; Restart the normal installer before changing any files in Program Files.
    ${If} $2 == ""
    ${AndIf} $1 != ""
      ClearErrors
      ExecShell "runas" "$EXEPATH" "/OPENCC_SETUP_SID=$1" SW_SHOWNORMAL
      IfErrors +2
      Quit
    ${EndIf}
    MessageBox MB_OK|MB_ICONSTOP "Allow Windows administrator access to update the Subtitle Edit integration in Program Files."
    SetErrorLevel 1
    Abort
  ${EndIf}
  setup_language:
  !insertmacro MUI_LANGDLL_DISPLAY
FunctionEnd
Function ReadBusyPrograms
  Delete "$PLUGINSDIR\busy.ini"
  nsExec::Exec '"$NativePowerShell" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$PLUGINSDIR\Discovery\SetupBusy.ps1" -Root "$InstallRoot" -Action "$Action" -Output "$PLUGINSDIR\busy.ini"'
  Pop $0
  ReadINIStr $BusyPrograms "$PLUGINSDIR\busy.ini" "Setup" "Running"
FunctionEnd
; NSIS activates the selected string table after .onInit returns.
Function SetSetupLanguage
  System::Call 'kernel32::SetEnvironmentVariableW(w "OPENCC_SETUP_LANGUAGE", w "$(OC_locale)")'
  System::Call 'kernel32::SetEnvironmentVariableW(w "OPENCC_SETUP_check", w "$(OC_check)")'
  System::Call 'kernel32::SetEnvironmentVariableW(w "OPENCC_SETUP_copy", w "$(OC_copy)")'
  System::Call 'kernel32::SetEnvironmentVariableW(w "OPENCC_SETUP_connect", w "$(OC_connect)")'
  System::Call 'kernel32::SetEnvironmentVariableW(w "OPENCC_SETUP_restore", w "$(OC_restore)")'
  System::Call 'kernel32::SetEnvironmentVariableW(w "OPENCC_SETUP_finishing", w "$(OC_finishing)")'
  System::Call 'kernel32::SetEnvironmentVariableW(w "OPENCC_SETUP_failure", w "$(OC_failure)")'
FunctionEnd
Function ChoicesCreate
  Call SetSetupLanguage
  !insertmacro MUI_HEADER_TEXT "$(OC_hosts)" "$(OC_busy)"
  nsDialogs::Create 1018
  Pop $Dialog
  ${NSD_CreateDropList} 0 0 120u 90u ""
  Pop $ActionList
  ${NSD_CB_AddString} $ActionList "$(OC_install)"
  ${NSD_CB_AddString} $ActionList "$(OC_repair)"
  ${NSD_CB_AddString} $ActionList "$(OC_uninstall)"
  SendMessage $ActionList ${CB_SETCURSEL} $ActionIndex 0
  ${NSD_OnChange} $ActionList ActionChanged
  ${NSD_CreateLabel} 0 21u 100% 10u "$(OC_folder)"
  Pop $0
  ${NSD_CreateText} 0 32u 245u 13u "$InstallRoot"
  Pop $RootEdit
  ${NSD_CreateBrowseButton} 250u 32u 45u 13u "$(OC_browse)"
  Pop $0
  ${NSD_OnClick} $0 BrowseRoot
  ${NSD_CreateLabel} 0 50u 100% 10u "$(OC_models)"
  Pop $0
  ${NSD_CreateText} 0 61u 245u 13u "$ModelCacheRoot"
  Pop $CacheEdit
  ${NSD_CreateBrowseButton} 250u 61u 45u 13u "$(OC_browse)"
  Pop $0
  ${NSD_OnClick} $0 BrowseCache
  ${NSD_CreateLabel} 0 79u 245u 10u "$(OC_hosts)"
  Pop $0
  ${NSD_CreateButton} 250u 77u 45u 14u "$(OC_rescan)"
  Pop $0
  ${NSD_OnClick} $0 RescanClicked
  nsDialogs::CreateControl "LISTBOX" ${WS_VISIBLE}|${WS_CHILD}|${WS_VSCROLL}|0x4000|0x0001 ${WS_EX_CLIENTEDGE} 0 91u 100% 48u ""
  Pop $HostList
  ${NSD_CreateLabel} 0 149u 100% 27u "$(OC_scanning)"
  Pop $Status
  Call ScanApplications
  Call UpdateActionButton
  nsDialogs::Show
FunctionEnd
Function ActionChanged
  Pop $0
  Call ShowApplicationScope
FunctionEnd
Function ReadSelectedAction
  SendMessage $ActionList ${CB_GETCURSEL} 0 0 $ActionIndex
  ${Select} $ActionIndex
    ${Case} 1
      StrCpy $Action "Repair"
    ${Case} 2
      StrCpy $Action "Uninstall"
    ${CaseElse}
      StrCpy $Action "Install"
  ${EndSelect}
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
  Call ReadSelectedAction
  Call ReadInstallChoices
  GetDlgItem $0 $HWNDPARENT 1
  ${NSD_GetText} $ActionList $2
  ${NSD_SetText} $0 "$2"
  ${If} $Action == "Install"
    Call CountNativeTargets
    ${If} $AppendBlocked == 1
      EnableWindow $0 0
    ${Else}
      EnableWindow $0 1
    ${EndIf}
  ${Else}
    ${If} $HasInstallation != 1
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
      ${NSD_SetText} $Status "$(OC_failure) $(OC_repair) / $(OC_uninstall)"
!ifdef OPENCC_LIVE
    ; The list includes existing and unavailable hosts. No new host targets
    ; does not mean the desktop payload is already installed or up to date.
    ${ElseIf} $HostCount == 0
      ${NSD_SetText} $Status "$(OC_nohosts)"
    ${Else}
      ${NSD_SetText} $Status "$(OC_install) ${OPENCC_SETUP_PRODUCT}"
!else
    ${ElseIf} $1 == 0
    ${AndIf} $HostCount > 0
      ${NSD_SetText} $Status "$(OC_hosts) ($HostCount). $(OC_installed)"
    ${ElseIf} $1 == 0
      ${NSD_SetText} $Status "$(OC_nohosts)"
    ${ElseIf} $OwnedCount > 0
      ${NSD_SetText} $Status "$(OC_ready) ($1). $(OC_busy)"
    ${Else}
      ${NSD_SetText} $Status "$(OC_ready) ($1). $(OC_busy)"
!endif
    ${EndIf}
  ${Else}
    ${NSD_SetText} $Status "$(OC_hosts) ($OwnedCount). $(OC_retained)"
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
  StrCpy $HasInstallation 0
  StrCpy $AppendBlocked 0
  StrCpy $DiscoveryRoot ""
  Call UpdateActionButton
  ${NSD_SetText} $Status "$(OC_scanning)"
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
    ReadINIStr $HasInstallation "$PLUGINSDIR\discovered.ini" "Hosts" "HasInstallation"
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
  ${NSD_SetText} $Status "$(OC_retry)"
FunctionEnd
Function RescanClicked
  Pop $0
  Call ScanApplications
FunctionEnd
Function BrowseRoot
  Pop $0
  nsDialogs::SelectFolderDialog "$(OC_folder)" "$InstallRoot"
  Pop $0
  ${If} $0 != error
    ${NSD_SetText} $RootEdit $0
    Call ScanApplications
  ${EndIf}
FunctionEnd
Function BrowseCache
  Pop $0
  nsDialogs::SelectFolderDialog "$(OC_models)" "$ModelCacheRoot"
  Pop $0
  ${If} $0 != error
    ${NSD_SetText} $CacheEdit $0
  ${EndIf}
FunctionEnd
Function ChoicesLeave
  ${NSD_GetText} $RootEdit $InstallRoot
  ${NSD_GetText} $CacheEdit $ModelCacheRoot
  Call ReadSelectedAction
check_open_programs:
  Call ReadBusyPrograms
  ${If} $0 != 0
    MessageBox MB_OK|MB_ICONEXCLAMATION "$(OC_retry)"
    Abort
  ${EndIf}
  ${If} $BusyPrograms != ""
    MessageBox MB_RETRYCANCEL|MB_ICONINFORMATION "$(OC_busy)$\r$\n$\r$\n$BusyPrograms" IDRETRY check_open_programs
    Abort
  ${EndIf}
  ${If} $InstallRoot == ""
    MessageBox MB_OK|MB_ICONEXCLAMATION "$(OC_folder)"
    Abort
  ${EndIf}
  ${GetParent} "$InstallRoot" $0
  ${IfNot} ${FileExists} "$0\."
    MessageBox MB_OK|MB_ICONEXCLAMATION "$(OC_parentFolder)$\r$\n$0"
    Abort
  ${EndIf}
  ${If} $InstallRoot != $DiscoveryRoot
    Call ScanApplications
    ${If} $DiscoveryRoot != ""
      MessageBox MB_OK|MB_ICONINFORMATION "$(OC_retry)"
    ${EndIf}
    Abort
  ${EndIf}
  ${If} $Action != "Uninstall"
    StrCpy $CachedSetup "$LOCALAPPDATA\OpenCC\Installer\OpenCCPluginSetup.exe"
    ${If} $EXEPATH != $CachedSetup
    ${AndIf} ${FileExists} "$CachedSetup"
      System::Call 'kernel32::CreateFileW(w "$CachedSetup", i 0x40000000, i 3, p 0, i 3, i 0x80, p 0) p .r0'
      ${If} $0 == -1
        MessageBox MB_OK|MB_ICONEXCLAMATION "$(OC_hold)"
        Abort
      ${EndIf}
      System::Call 'kernel32::CloseHandle(p r0)'
    ${EndIf}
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
    MessageBox MB_OK|MB_ICONEXCLAMATION "$(OC_failure) $(OC_repair) / $(OC_uninstall)"
    Abort
  ${EndIf}
  ${If} $Action != "Install"
  ${AndIf} $HasInstallation != 1
    MessageBox MB_OK|MB_ICONEXCLAMATION "$(OC_retry)"
    Abort
  ${EndIf}
FunctionEnd
Function ShowActionProgress
  ${If} $Action == "Uninstall"
    !insertmacro MUI_HEADER_TEXT "$(OC_uninstall)" "$(OC_retained)"
  ${ElseIf} $Action == "Repair"
    !insertmacro MUI_HEADER_TEXT "$(OC_repair)" "$(OC_repair) OpenCC"
  ${EndIf}
FunctionEnd

Function ShowApplicationResults
  ShowWindow $mui.FinishPage.Text ${SW_HIDE}
  ${NSD_CreateLabel} 120u 47u 193u 26u "$FinishMessage"
  Pop $0
  SetCtlColors $0 "${MUI_TEXTCOLOR}" "${MUI_BGCOLOR}"
  ${If} ${FileExists} "$InstallRoot\connections\Buzz\connection.json"
    ${NSD_CreateButton} 190u 64u 123u 12u "Buzz"
    Pop $BuzzStartButton
    ${NSD_OnClick} $BuzzStartButton StartBuzzConnection
  ${EndIf}
  ${NSD_CreateLabel} 120u 76u 193u 10u "$(OC_results)"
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
  ${NSD_SetText} $FinishResultsEdit "$(OC_failure)"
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
  Call SetSetupLanguage
  System::Call 'kernel32::GetTickCount() i .r0'
  StrCpy $OperationStartedTick $0
  SetOutPath "$PLUGINSDIR\Package"
  File "${__FILEDIR__}\LiveStartMenu.ps1"
  File "${__FILEDIR__}\..\setup-locales.json"
!ifdef OPENCC_LIVE
!ifdef STOCK_BUZZ_SETUP
  File /x WindowsSetup.ps1 /x ReleaseUpgrade.ps1 /x InstallerDiscovery.ps1 /x InstallerResults.ps1 /x InstallerFailureDialog.ps1 /x StockBuzzSetup.ps1 /x VlcIntegration.ps1 /x PotPlayerIntegration.ps1 "${PACKAGE}\*.ps1"
!else
  File /x WindowsSetup.ps1 /x ReleaseUpgrade.ps1 /x InstallerDiscovery.ps1 /x InstallerResults.ps1 /x InstallerFailureDialog.ps1 /x VlcIntegration.ps1 /x PotPlayerIntegration.ps1 "${PACKAGE}\*.ps1"
!endif
  !insertmacro IncludeOfflinePlayerChecks
  File "${__FILEDIR__}\package\WindowsSetup.ps1"
  File "${__FILEDIR__}\package\InstallerResults.ps1"
  File "${__FILEDIR__}\package\InstallerFailureDialog.ps1"
  File "${__FILEDIR__}\package\ReleaseUpgrade.ps1"
  File "${__FILEDIR__}\package\InstallerDiscovery.ps1"
!else
!ifdef STOCK_BUZZ_SETUP
  File /x StockBuzzSetup.ps1 "${PACKAGE}\*.ps1"
!else
  File "${PACKAGE}\*.ps1"
!endif
!endif
!ifdef STOCK_BUZZ_SETUP
  File "/oname=StockBuzzSetup.ps1" "${STOCK_BUZZ_SETUP}"
!endif
  File "${PACKAGE}\CORE-MANIFEST.json"
  File "${PACKAGE}\CORE-ARCHIVE.json"
!ifdef STREAM_CORE
  File "${__FILEDIR__}\Expand-EmbeddedCore.ps1"
!else
  File "${PACKAGE}\Core.store.zip"
!endif
  SetOutPath "$PLUGINSDIR\Package\Support"
  File /r "${PACKAGE}\Support\*"
  ${If} $HostToInstall != ""
    nsExec::Exec '"$NativePowerShell" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$PLUGINSDIR\Package\ConnectHost.ps1" -InstallRoot "$InstallRoot" -HostKind "$HostToInstall"'
    Pop $0
    ${If} $0 != 0
    ${AndIf} $0 != 73
      StrCpy $0 1
    ${EndIf}
    SetErrorLevel $0
    Quit
  ${EndIf}
!ifdef STREAM_CORE
  ${If} $Action != "Uninstall"
    nsExec::ExecToLog '"$NativePowerShell" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$PLUGINSDIR\Package\Expand-EmbeddedCore.ps1" -Installer "$EXEPATH" -Package "$PLUGINSDIR\Package"'
    Pop $0
    ${If} $0 != 0
      MessageBox MB_ICONSTOP "$(OC_failure)"
      SetErrorLevel 1
      Abort
    ${EndIf}
  ${EndIf}
!endif
  retry_operation:
!ifdef OPENCC_LIVE
  ; Check before WindowsSetup changes installed files or registers maintenance.
  Call CheckProductShortcuts
!endif
  System::Call 'kernel32::SetEnvironmentVariableW(w "OPENCC_SETUP_ACTION", w "$Action")'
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
    Call UpdateProductShortcuts
    StrCpy $CachedSetup "$LOCALAPPDATA\OpenCC\Installer\OpenCCPluginSetup.exe"
    ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenCCPlugin" "UninstallString"
    StrCpy $2 0
    ${If} $0 == '$\"$CachedSetup$\"'
      StrCpy $2 1
    ${EndIf}
    DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenCCPlugin"
    ReadRegStr $0 HKCU "Software\OpenCC\Plugin" "DesktopShortcut"
    ${If} $0 == "$DESKTOP\OpenCC.lnk"
      Delete "$DESKTOP\OpenCC.lnk"
    ${EndIf}
    DeleteRegKey HKCU "Software\OpenCC\Plugin"
    Delete "$SMPROGRAMS\OpenCC Plugin Maintenance.lnk"
!ifndef OPENCC_LIVE
    Delete "$SMPROGRAMS\OpenCC.lnk"
!endif
    Delete "$SMPROGRAMS\OpenCC Buzz Connection.lnk"
    Delete "$SMPROGRAMS\OpenCC 插件维护.lnk"
    System::Call 'kernel32::GetCurrentProcessId() i .r3'
    nsExec::ExecToLog '"$NativePowerShell" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$PLUGINSDIR\Package\Retire-MaintenanceInstaller.ps1" -SetupPid $3 -SetupPath "$EXEPATH" -WasRegistered $2'
    Pop $0
    ${If} $0 != 0
      DetailPrint "The previous maintenance copy could not be verified for cleanup."
    ${EndIf}
    StrCpy $FinishMessage "$(OC_removed). $(OC_retained)"
  ${ElseIf} $Action != "Uninstall"
  ${AndIf} $PartialOperation == 0
    CreateDirectory "$LOCALAPPDATA\OpenCC\Installer"
    StrCpy $CachedSetup "$LOCALAPPDATA\OpenCC\Installer\OpenCCPluginSetup.exe"
    ${If} $EXEPATH != $CachedSetup
      ClearErrors
      CopyFiles /SILENT "$EXEPATH" "$CachedSetup"
      ${If} ${Errors}
        DetailPrint "The installed maintenance launcher could not be updated."
        StrCpy $FinishMessage "$(OC_hold)"
        SetErrorLevel 74
        Return
      ${EndIf}
    ${EndIf}
    WriteRegStr HKCU "Software\OpenCC\Plugin" "InstallRoot" "$InstallRoot"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenCCPlugin" "DisplayName" "OpenCC Plugin"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenCCPlugin" "Publisher" "OpenStems"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenCCPlugin" "UninstallString" '$\"$CachedSetup$\"'
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenCCPlugin" "ModifyPath" '$\"$CachedSetup$\"'
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenCCPlugin" "InstallLocation" "$InstallRoot"
    ${GetParent} "$CachedSetup" $0
    SetOutPath "$0"
    Call UpdateProductShortcuts
    CreateShortcut "$SMPROGRAMS\OpenCC Plugin Maintenance.lnk" "$CachedSetup"
    ${If} ${FileExists} "$InstallRoot\ui\OpenCC.exe"
      SetOutPath "$InstallRoot\ui"
!ifndef OPENCC_LIVE
      CreateShortcut "$SMPROGRAMS\OpenCC.lnk" "$InstallRoot\ui\OpenCC.exe"
!endif
      ReadRegStr $0 HKCU "Software\OpenCC\Plugin" "DesktopShortcut"
      ${If} $0 == "$DESKTOP\OpenCC.lnk"
      ${OrIfNot} ${FileExists} "$DESKTOP\OpenCC.lnk"
        ClearErrors
        CreateShortcut "$DESKTOP\OpenCC.lnk" "$InstallRoot\ui\OpenCC.exe"
        ${IfNot} ${Errors}
          WriteRegStr HKCU "Software\OpenCC\Plugin" "DesktopShortcut" "$DESKTOP\OpenCC.lnk"
        ${EndIf}
      ${EndIf}
    ${EndIf}
    ${If} ${FileExists} "$InstallRoot\connections\Buzz\connection.json"
      SetOutPath "$InstallRoot\connections\Buzz"
      CreateShortcut "$SMPROGRAMS\OpenCC Buzz Connection.lnk" "$InstallRoot\connections\Buzz\OpenCC.BuzzBridge.exe" '--connect "$InstallRoot\connections\Buzz\connection.json"'
    ${EndIf}
    Delete "$SMPROGRAMS\OpenCC 插件维护.lnk"
    ${If} $Action == "Repair"
      StrCpy $FinishMessage "$(OC_repaired)"
    ${Else}
      StrCpy $FinishMessage "$(OC_success)"
    ${EndIf}
  ${EndIf}
  ${If} $PartialOperation == 1
    ${If} $Action == "Repair"
      StrCpy $FinishMessage "$(OC_repairFailed)"
    ${Else}
      StrCpy $FinishMessage "$(OC_failure)"
    ${EndIf}
    SetErrorLevel 74
  ${EndIf}
  System::Call 'kernel32::GetTickCount() i .r0'
  IntOp $0 $0 - $OperationStartedTick
  IntOp $0 $0 / 1000
  DetailPrint "Operation completed. Total elapsed: $0 seconds."
SectionEnd

