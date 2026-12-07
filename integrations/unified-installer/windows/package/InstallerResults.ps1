function Write-OpenCCOperationResults(
  [string]$OutputPath,[string]$Action,[object[]]$Rows,[string]$Root,[hashtable]$TargetProgress,
  [bool]$Succeeded,[bool]$InstallStarted,[bool]$MaintenanceStarted,$Recovered,[string]$ErrorMessage
){
  $journal=if($Root){Get-OpenCCInstallationJournal $Root}
  $lines=[Collections.Generic.List[string]]::new()
  if($ErrorMessage){$lines.Add((Get-OpenCCSetupText 'failure' 'OpenCC Setup could not finish.'))}
  if($Succeeded){$lines.Add($(if($Action -eq 'uninstall'){'OpenCC - '+(Get-OpenCCSetupText 'removed' 'Removed')}else{'OpenCC - '+(Get-OpenCCSetupText 'installed' 'Installed')}))}
  foreach($row in @(Get-OpenCCProductApplications $Rows)){
    $name=if($row.kind -eq 'SubtitleEdit'){'Subtitle Edit'}else{$row.kind}
    $phase=$TargetProgress[[string]$row.path]
    $status=switch($phase){
      'committed' {Get-OpenCCSetupText 'installed' 'Installed'}
      'installed' {Get-OpenCCSetupText 'installed' 'Installed'}
      'uninstalled' {Get-OpenCCSetupText 'removed' 'Removed'}
      'repaired' {Get-OpenCCSetupText 'updated' 'Updated'}
      'retained' {Get-OpenCCSetupText 'installed' 'Installed'}
      default {
        if($row.label -in @('OpenCC built in','OpenCC installed')){Get-OpenCCSetupText 'installed' 'Installed'}
        elseif($phase){Get-OpenCCSetupText 'failure' 'Installation incomplete'}
        elseif(!$Succeeded -and $InstallStarted){Get-OpenCCSetupText 'ready' 'Ready to install'}
      }
    }
    if($status){$lines.Add($name+' '+$row.version+' - '+$status)}
  }
  if($journal.stockBuzz.status -eq 'committed'){$lines.Add('Buzz - '+(Get-OpenCCSetupText 'installed' 'Installed'))}
  if($Root -and $Action -ne 'uninstall'){
    foreach($hostRow in @(Get-OpenCCStemHosts $Root)){
      $status=if($hostRow.status -eq 'connected'){Get-OpenCCSetupText 'installed' 'Installed'}else{Get-OpenCCSetupText 'ready' 'Ready to install'}
      $lines.Add($hostRow.name+' '+$hostRow.version+' - '+$status)
    }
  }
  [IO.File]::WriteAllLines($OutputPath,$lines,[Text.Encoding]::Unicode)
}
