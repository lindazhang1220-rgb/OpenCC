# Append to the installed release under the same installer root mutex.
function Get-OpenCCAppendRuntime($State,[string]$PackageRoot) {
  foreach($name in @('Common.ps1','Recover.ps1','Repair.ps1','Uninstall.ps1')){
    $owned=Get-OpenCCSharedHostSource $State $name
    if($owned.sha256 -cne (Hash (Join-Path $PackageRoot $name))){throw 'The installed release differs. Use its matching installer to add applications.'}
  }
  foreach($relative in @('ui/OpenCC.exe','runtime/TaskHostRunner.exe','worker/opencc-se-worker.exe','resources/distribution.json','adapters/OpenCC.SE.Adapter.dll')){
    $owned=Get-OpenCCSharedHostSource $State $relative
    if($owned.sha256 -cne (Hash (Package-Source $PackageRoot $relative))){throw 'The installed release differs. Use its matching installer to add applications.'}
  }
  $config=Get-OpenCCSharedHostSource $State 'ui/validation-config.json'
  $runtime=Get-Content -Raw -Encoding UTF8 -LiteralPath $config.path|ConvertFrom-Json
  $root=$State.installRoot
  if($runtime.workerExecutable -ine (Join-Path $root 'worker/opencc-se-worker.exe') -or
     $runtime.taskHostExecutable -ine (Join-Path $root 'runtime/TaskHostRunner.exe') -or
     $runtime.resourceDirectory -ine (Join-Path $root 'resources') -or $runtime.cacheDirectory -ine $State.modelCache){
    throw 'The installed runtime configuration does not belong to this installation.'
  }
  return $runtime
}

function Read-OpenCCAppendPreparation($State) {
  $record=$State.pendingHostAppend
  if(!$record -or $record.directory -cnotmatch '^host-add-[a-f0-9]{32}$'){throw 'Invalid application addition recovery record.'}
  $root=$State.installRoot
  $directory=Join-Path $root ('observations/'+$record.directory)
  $seConfig=Join-Path $root 'adapters/OpenCC.SE.Adapter.json'
  $buzzDirectory=Join-Path $root 'connections/Buzz'
  $rules=@{
    $seConfig='se-config.json'
    (Join-Path $buzzDirectory 'OpenCC.BuzzBridge.exe')='Buzz/OpenCC.BuzzBridge.exe'
    (Join-Path $buzzDirectory 'connection.json')='Buzz/connection.json'
    (Join-Path $buzzDirectory 'connection.backup.json')='Buzz/connection.backup.json'
  }
  $seen=@{}
  foreach($file in $record.files){
    if(!$rules.ContainsKey($file.path) -or $rules[$file.path] -cne $file.staged -or $seen.ContainsKey($file.path) -or
       $file.sha256 -cnotmatch '^[0-9a-f]{64}$' -or $file.fileId -cnotmatch '^[0-9a-f]{48}$' -or
       @($State.files|Where-Object {$_.path -ieq $file.path -and $_.sha256 -ceq $file.sha256}).Count -ne 1){
      throw 'Invalid application addition file ownership.'
    }
    $seen[$file.path]=$true
  }
  if(!$seen.Count -or @($seen.Keys|Where-Object {$_ -ine $seConfig}).Count -notin @(0,3)){throw 'Incomplete application addition ownership.'}
  return @{directory=$directory;files=@($record.files);paths=$seen;buzz=$buzzDirectory}
}

function Undo-OpenCCAppendPreparation($State,[switch]$PlanOnly) {
  $prepared=Read-OpenCCAppendPreparation $State
  $files=@()
  foreach($file in $prepared.files){
    foreach($location in @($file.path,(Join-Path $prepared.directory $file.staged))){
      if(Test-FSPath -LiteralPath $location){
        Assert-DirectoryChain (Split-Path $location -Parent)
        Assert-OpenCCOwnedHostFile $location $file.sha256
        if((Get-OpenCCOwnedFileIdentity $location) -cne $file.fileId){throw "Application addition file instance changed; preserve it: $location"}
        $files+=,$location
      }
    }
  }
  if($PlanOnly){return}
  $removeBuzz=@($files|Where-Object {(Split-Path $_ -Parent) -ieq $prepared.buzz}).Count -gt 0
  foreach($path in $files){Remove-FSItem -LiteralPath $path -Force}
  $dirs=@((Join-Path $prepared.directory 'Buzz'),$prepared.directory)
  if($removeBuzz){$dirs=@($prepared.buzz)+$dirs}
  foreach($dir in $dirs){
    if(Test-FSPath -LiteralPath $dir){
      Assert-DirectoryChain $dir
      if(@(Get-FSChildren -Force -LiteralPath $dir).Count -eq 0){Remove-FSItem -LiteralPath $dir -Force}
    }
  }
  $State.files=@($State.files|Where-Object {!$prepared.paths.ContainsKey($_.path)})
  $State.PSObject.Properties.Remove('pendingHostAppend')
  $State.status='installed'
  Save-OpenCCHostTransactions $State
}

