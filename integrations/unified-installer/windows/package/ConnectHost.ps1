param(
  [Parameter(Mandatory)][string]$InstallRoot,
  [Parameter(Mandatory)][ValidateSet('Aegisub','AutoSubs','SubtitleEdit','VLC','PotPlayer','Buzz','Audacity','StemDeck')][string]$HostKind
)
$ErrorActionPreference='Stop'
. "$PSScriptRoot/Initialize-WindowsPowerShell.ps1"
. "$PSScriptRoot/Common.ps1"
. "$PSScriptRoot/InstallerDiscovery.ps1"
. "$PSScriptRoot/BuzzConnection.ps1"
. "$PSScriptRoot/HostTransactions.ps1"
. "$PSScriptRoot/HostAppend.ps1"
. "$PSScriptRoot/StockBuzzSetup.ps1"
. "$PSScriptRoot/StemHostIntegration.ps1"
$root=Normalize-OpenCCInstallRoot $InstallRoot
$mutex=[Threading.Mutex]::new($false,('Global\OpenCC.Plugin.Install.'+(Hash-Bytes ([Text.Encoding]::UTF8.GetBytes($root.ToUpperInvariant())))))
$held=$false
try{
  try{$held=$mutex.WaitOne(0)}catch [Threading.AbandonedMutexException]{$held=$true}
  if(!$held){exit 73}
  $state=Get-OpenCCInstallationJournal $root
  if($HostKind -in @('Audacity','StemDeck')){
    if(!(Test-OpenCCStemHostCore $state $root)){exit 1}
    exit (Connect-OpenCCStemHost $root $HostKind)
  }
  if(!$state -or $state.status -ne 'installed'){exit 1}
  $buzz=$null
  $target=$null
  if($HostKind -eq 'Buzz'){
    if($state.stockBuzz.status -eq 'committed' -or $state.buzzConnection -eq $true){exit 0}
    $buzz=Get-OpenCCBuzzInstallations | Where-Object compatible | Sort-Object version -Descending | Select-Object -First 1
    if(!$buzz){exit 1}
    $script:OpenCCConnectingFromSettings=$true
  }else{
    $target=Get-OpenCCProductApplications (Get-OpenCCApplications $root).applications | Where-Object kind -eq $HostKind | Select-Object -First 1
    if(!$target){exit 1}
    if($target.label -in @('OpenCC installed','OpenCC built in')){exit 0}
  }
  $selected=if($buzz){$buzz}else{$target}
  $processName=[IO.Path]::GetFileNameWithoutExtension($selected.path)
  if(@(Get-Process $processName -ErrorAction SilentlyContinue | Where-Object {!$_.Path -or $_.Path -ieq $selected.path}).Count){exit 73}
  if($HostKind -in @('Aegisub','VLC','PotPlayer')){
    Sync-OpenCCInstalledScanner $state $PSScriptRoot
    switch($HostKind){
      'Aegisub' {Set-OpenCCAegisubIntegration $state $target $PSScriptRoot}
      'VLC' {Set-OpenCCVlcIntegration $state $target $PSScriptRoot}
      'PotPlayer' {Set-OpenCCPotPlayerIntegration $state $target $PSScriptRoot}
    }
  }else{
    if(!(Test-FSPath -LiteralPath (Join-Path $PSScriptRoot 'Core/PAYLOAD.json'))){& "$PSScriptRoot/Extract-Core.ps1"}
    $targets=@($target | Where-Object {$_})
    $operation=@{partial=$false}
    Add-OpenCCApplications $state $targets $buzz $PSScriptRoot @{} $operation
    if($operation.partial){exit 1}
  }
  exit 0
}catch{
  Write-Error -Message $_.Exception.Message -ErrorAction Continue
  exit 1
}finally{
  if($held){$mutex.ReleaseMutex()}
  $mutex.Dispose()
}
