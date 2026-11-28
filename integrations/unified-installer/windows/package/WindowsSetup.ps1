param([Parameter(Mandatory,ParameterSetName='Options')][string]$OptionsPath,[Parameter(Mandatory,ParameterSetName='Discover')][string]$DiscoveryPath,[Parameter(ParameterSetName='Discover')][string]$DiscoveryInstallRoot,[Parameter(ParameterSetName='Discover')][string]$DiscoveryOptionsPath,[switch]$PlanOnly,[long]$ProgressWindow=0,[long]$ProgressLabel=0,[long]$ProgressBar=0,[long]$ProgressStartedTick=0)
$ErrorActionPreference='Stop'
. "$PSScriptRoot/Initialize-WindowsPowerShell.ps1"
. "$PSScriptRoot/Common.ps1"
. "$PSScriptRoot/InstallerDiscovery.ps1"
. "$PSScriptRoot/BuzzConnection.ps1"
function Read-OpenCCInstallerOptions([string]$Path,[string[]]$AllowedKeys){
  $values=@{}
  foreach($line in [IO.File]::ReadAllLines($Path)){
    if(!$line.Trim() -or $line.StartsWith('[')){continue}
    $index=$line.IndexOf('=');if($index -lt 1){throw 'Invalid installer options.'}
    $key=$line.Substring(0,$index);$value=$line.Substring($index+1)
    if($key -notin $AllowedKeys -or $values.ContainsKey($key)){throw 'Invalid or duplicate installer choice.'}
    $values[$key]=$value
  }
  return $values
}
if($PSCmdlet.ParameterSetName -eq 'Discover'){
  if($DiscoveryOptionsPath){
    if($PSBoundParameters.ContainsKey('DiscoveryInstallRoot')){throw 'Choose one source for discovery options.'}
    $choices=Read-OpenCCInstallerOptions $DiscoveryOptionsPath @('InstallRoot')
    $DiscoveryInstallRoot=$choices.InstallRoot
  }
  $root=Normalize-OpenCCInstallRoot $DiscoveryInstallRoot
  Write-OpenCCDiscovery $DiscoveryPath $root
  return
}
. "$PSScriptRoot/InstallerResults.ps1"
. "$PSScriptRoot/HostTransactions.ps1"
$openccProgressOwned=$false;$openccProgressSucceeded=$false
$mutex=$null;$held=$false
$resultRows=@();$targetProgress=@{};$operation=@{partial=$false};$installStarted=$false;$maintenanceStarted=$false;$recovery=$null;$resultError=$null
if($ProgressWindow -ne 0 -and !$PlanOnly){try{. "$PSScriptRoot/InstallerProgress.ps1";$global:OpenCCInstallerObserver=[OpenCC.Installer.ProgressObserver]::new($ProgressWindow,$ProgressLabel,$ProgressBar,$ProgressStartedTick,$true);$openccProgressOwned=$true}catch{Write-Warning 'Progress display unavailable; existing file checks and recovery are unchanged.'}}
try{
if(!$PlanOnly){[IO.File]::Delete($OptionsPath+'.results.txt')}
$values=Read-OpenCCInstallerOptions $OptionsPath @('Action','InstallRoot','ModelCacheRoot','DiscoveryFile','InstallNative','IncludeBeta','InstallBuzz')
$values.Action=$values.Action.ToLowerInvariant()
if($values.Action -notin @('install','repair','uninstall')){throw 'Choose an installation action.'}
$root=Normalize-OpenCCInstallRoot $values.InstallRoot
if(!$PlanOnly){$resultRows=@((Get-Content -LiteralPath $values.DiscoveryFile -Raw -Encoding UTF8|ConvertFrom-Json).applications)}
$rootHash=Hash-Bytes ([Text.Encoding]::UTF8.GetBytes($root.ToUpperInvariant()))
$mutex=[Threading.Mutex]::new($false,('Global\OpenCC.Plugin.Install.'+$rootHash))
try{$held=$mutex.WaitOne(0)}catch [Threading.AbandonedMutexException]{$held=$true}
if(!$held){
  $busy=[IO.IOException]::new('Another installer is using this plugin folder. Let it finish, then click Retry.')
  $busy.Data['OpenCC.InstallationBusy']=$true
  throw $busy
}
$existing=Get-OpenCCInstallationJournal $root
$buzz=$null
$installBuzz=$values.Action -eq 'install' -and $values.InstallBuzz -eq '1'
$existingBuzz=$null -ne $existing -and $existing.buzzConnection -eq $true
if($installBuzz -or ($existingBuzz -and $values.Action -eq 'repair' -and $existing.status -in @('installing','recovery-required'))){
  $buzz=Resolve-OpenCCBuzzSelection $values.DiscoveryFile $root
}
$skipNative=$values.Action -eq 'install' -and $values.InstallNative -eq '0'
$applications=@(Resolve-OpenCCApplications $values.DiscoveryFile $root $values.Action -IncludePreview:($values.IncludeBeta -eq '1') -SkipNative:$skipNative -AllowEmpty:($installBuzz -or $existingBuzz))
Assert-OpenCCSelectedIdle $applications $root
if($values.Action -ne 'uninstall' -and !(Test-FSPath -LiteralPath (Join-Path $PSScriptRoot 'Core/PAYLOAD.json'))){& "$PSScriptRoot/Extract-Core.ps1"}
Set-InstallerProgress 'dispatch' 'Checking installed applications and action'
if($values.Action -eq 'install'){
  $targets=@($applications|ForEach-Object {$_.path})
  $installStarted=$true
  & "$PSScriptRoot/Install.ps1" -InstallRoot $root -ModelCacheRoot $values.ModelCacheRoot -Target $targets -PlanOnly:$PlanOnly -TargetProgress $targetProgress -OperationResult $operation -BuzzSelection $buzz
}else{
  Assert-DirectoryChain $root
  $journalHash=Hash (Join-Path $root 'install-state.json')
  $journal=Get-OpenCCInstallationJournal $root
  if(!$journal){throw 'This folder is not an owned OpenCC installation.'}
  $prefix=$root.TrimEnd('\')+'\'
  $external=@($journal.files|Where-Object {!([IO.Path]::GetFullPath($_.path).StartsWith($prefix,[StringComparison]::OrdinalIgnoreCase))})
  if(($journal.hostTransactions -or ($journal.buzzConnection -and $journal.status -in @('installed','partial'))) -and ($values.Action -eq 'uninstall' -or $journal.status -eq 'partial')){
    foreach($name in @('Common.ps1','Recover.ps1','Repair.ps1','Uninstall.ps1')){
      if((Hash (Join-Path $root $name)) -ne (Hash (Join-Path $PSScriptRoot $name))){throw "Installed maintenance file changed; preserve it: $name"}
    }
    Confirm-OpenCCHostTransactions $journal
    if($PlanOnly){[pscustomobject]@{action=$values.Action;installRoot=$root;hostTransactions=$journal.hostTransactions}|ConvertTo-Json -Depth 5;return}
    $maintenanceStarted=$true
    $complete=Invoke-OpenCCHostTransactions $journal $values.Action $PSScriptRoot $targetProgress
    if($complete -and $values.Action -eq 'uninstall'){
      & (Join-Path $root 'Recover.ps1') -InstallRoot $journal.installRoot
    }
    $operation.partial=!$complete
  }elseif($journal.status -in @('installing','recovery-required') -and !$journal.se.Count -and !$journal.hostDirectories.Count -and !$external.Count){
    $maintenanceStarted=$true
    $recovery=& "$PSScriptRoot/InterruptedInstall.ps1" -InstallRoot $root -ExpectedJournalSha256 $journalHash -PlanOnly:$PlanOnly
    if($PlanOnly){$recovery|ConvertTo-Json -Depth 5;return}
    if($recovery.preservedCount){Write-Output "Preserved interrupted or changed files at $($recovery.preservedDirectory)"}
    if($values.Action -eq 'repair'){
      $targets=@($applications|ForEach-Object {$_.path})
      $installStarted=$true
      & "$PSScriptRoot/Install.ps1" -InstallRoot $root -ModelCacheRoot $journal.modelCache -Target $targets -TargetProgress $targetProgress -OperationResult $operation -BuzzSelection $buzz
    }
  }else{
    foreach($name in @('Common.ps1','Recover.ps1','Repair.ps1','Uninstall.ps1')){
      if((Hash (Join-Path $root $name)) -ne (Hash (Join-Path $PSScriptRoot $name))){throw "Installed maintenance file changed; preserve it: $name"}
    }
    if($PlanOnly){[pscustomobject]@{action=$values.Action;installRoot=$root;hosts=$journal.hosts}|ConvertTo-Json -Depth 5;return}
    $maintenanceStarted=$true
    if($values.Action -eq 'repair'){
      & (Join-Path $root 'Repair.ps1') -PackageRoot $PSScriptRoot
    }
    else {
      & (Join-Path $root 'Recover.ps1') -InstallRoot $journal.installRoot
      if($journal.status -in @('installing','recovery-required')){$recovery=[pscustomobject]@{action='recovered-interrupted'}}
    }
  }
}
if($operation.partial){
  $resultError='Some application locations need attention. See the result for each location.'
  exit 74
}
$openccProgressSucceeded=$true
}catch{
  $message=Get-OpenCCMaintenanceError $_.Exception.Message
  $code=if($_.Exception.Data['OpenCC.InstallationBusy']){73}else{1}
  $message=($message -replace '[\r\n]+',' ').Trim()
  $resultError=$message
  [IO.File]::WriteAllLines(($OptionsPath+'.error.ini'),@('[Failure]',('Message='+$message)),[Text.Encoding]::Unicode)
  Write-Error -Message $message -ErrorAction Continue
  exit $code
}finally{
  if(!$PlanOnly){
    try{Write-OpenCCOperationResults ($OptionsPath+'.results.txt') $values.Action $resultRows $root $targetProgress $openccProgressSucceeded $installStarted $maintenanceStarted $recovery $resultError}
    catch{Write-Warning 'Application results could not be written. The recovery journal remains authoritative.'}
  }
  if($held){$mutex.ReleaseMutex()}
  if($mutex){$mutex.Dispose()}
  if($openccProgressOwned){try{$global:OpenCCInstallerObserver.Finish($openccProgressSucceeded)}catch{};$global:OpenCCInstallerObserver=$null}
}