function Sync-OpenCCInstalledScanner($State,[string]$PackageRoot,[switch]$PlanOnly) {
  $null=Get-OpenCCSharedHostSource $State 'Common.ps1'
  $root=$State.installRoot
  Assert-DirectoryChain $root
  foreach($name in @('Initialize-WindowsPowerShell.ps1','AegisubIntegration.ps1','VlcIntegration.ps1',
      'PotPlayerIntegration.ps1','InstallerDiscovery.ps1','BuzzConnection.ps1','ScanInstalledHosts.ps1','StemHostIntegration.ps1')){
    $source=Join-Path $PackageRoot $name
    $path=Join-Path $root $name
    $expected=Hash $source
    $rows=@($State.files | Where-Object path -ieq $path)
    if($rows.Count -gt 1){throw "Duplicate scanner ownership record: $name"}
    $row=$rows | Select-Object -First 1
    $exists=Test-FSPath -LiteralPath $path
    if($exists){
      if(!$row){throw "Preserve existing file: $path"}
      $actual=Hash $path
      Assert-OpenCCOwnedHostFile $path $actual
      if($actual -cne $row.sha256 -and $actual -cne $row.scannerUpdate){throw "Owned scanner file changed: $path"}
    }
    if($row.scannerUpdate -and $row.scannerUpdate -cne $expected){throw "Finish the pending scanner update first: $name"}
    if($exists -and $actual -ceq $expected -and !$row.scannerUpdate){continue}
    if($PlanOnly){continue}
    if(!$row){Add-OpenCCHostFile $State $source $path $expected;continue}
    if(!$exists -or $actual -cne $expected){
      $row | Add-Member -NotePropertyName scannerUpdate -NotePropertyValue $expected -Force
      Save-OpenCCHostTransactions $State
      $stage=$path+'.opencc-scanner-stage'
      if(!(Test-FSPath -LiteralPath $stage)){Copy-New $source $stage}
      Assert-OpenCCOwnedHostFile $stage $expected
      if($exists){Assert-OpenCCOwnedHostFile $path $actual; Replace-FSFile $stage $path $null}
      else{Move-FSFile $stage $path}
    }
    Assert-OpenCCOwnedHostFile $path $expected
    $row.sha256=$expected
    $row.PSObject.Properties.Remove('scannerUpdate')
    Save-OpenCCHostTransactions $State
  }
}

