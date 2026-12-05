param([Parameter(Mandatory)][string]$RegisteredRoot,[Parameter(Mandatory)][string]$OutputPath)
$ErrorActionPreference='Stop'
. "$PSScriptRoot/Initialize-WindowsPowerShell.ps1"
. "$PSScriptRoot/Common.ps1"
. "$PSScriptRoot/InstallerDiscovery.ps1"
$default=Join-Path $env:LOCALAPPDATA 'OpenCCPlugin'
$current=Get-OpenCCInstallationJournal $RegisteredRoot
if($RegisteredRoot -ine $default -and (!$current -or $current.status -eq 'partial')){
  $previous=Get-OpenCCInstallationJournal $default
  if($previous.status -eq 'installed' -and @($previous.hostTransactions|Where-Object status -eq 'committed').Count){
    [IO.File]::WriteAllLines($OutputPath,@('[Location]',('Root='+$default)),[Text.Encoding]::Unicode)
  }
}
