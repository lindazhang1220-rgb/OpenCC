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
. "$PSScriptRoot/HostAppend.ps1"
. "$PSScriptRoot/ReleaseUpgrade.ps1"
. "$PSScriptRoot/StockBuzzSetup.ps1"
$openccProgressOwned=$false;$openccProgressSucceeded=$false
$mutex=$null;$held=$false
$skipNative=$false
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
$existingBuzz=$null -ne $existing -and $existing.buzzConnection -eq $true
$installBuzz=$values.Action -eq 'install' -and !$existing.stockBuzz -and $values.InstallBuzz -eq '1'
$recoverInterruptedBuzz=$existingBuzz -and $values.Action -eq 'repair' -and $existing.status -in @('installing','recovery-required')
if($installBuzz -or $recoverInterruptedBuzz){
  $buzz=Resolve-OpenCCBuzzSelection $values.DiscoveryFile $root -AllowMissing:$recoverInterruptedBuzz
  if($existingBuzz -and $values.Action -eq 'install' -and $buzz.version -cne '1.4.5'){$buzz=$null;$installBuzz=$false}
}
$skipNative=$values.Action -eq 'install' -and $values.InstallNative -eq '0'
$applications=@(Resolve-OpenCCApplications $values.DiscoveryFile $root $values.Action -IncludePreview:($values.IncludeBeta -eq '1') -SkipNative:$skipNative -AllowEmpty:($values.Action -eq 'install' -or $existingBuzz -or $existing.standaloneOnly))
if($values.Action -eq 'install'){Assert-OpenCCInstallLocation $applications $root}
Assert-OpenCCSelectedIdle $applications $root
$fileHostTargets=@($applications | Where-Object {$_.kind -in @('Aegisub','VLC','PotPlayer')})
$applications=@($applications | Where-Object {$_.kind -notin @('Aegisub','VLC','PotPlayer')})
if($values.Action -ne 'uninstall' -and ($values.Action -ne 'install' -or !$existing -or $applications.Count -or $buzz) -and
   !(Test-FSPath -LiteralPath (Join-Path $PSScriptRoot 'Core/PAYLOAD.json'))){& "$PSScriptRoot/Extract-Core.ps1"}