function Add-OpenCCApplications($State,[object[]]$Apps,$BuzzSelection,[string]$PackageRoot,
                               [hashtable]$TargetProgress,[hashtable]$Operation,[switch]$PlanOnly) {
  Confirm-OpenCCHostTransactions $State
  if($State.status -ne 'installed' -or $State.pendingHostAppend -or $State.stockBuzz.status -eq 'pending' -or
     @($State.hostTransactions|Where-Object {$_ -and $_.status -ne 'committed'}).Count){
    throw 'This installation needs attention. Use Repair or Uninstall before adding applications.'
  }
  if($BuzzSelection -and !(Test-OpenCCBuzzSupportedVersion $BuzzSelection.version)){
    throw 'Install a supported Buzz release, then click Rescan.'
  }
  Sync-OpenCCInstalledScanner $State $PackageRoot -PlanOnly:$PlanOnly
  if(!$Apps.Count -and !$BuzzSelection){return}
  $root=$State.installRoot
  $runtime=Get-OpenCCAppendRuntime $State $PackageRoot
  $newHosts=@()
  foreach($app in $Apps){
    $hostRecord=Detect-Host $app.path
    if($hostRecord.hash -cne $app.sha256 -or @($State.hosts|Where-Object path -ieq $hostRecord.path).Count){
      throw 'The installed application list changed. Return and click Rescan.'
    }
    Assert-OpenCCHostIntegrationReady $hostRecord $PackageRoot
    $newHosts+=,$hostRecord
  }
  $allHosts=@($State.hosts|Where-Object {$_})+@($newHosts)
  $allTransactions=@($State.hostTransactions|Where-Object {$_})+@(foreach($hostRecord in $newHosts){
    @{path=$hostRecord.path;status='pending';error=$null}
  })
  $test=[pscustomobject]@{installRoot=$root;hosts=$allHosts;hostTransactions=$allTransactions;buzzConnection=[bool]($State.buzzConnection -or $BuzzSelection);
    files=$State.files;se=$State.se;hostDirectories=$State.hostDirectories}
  Confirm-OpenCCHostTransactions $test
  $needsSe=@($newHosts|Where-Object kind -eq 'SubtitleEdit').Count -gt 0
  $seRelative='adapters/OpenCC.SE.Adapter.json'
  $sePath=Join-Path $root $seRelative
  $newSe=$needsSe -and !(Test-FSPath -LiteralPath $sePath)
  if($needsSe -and !$newSe){[void](Get-OpenCCSharedHostSource $State $seRelative)}
  if($needsSe){
    $patchers=@((Get-Content -Raw -Encoding UTF8 -LiteralPath (Join-Path $PackageRoot 'Core/PAYLOAD.json')|ConvertFrom-Json).files|
      Where-Object {$_.path -match '^adapters[/\\]se[/\\]'})
    foreach($member in $patchers){
      $relative=[string]$member.path
      $installed=Get-OpenCCSharedHostSource $State $relative
      if($installed.sha256 -cne (Hash (Package-Source $PackageRoot $relative))){throw 'The installed Subtitle Edit patcher differs from this release.'}
    }
  }
  $buzzDirectory=Join-Path $root 'connections/Buzz'
  $bridge=$null
  $stockBuzz=$null
  if($BuzzSelection){
    $appDirectory=(Split-Path $BuzzSelection.path -Parent).TrimEnd('\')+'\'
    $pluginDirectory=$root.TrimEnd('\')+'\'
    if($appDirectory.StartsWith($pluginDirectory,[StringComparison]::OrdinalIgnoreCase) -or
       $pluginDirectory.StartsWith($appDirectory,[StringComparison]::OrdinalIgnoreCase)){
      throw 'The Buzz connection destination overlaps an existing application or integration. Preserve it.'
    }
    if($BuzzSelection.version -ceq '1.4.5'){
      if($State.stockBuzz){throw 'The Buzz toolbar already belongs to this installation.'}
      $stockBuzz=New-OpenCCStockBuzzEntry $BuzzSelection $root $PackageRoot
    }else{
      if($State.buzzConnection -or (Test-FSPath -LiteralPath $buzzDirectory)){throw 'Preserve the existing Buzz connection.'}
      $bridge=Get-OpenCCBuzzBridge $PackageRoot
    }
  }
  if($PlanOnly){
    [pscustomobject]@{mode='append-plan';installRoot=$root;modelCache=$State.modelCache;newHosts=$newHosts;
      existingHosts=@($State.hosts|Where-Object {$_});addBuzz=[bool]$BuzzSelection;stockBuzzToolbar=[bool]$stockBuzz;createSubtitleEditConfig=[bool]$newSe}|ConvertTo-Json -Depth 7
    return
  }
  if($newSe -or $bridge){
    $name='host-add-'+[Guid]::NewGuid().ToString('N')
    $observations=Join-Path $root 'observations'
    Assert-DirectoryChain $root
    if(!(Test-FSPath -LiteralPath $observations)){New-FSDirectory $observations|Out-Null}
    Assert-DirectoryChain $observations
    $directory=Join-Path $observations $name
    New-FSDirectory $directory|Out-Null
    Assert-DirectoryChain $directory
    $moves=[ordered]@{}
    if($newSe){
      $adapter=Get-OpenCCSharedHostSource $State 'adapters/OpenCC.SE.Adapter.dll'
      $ui=Get-OpenCCSharedHostSource $State 'ui/OpenCC.exe'
      $settings=@{adapterPath=$adapter.path;adapterSha256=$adapter.sha256;uiPath=$ui.path;uiSha256=$ui.sha256;qaDiagnostics=$false}
      Write-NewBytes (Join-Path $directory 'se-config.json') ([Text.UTF8Encoding]::new($false).GetBytes(($settings|ConvertTo-Json)))
      $moves[$sePath]='se-config.json'
    }
    if($bridge){
      $stagedBuzz=Join-Path $directory 'Buzz'
      New-FSDirectory $stagedBuzz|Out-Null
      $acl=[Security.AccessControl.DirectorySecurity]::new()
      $acl.SetAccessRuleProtection($true,$false)
      $user=[Security.Principal.WindowsIdentity]::GetCurrent().User
      $acl.AddAccessRule([Security.AccessControl.FileSystemAccessRule]::new($user,'FullControl','ContainerInherit,ObjectInherit','None','Allow'))
      Set-Acl -LiteralPath $stagedBuzz -AclObject $acl
      $leaf='OpenCC.BuzzBridge.exe'
      Copy-New $bridge.path (Join-Path $stagedBuzz $leaf)
      if((Hash (Join-Path $stagedBuzz $leaf)) -cne $bridge.sha256){throw 'The staged Buzz connection changed.'}
      $moves[(Join-Path $buzzDirectory $leaf)]='Buzz/'+$leaf
      $settings=New-OpenCCBuzzSettings $runtime
      $data=[Text.UTF8Encoding]::new($false).GetBytes(($settings|ConvertTo-Json -Compress))
      foreach($leaf in @('connection.json','connection.backup.json')){
        Write-NewBytes (Join-Path $stagedBuzz $leaf) $data
        $moves[(Join-Path $buzzDirectory $leaf)]='Buzz/'+$leaf
      }
    }
    $added=@(foreach($path in $moves.Keys){
      if(Test-FSPath -LiteralPath $path){throw "Application addition destination already exists: $path"}
      $staged=Join-Path $directory $moves[$path]
      @{path=$path;staged=$moves[$path];sha256=(Hash $staged);fileId=(Get-OpenCCOwnedFileIdentity $staged)}
    })
    Add-Member -InputObject $State -NotePropertyName pendingHostAppend -NotePropertyValue @{directory=$name;files=$added}
    $State.files=@($State.files)+@(foreach($file in $added){@{path=$file.path;sha256=$file.sha256}})
    $State.status='partial'
    Save-OpenCCHostTransactions $State
    try{
      [void](Read-OpenCCAppendPreparation $State)
      if($newSe){
        Assert-DirectoryChain (Split-Path $sePath -Parent)
        Move-FSFile (Join-Path $directory 'se-config.json') $sePath
      }
      if($bridge){
        Assert-DirectoryChain $root
        New-FSDirectory (Split-Path $buzzDirectory -Parent)|Out-Null
        Assert-DirectoryChain (Split-Path $buzzDirectory -Parent)
        [IO.Directory]::Move((Io-Path $stagedBuzz),(Io-Path $buzzDirectory))
      }
      foreach($file in $added){
        Assert-OpenCCOwnedHostFile $file.path $file.sha256
        if((Get-OpenCCOwnedFileIdentity $file.path) -cne $file.fileId){throw 'Application addition lost its staged file identity.'}
      }
    }catch{
      Undo-OpenCCAppendPreparation $State
      throw
    }
    $State.PSObject.Properties.Remove('pendingHostAppend')
    if($bridge){Add-Member -InputObject $State -NotePropertyName buzzConnection -NotePropertyValue $true -Force}
  }
  if($stockBuzz){
    Add-Member -InputObject $State -NotePropertyName buzzConnection -NotePropertyValue $true -Force
    Add-Member -InputObject $State -NotePropertyName stockBuzz -NotePropertyValue $stockBuzz -Force
  }
  $State.hosts=$allHosts
  $State.hostTransactions=$allTransactions
  $State.status=if($newHosts.Count){'partial'}else{'installed'}
  Confirm-OpenCCHostTransactions $State
  Save-OpenCCHostTransactions $State
  if($directory -and (Test-FSPath -LiteralPath $directory) -and @(Get-FSChildren -LiteralPath $directory -Force).Count -eq 0){
    Remove-FSItem -LiteralPath $directory -Force
  }
  if($newHosts.Count){$Operation.partial=!(Invoke-OpenCCHostTransactions $State install $PackageRoot $TargetProgress)}
  if(!$Operation.partial){Complete-OpenCCStockBuzzEntry $State $PackageRoot}
}

