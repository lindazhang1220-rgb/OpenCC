# Shared payload ownership stays in install-state.json. The per-host rows are
# commit markers, saved with the same file and executable recovery records.
function Save-OpenCCHostTransactions($State) {
  $root=$State.installRoot
  $observations=Join-Path $root 'observations'
  $draft=Join-Path $observations ('host-transaction-'+[Guid]::NewGuid().ToString('N')+'.tmp')
  $statePath=Join-Path $root 'install-state.json'
  try {
    Assert-DirectoryChain $root
    if(!(Test-FSPath -LiteralPath $observations)){New-FSDirectory $observations|Out-Null}
    Assert-DirectoryChain $observations
    $bytes=[Text.UTF8Encoding]::new($false).GetBytes(($State|ConvertTo-Json -Depth 20))
    Write-NewBytes $draft $bytes
    Replace-FSFile $draft $statePath $null
  } catch {
    $failure=[IO.IOException]::new('The host transaction journal could not be saved. Keep the last verified journal and any staged files.', $_.Exception)
    $failure.Data['OpenCC.HostJournalFailure']=$true
    throw $failure
  }
}

function Get-OpenCCHostOwnedPaths($HostEntry) {
  $dir=Split-Path $HostEntry.path -Parent
  $names=switch($HostEntry.kind) {
    'AutoSubs' { @('opencc/OpenCC.exe','opencc/validation-config.json','msvcp140_1.dll','opencc_msvcp140_1_original.dll')+@(Vc-Companions) }
    'SubtitleEdit' { 'OpenCC.SE.Adapter.json' }
    default { throw 'Unknown host in the installation journal.' }
  }
  foreach($name in $names){[IO.Path]::GetFullPath((Join-Path $dir $name))}
}