Set-InstallerProgress 'dispatch' 'Checking installed applications and action'
if($values.Action -eq 'install'){
  $installStarted=$true
  if($existing){
    if(!$PlanOnly){Update-OpenCCRelease $existing $PSScriptRoot}
    foreach($row in $existing.hosts){$targetProgress[$row.path]='retained'}
    Add-OpenCCApplications $existing $applications $buzz $PSScriptRoot $targetProgress $operation -PlanOnly:$PlanOnly
  }else{
    $targets=@($applications|ForEach-Object {$_.path})
    & "$PSScriptRoot/Install.ps1" -InstallRoot $root -ModelCacheRoot $values.ModelCacheRoot -Target $targets -StandaloneOnly:(!$targets.Count -and !$buzz) -PlanOnly:$PlanOnly -TargetProgress $targetProgress -OperationResult $operation -BuzzSelection $buzz
  }
  if(!$PlanOnly -and !$operation.partial -and $fileHostTargets.Count){
    $active=Get-OpenCCInstallationJournal $root
    if(!$active -or $active.status -ne 'installed'){throw 'Finish installing OpenCC before adding a host.'}
    foreach($target in $fileHostTargets){
      $targetProgress[$target.path]='checking'
      if($target.kind -eq 'VLC'){Set-OpenCCVlcIntegration $active $target $PSScriptRoot}
      elseif($target.kind -eq 'PotPlayer'){Set-OpenCCPotPlayerIntegration $active $target $PSScriptRoot}
      else{Set-OpenCCAegisubIntegration $active $target $PSScriptRoot}
      $targetProgress[$target.path]='installed'
    }
  }
  if(!$skipNative -and !$PlanOnly -and !$operation.partial){
    foreach($hostRow in @(Get-OpenCCStemHosts $root | Where-Object status -eq 'ready')){
      $exit=Connect-OpenCCStemHost $root $hostRow.id
      if($exit -ne 0){throw "Could not connect $($hostRow.name). Close it and retry."}
    }
  }
}else{
  Assert-DirectoryChain $root
  $journalHash=Hash (Join-Path $root 'install-state.json')
  $journal=Get-OpenCCInstallationJournal $root
  if(!$journal){throw 'This folder is not an owned OpenCC installation.'}
  Confirm-OpenCCStockBuzzEntry $journal
  if(!$PlanOnly -and $journal.vlc.Count -and !$journal.pendingHostAppend){
    foreach($known in @($journal.vlc)){
      $remove=$values.Action -eq 'uninstall'
      Set-OpenCCVlcIntegration $journal $known $PSScriptRoot -Remove:$remove
      $targetProgress[$known.path]=if($remove){'uninstalled'}else{'repaired'}
    }
    $journalHash=Hash (Join-Path $root 'install-state.json')
  }
  if(!$PlanOnly -and $journal.potplayer.Count -and !$journal.pendingHostAppend){
    foreach($known in @($journal.potplayer)){
      $remove=$values.Action -eq 'uninstall'
      Set-OpenCCPotPlayerIntegration $journal $known $PSScriptRoot -Remove:$remove
      $targetProgress[$known.path]=if($remove){'uninstalled'}else{'repaired'}
    }
    $journalHash=Hash (Join-Path $root 'install-state.json')
  }
  if(!$PlanOnly -and $journal.aegisub.Count -and !$journal.pendingHostAppend){
    foreach($known in @($journal.aegisub)){
      if($values.Action -eq 'repair'){
        Set-OpenCCAegisubIntegration $journal $known $PSScriptRoot
        $targetProgress[$known.path]='repaired'
      }else{
        Remove-OpenCCAegisubIntegration $journal $known
        $targetProgress[$known.path]='uninstalled'
      }
    }
    $journalHash=Hash (Join-Path $root 'install-state.json')
  }
  if($journal.pendingHostAppend){
    foreach($name in @('Common.ps1','Recover.ps1','Repair.ps1','Uninstall.ps1')){
      if((Hash (Join-Path $root $name)) -ne (Hash (Join-Path $PSScriptRoot $name))){throw "Installed maintenance file changed; preserve it: $name"}
    }
    Confirm-OpenCCHostTransactions $journal
    $maintenanceStarted=$true
    Undo-OpenCCAppendPreparation $journal -PlanOnly:$PlanOnly
    if($PlanOnly){[pscustomobject]@{action=$values.Action;installRoot=$root;pendingApplicationAddition=$true}|ConvertTo-Json;return}
    if($values.Action -eq 'repair'){
      foreach($row in $journal.hosts){$targetProgress[$row.path]='retained'}
      $openccProgressSucceeded=$true
      'The interrupted application addition was cleaned up. Reopen the installer, click Rescan and choose Install to add the application.'
      return
    }
  }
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
      Restore-OpenCCStockBuzzEntry $journal
      & (Join-Path $root 'Recover.ps1') -InstallRoot $journal.installRoot -StockBuzzRestored
    }elseif($complete -and $values.Action -eq 'repair'){
      Complete-OpenCCStockBuzzEntry $journal $PSScriptRoot -Repair
    }
    $operation.partial=!$complete
  }elseif($journal.status -in @('installing','recovery-required') -and !$journal.se.Count -and !$journal.hostDirectories.Count -and !$external.Count){
    $maintenanceStarted=$true
    $recovery=& "$PSScriptRoot/InterruptedInstall.ps1" -InstallRoot $root -ExpectedJournalSha256 $journalHash -PlanOnly:$PlanOnly
    if($PlanOnly){$recovery|ConvertTo-Json -Depth 5;return}
    if($recovery.preservedCount){Write-Output "Preserved interrupted or changed files at $($recovery.preservedDirectory)"}
    if($values.Action -eq 'repair'){
      $targets=@($applications|ForEach-Object {$_.path})
      if($recoverInterruptedBuzz -and !$buzz -and !$targets.Count){
        $openccProgressSucceeded=$true
        'The interrupted installation was cleaned up. Install a supported Buzz release to add OpenCC again.'
        return
      }
      $installStarted=$true
      & "$PSScriptRoot/Install.ps1" -InstallRoot $root -ModelCacheRoot $journal.modelCache -Target $targets -StandaloneOnly:($journal.standaloneOnly -eq $true -and !$targets.Count -and !$buzz) -TargetProgress $targetProgress -OperationResult $operation -BuzzSelection $buzz
    }
  }else{
    foreach($name in @('Common.ps1','Recover.ps1','Repair.ps1','Uninstall.ps1')){
      if((Hash (Join-Path $root $name)) -ne (Hash (Join-Path $PSScriptRoot $name))){throw "Installed maintenance file changed; preserve it: $name"}
    }
    if($PlanOnly){[pscustomobject]@{action=$values.Action;installRoot=$root;hosts=$journal.hosts}|ConvertTo-Json -Depth 5;return}
    $maintenanceStarted=$true
    if($values.Action -eq 'repair'){
      Restore-OpenCCLiveRepairDirectories $journal $PSScriptRoot
      & (Join-Path $root 'Repair.ps1') -PackageRoot $PSScriptRoot
      Complete-OpenCCStockBuzzEntry $journal $PSScriptRoot -Repair
    }
    else {
      Restore-OpenCCStockBuzzEntry $journal
      & (Join-Path $root 'Recover.ps1') -InstallRoot $journal.installRoot -StockBuzzRestored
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
    try{Write-OpenCCOperationResults ($OptionsPath+'.results.txt') $values.Action $resultRows $root $targetProgress $openccProgressSucceeded $installStarted $maintenanceStarted $recovery $resultError -SkipNative:$skipNative}
    catch{Write-Warning 'Application results could not be written. The recovery journal remains authoritative.'}
  }
  if($held){$mutex.ReleaseMutex()}
  if($mutex){$mutex.Dispose()}
  if($openccProgressOwned){try{$global:OpenCCInstallerObserver.Finish($openccProgressSucceeded)}catch{};$global:OpenCCInstallerObserver=$null}
}
