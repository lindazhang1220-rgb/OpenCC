# Presentation only. The normal installer journal owns recovery.
function Test-OpenCCTargetJournalEntry($Journal,$Row) {
  if(!$Journal){return $false}
  if(@($Journal.se|Where-Object {$_.path -ieq $Row.path}).Count){return $true}
  $targetDir=Split-Path $Row.path -Parent
  $names=if($Row.kind -eq 'SubtitleEdit'){@('OpenCC.SE.Adapter.json')}else{
    @('opencc/OpenCC.exe','opencc/validation-config.json','msvcp140_1.dll','opencc_msvcp140_1_original.dll')+@(Vc-Companions)
  }
  $paths=@($names|ForEach-Object {Join-Path $targetDir $_})
  if($Row.kind -eq 'AutoSubs' -and @($Journal.hostDirectories|Where-Object {$_ -ieq (Join-Path $targetDir 'opencc')}).Count){return $true}
  return @($Journal.files|Where-Object {$_.path -in $paths}).Count -gt 0
}

function Write-OpenCCOperationResults(
  [string]$OutputPath,[string]$Action,[object[]]$Rows,[string]$Root,[hashtable]$TargetProgress,
  [bool]$Succeeded,[bool]$InstallStarted,[bool]$MaintenanceStarted,$Recovered,[string]$ErrorMessage
){
  $journal=$null
  $journalPath=$null
  $lines=[Collections.Generic.List[string]]::new()
  if($ErrorMessage){$lines.Add($ErrorMessage);$lines.Add('')}
  if($Root){
    $journalPath=Join-Path $Root 'install-state.json'
    try{$journal=Get-OpenCCInstallationJournal $Root}catch{$lines.Add('Installation record could not be verified. Existing files should be preserved.')}
  }
  if($Recovered){
    $lines.Add('Earlier interrupted installation: recovery completed.')
    if($Recovered.preservedDirectory){$lines.Add("Preserved files: $($Recovered.preservedDirectory)")}
  }
  if($journal){$lines.Add("Installation record ($($journal.status)): $journalPath")}
  if($lines.Count){$lines.Add('')}
  foreach($row in $Rows){
    $eligible=if($Action -eq 'install'){$row.supported -and !$row.owned}else{$row.owned}
    $phase=$TargetProgress[[string]$row.path]
    $targetRecord=Test-OpenCCTargetJournalEntry $journal $row
    $transaction=@($journal.hostTransactions|Where-Object {$_.path -ieq $row.path})|Select-Object -First 1
    if(!$eligible){
      $reason=if($row.label -eq 'OpenCC built in'){'OpenCC built in'}elseif(!$row.supported){'Unsupported version'}elseif($row.owned){'Already managed here'}else{'Not managed at this location'}
      $status="Skipped - $reason"
    }elseif($phase -eq 'uninstalled'){
      $status='Uninstalled'
    }elseif($phase -eq 'retained' -or (!$Succeeded -and $Action -eq 'repair' -and $phase -ne 'committed' -and $transaction.status -eq 'committed')){
      $status='Installed - existing integration retained'
    }elseif($phase -eq 'committed' -or (!$Succeeded -and $Action -ne 'uninstall' -and $transaction.status -eq 'committed')){
      $status=if($Action -eq 'repair'){'Recovered and installed'}else{'Installed'}
    }elseif($Succeeded){
      $status=switch($Action){'install'{'Installed'} 'repair'{'Repaired'} 'uninstall'{'Uninstalled'}}
      if($Recovered -and $Action -eq 'repair'){$status='Recovered and installed'}
      if($Recovered -and $Action -eq 'uninstall'){$status='Interrupted installation recovered'}
    }else{
      $status=switch($phase){
        'applied' {'Processed - host integration completed; installation not committed'}
        'applying' {'Failed - host integration interrupted'}
        'checking' {'Failed - host preflight'}
        'recovering' {'Failed - host recovery stopped'}
        'removing' {'Failed - host removal stopped'}
        default {if($MaintenanceStarted -and !$InstallStarted){'Unconfirmed - shared maintenance stopped'}else{'Not processed'}}
      }
    }
    $lines.Add("$($row.name) $($row.version) - $status")
    $lines.Add("Application: $($row.path)")
    if($eligible -and $transaction.error){$lines.Add("Detail: $($transaction.error)")}
    if($eligible -and $targetRecord){
      if($Succeeded -or $transaction.status -eq 'committed'){$lines.Add("Recovery record: $journalPath")}
      else{$lines.Add("Recovery record retained ($($journal.status)); restoration not confirmed: $journalPath")}
    }elseif($eligible -and !$Succeeded -and $InstallStarted){
      if(!$journal -and $phase -in @('applying','applied')){$lines.Add('Recovery record could not be confirmed; preserve the application files.')}
      else{$lines.Add('No target-specific writes recorded.')}
    }elseif($eligible -and !$Succeeded -and $MaintenanceStarted -and $phase -ne 'uninstalled'){
      $lines.Add('Review the installation record before retrying maintenance.')
    }
    $lines.Add('')
  }
  if(!$Rows.Count){$lines.Add('No application results are available.')}
  [IO.File]::WriteAllLines($OutputPath,$lines,[Text.Encoding]::Unicode)
}