function Confirm-OpenCCHostTransactions($State) {
  $withoutNativeHosts=(($State.standaloneOnly -eq $true -or $State.buzzVersion -cin @('1.4.2','1.4.3','1.4.4','1.4.5') -or $State.buzzConnection -eq $true) -and
    @($State.hosts).Count -eq 0 -and @($State.hostTransactions).Count -eq 0)
  if(!$withoutNativeHosts -and (!$State.hostTransactions -or @($State.hostTransactions).Count -ne @($State.hosts).Count)){
    throw 'Host transaction list does not match the installation journal.'
  }
  $owners=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
  $hosts=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
  $transactionPaths=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
  $prefix=$State.installRoot.TrimEnd('\')+'\'
  foreach($entry in $State.hosts){
    $path=[IO.Path]::GetFullPath($entry.path)
    $directory=(Split-Path $path -Parent).TrimEnd('\')+'\'
    if($entry.path -ine $path -or !$hosts.Add($path) -or $path.StartsWith($prefix,[StringComparison]::OrdinalIgnoreCase) -or $prefix.StartsWith($directory,[StringComparison]::OrdinalIgnoreCase)){throw 'Invalid host ownership in the transaction journal.'}
    foreach($ownedPath in @(Get-OpenCCHostOwnedPaths $entry)){
      if(!$owners.Add($ownedPath)){throw 'Host transaction ownership overlaps.'}
    }
  }
  foreach($transaction in $State.hostTransactions){
    if(!$hosts.Contains($transaction.path) -or !$transactionPaths.Add($transaction.path) -or
       $transaction.status -notin @('pending','applying','failed','committed','removing','removed','remove-failed')){
      throw 'Invalid per-application transaction record.'
    }
  }
  foreach($file in $State.files){
    $path=[IO.Path]::GetFullPath($file.path)
    if(!$path.StartsWith($prefix,[StringComparison]::OrdinalIgnoreCase) -and !$owners.Contains($path)){
      throw 'Journal contains a file outside the application and plugin paths.'
    }
  }
  foreach($item in $State.se){
    if(@($State.hosts|Where-Object {$_.kind -eq 'SubtitleEdit' -and $_.path -ieq $item.path}).Count -ne 1){throw 'Journal contains an unbound Subtitle Edit record.'}
  }
  foreach($dir in $State.hostDirectories){
    if(!$owners.Contains([IO.Path]::GetFullPath((Join-Path $dir 'OpenCC.exe')))){throw 'Journal contains an unbound application directory.'}
  }
}

function Get-OpenCCSharedHostSource($State,[string]$Relative) {
  $source=Join-Path $State.installRoot $Relative
  $owned=@($State.files|Where-Object {$_.path -ieq $source})
  if($owned.Count -ne 1 -or (Hash $source) -cne $owned[0].sha256){throw "Verified shared file is unavailable: $Relative"}
  return $owned[0]
}

function Add-OpenCCHostFile($State,[string]$Source,[string]$Destination,[string]$Expected) {
  Assert-DirectoryChain (Split-Path $Destination -Parent)
  if((Test-FSPath -LiteralPath $Destination) -or (Hash $Source) -cne $Expected){throw "Application entry changed: $Destination"}
  $State.files+=@{path=$Destination;sha256=$Expected}
  Save-OpenCCHostTransactions $State
  Copy-New $Source $Destination
  if((Hash $Destination) -cne $Expected){throw 'Application entry copy failed verification.'}
}

function Add-OpenCCHostIntegration($State,$Entry,[string]$PackageRoot) {
  $root=$State.installRoot
  $dir=Split-Path $Entry.path -Parent
  if($Entry.kind -eq 'AutoSubs'){
    $ui=Get-OpenCCSharedHostSource $State 'ui/OpenCC.exe'
    $config=Get-OpenCCSharedHostSource $State 'ui/validation-config.json'
    $proxy=Get-OpenCCSharedHostSource $State "adapters/autosubs-$($Entry.version).dll"
    $system=Join-Path $PackageRoot 'Support/VC/msvcp140_1.dll'
    $systemSha=Hash $system
    Assert-MicrosoftRuntime $system
    $plugin=Join-Path $dir 'opencc'
    $State.hostDirectories+=,$plugin
    Save-OpenCCHostTransactions $State
    New-FSDirectory $plugin|Out-Null
    Add-OpenCCHostFile $State $ui.path (Join-Path $plugin 'OpenCC.exe') $ui.sha256
    Add-OpenCCHostFile $State $config.path (Join-Path $plugin 'validation-config.json') $config.sha256
    Add-OpenCCHostFile $State $system (Join-Path $dir 'opencc_msvcp140_1_original.dll') $systemSha
    Add-OpenCCHostFile $State $proxy.path (Join-Path $dir 'msvcp140_1.dll') $proxy.sha256
    foreach($name in (Vc-Companions)){
      $destination=Join-Path $dir $name
      if(Test-FSPath -LiteralPath $destination){Assert-MicrosoftRuntime $destination;continue}
      $source=Join-Path $PackageRoot ('Support/VC/'+$name)
      Assert-MicrosoftRuntime $source
      Add-OpenCCHostFile $State $source $destination (Hash $source)
    }
  }else{
    $config=Get-OpenCCSharedHostSource $State 'adapters/OpenCC.SE.Adapter.json'
    Add-OpenCCHostFile $State $config.path (Join-Path $dir 'OpenCC.SE.Adapter.json') $config.sha256
    $stage=$Entry.path+'.opencc-patched';$backup=$Entry.path+'.opencc-original';$patched=(Get-SeIdentity $Entry.hash).patched
    $State.se+=@{path=$Entry.path;original=$Entry.hash;patched=$patched;backup=$backup;temporary=$stage}
    Save-OpenCCHostTransactions $State
    $prepared=(& (Join-Path $root 'adapters/se/SeInstallBridge.ps1') -Action Prepare -TargetPath $Entry.path -StagePath $stage | ConvertFrom-Json)
    if($prepared.patchedSha256 -ne $patched -or (Hash $stage) -ne $patched -or (Hash $Entry.path) -ne $Entry.hash){throw 'SE patch generation or identity check failed.'}
    Check-Stopped $Entry.path
    [IO.File]::Replace($stage,$Entry.path,$backup)
    if((Hash $Entry.path) -ne $patched -or (Hash $backup) -ne $Entry.hash){throw 'SE replacement verification failed.'}
  }
}

function Assert-OpenCCHostIntegrationReady($Entry,[string]$PackageRoot) {
  $dir=Split-Path $Entry.path -Parent
  Assert-DirectoryChain $dir
  Check-Stopped $Entry.path
  if((Hash $Entry.path) -ne $Entry.hash){throw 'Host changed after preflight.'}
  if($Entry.kind -eq 'SubtitleEdit'){
    $probe=(& (Join-Path $PackageRoot 'Support/adapters/se/SeInstallBridge.ps1') -Action Probe -TargetPath $Entry.path|ConvertFrom-Json)
    if($probe.classification -ne 'supported-original'){throw 'SE staging interface rejected host identity.'}
    $reserved=@('OpenCC.SE.Adapter.json','SubtitleEdit.exe.opencc-original','SubtitleEdit.exe.opencc-patched','SubtitleEdit.exe.opencc-restore','SubtitleEdit.exe.opencc-replaced')
  }else{
    $reserved=@('opencc','msvcp140_1.dll','opencc_msvcp140_1_original.dll')
    foreach($name in (Vc-Companions)){
      $path=Join-Path $dir $name
      if(Test-FSPath -LiteralPath $path){Assert-MicrosoftRuntime $path}
    }
  }
  foreach($name in $reserved){
    if(Test-FSPath -LiteralPath (Join-Path $dir $name)){throw "Destination already exists: $dir/$name"}
  }
}

function Assert-OpenCCOwnedHostFile([string]$Path,[string]$Expected) {
  if($Expected -cnotmatch '^[0-9a-f]{64}$'){throw 'Invalid owned file identity.'}
  if(!(Test-FSPath -LiteralPath $Path)){return}
  $item=Get-FSItem -LiteralPath $Path -Force
  if($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -or (Hash $Path) -cne $Expected){throw "Owned file changed; preserve it: $Path"}
}

function Clear-OpenCCHostIntegration($State,$Entry,[string]$PackageRoot) {
  $directory=Split-Path $Entry.path -Parent
  Assert-DirectoryChain $directory
  Check-Stopped $Entry.path
  $known=@(Get-OpenCCHostOwnedPaths $Entry)
  $files=@($State.files|Where-Object {[IO.Path]::GetFullPath($_.path) -in $known})
  $se=@($State.se|Where-Object {$_.path -ieq $Entry.path})
  $directoryPath=if($Entry.kind -eq 'AutoSubs'){Join-Path $directory 'opencc'}
  $managedDirectory=$directoryPath -and @($State.hostDirectories|Where-Object {$_ -ieq $directoryPath}).Count -eq 1
  if($se.Count -gt 1 -or ($se.Count -and $Entry.kind -ne 'SubtitleEdit')){throw 'Invalid recovery entry for application.'}
  foreach($file in $files){
    $parent=Split-Path $file.path -Parent
    if(Test-FSPath -LiteralPath $parent){Assert-DirectoryChain $parent}
    Assert-OpenCCOwnedHostFile $file.path $file.sha256
  }
  if($managedDirectory -and (Test-FSPath -LiteralPath $directoryPath)){Assert-DirectoryChain $directoryPath}
  if($se.Count){
    $record=$se[0];$identity=Get-SeIdentity $Entry.hash
    $backup=$Entry.path+'.opencc-original';$temporary=$Entry.path+'.opencc-patched'
    $replaced=$Entry.path+'.opencc-replaced';$restore=$Entry.path+'.opencc-restore'
    if($record.original -ne $Entry.hash -or !(Test-SePatchIdentity $identity $record.patched) -or $record.backup -ine $backup -or $record.temporary -ine $temporary -or $Entry.version -ne $identity.version){throw 'SE recovery identity differs.'}
    $current=Hash $Entry.path
    if($current -notin @($record.original,$record.patched)){throw 'SE host changed; preserve it.'}
    Assert-OpenCCOwnedHostFile $Entry.path $current
    Assert-OpenCCOwnedHostFile $backup $record.original
    Assert-OpenCCOwnedHostFile $temporary $record.patched
    Assert-OpenCCOwnedHostFile $restore $record.original
    Assert-OpenCCOwnedHostFile $replaced $record.patched
    if($current -eq $record.patched){
      if(!(Test-FSPath -LiteralPath $backup -PathType Leaf) -or (Test-FSPath -LiteralPath $replaced)){throw 'SE backup missing or replaced file present; preserve it.'}
      if(!(Test-FSPath -LiteralPath $restore)){
        $bridge=Join-Path $PackageRoot 'Support/adapters/se/SeInstallBridge.ps1'
        $prepared=(& $bridge -Action PrepareRestore -TargetPath $Entry.path -BackupPath $backup -StagePath $restore -RecordedTargetPath $Entry.path -RecordedOriginalSha256 $record.original -RecordedPatchedSha256 $record.patched|ConvertFrom-Json)
        if($prepared.originalSha256 -ne $record.original){throw 'SE restore stage mismatch.'}
      }
      if((Hash $Entry.path) -ne $record.patched -or (Hash $restore) -ne $record.original){throw 'SE changed before restore.'}
      Check-Stopped $Entry.path
      [IO.File]::Replace($restore,$Entry.path,$replaced)
      if((Hash $Entry.path) -ne $record.original -or (Hash $replaced) -ne $record.patched){throw 'SE restore verification failed.'}
    }
    foreach($path in @($replaced,$restore,$backup,$temporary)){
      if(Test-FSPath -LiteralPath $path){Remove-FSItem -LiteralPath $path -Force}
    }
  }
  foreach($file in $files){
    if(Test-FSPath -LiteralPath $file.path){
      Assert-OpenCCOwnedHostFile $file.path $file.sha256
      Remove-FSItem -LiteralPath $file.path -Force
    }
  }
  if($managedDirectory -and (Test-FSPath -LiteralPath $directoryPath) -and @(Get-FSChildren -LiteralPath $directoryPath -Force).Count -eq 0){Remove-FSItem -LiteralPath $directoryPath -Force}
  $State.files=@($State.files|Where-Object {[IO.Path]::GetFullPath($_.path) -notin $known})
  $State.se=@($State.se|Where-Object {$_.path -ine $Entry.path})
  if($managedDirectory){$State.hostDirectories=@($State.hostDirectories|Where-Object {$_ -ine $directoryPath})}
}

function Invoke-OpenCCHostTransactions($State,[ValidateSet('install','repair','uninstall')][string]$Action,[string]$PackageRoot,[hashtable]$TargetProgress) {
  Confirm-OpenCCHostTransactions $State
  $removing=$Action -eq 'uninstall'
  $State.status='partial'
  Save-OpenCCHostTransactions $State
  Set-InstallerProgress $(if($removing){'restore-host'}else{'integrate-host'}) 'Processing installed applications' $State.hosts.Count
  foreach($entry in $State.hosts){
    $transaction=@($State.hostTransactions|Where-Object {$_.path -ieq $entry.path})[0]
    if((!$removing -and $transaction.status -eq 'committed') -or ($removing -and $transaction.status -eq 'removed')){
      if($null -ne $TargetProgress){$TargetProgress[$entry.path]=$(if($removing){'uninstalled'}else{'retained'})}
      Complete-InstallerProgressItem
      continue
    }
    $phase='checking'
    try{
      if($removing){
        $phase='removing'
        $transaction.status='removing'
        Save-OpenCCHostTransactions $State
        Clear-OpenCCHostIntegration $State $entry $PackageRoot
        $transaction.status='removed'
      }else{
        if($transaction.status -ne 'pending'){
          $phase='recovering'
          Clear-OpenCCHostIntegration $State $entry $PackageRoot
          $transaction.status='pending'
          Save-OpenCCHostTransactions $State
        }
        $phase='checking'
        Assert-OpenCCHostIntegrationReady $entry $PackageRoot
        $phase='applying'
        $transaction.status='applying'
        Save-OpenCCHostTransactions $State
        Add-OpenCCHostIntegration $State $entry $PackageRoot
        $transaction.status='committed'
      }
      $transaction.error=$null
      Save-OpenCCHostTransactions $State
      if($null -ne $TargetProgress){$TargetProgress[$entry.path]=$(if($removing){'uninstalled'}else{'committed'})}
    }catch{
      if($_.Exception.Data['OpenCC.HostJournalFailure']){throw}
      $transaction.status=if($removing){'remove-failed'}else{'failed'}
      $transaction.error=($_.Exception.Message -replace '[\r\n]+',' ').Trim()
      Save-OpenCCHostTransactions $State
      if($null -ne $TargetProgress){$TargetProgress[$entry.path]=$phase}
      Write-Warning ("Application failed: {0}: {1}" -f $entry.path,$transaction.error)
    }
    Complete-InstallerProgressItem
  }
  $wanted=if($removing){'removed'}else{'committed'}
  $remaining=@($State.hostTransactions|Where-Object {$_.status -ne $wanted}).Count
  if(!$removing -and !$remaining){$State.status='installed';Save-OpenCCHostTransactions $State}
  return ($remaining -eq 0)
}
