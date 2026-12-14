function Assert-OpenCCInstallLocation($Applications,[string]$Root) {
  foreach($app in @($Applications|Where-Object kind -eq 'AutoSubs')){
    $ui=Join-Path (Split-Path $app.path -Parent) 'opencc/OpenCC.exe'
    $config=Join-Path (Split-Path $ui -Parent) 'validation-config.json'
    if(!(Test-FSPath -LiteralPath $config -PathType Leaf)){continue}
    Assert-DirectoryChain (Split-Path $config -Parent)
    $item=Get-FSItem -LiteralPath $config
    if(($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -or $item.Length -gt 1048576){continue}
    try{$binding=Get-Content -LiteralPath $config -Raw -Encoding UTF8|ConvertFrom-Json}catch{continue}
    if($binding.workerExecutable -notmatch '^[a-zA-Z]:[\\/].+[\\/]worker[\\/]opencc-se-worker\.exe$'){continue}
    $prior=Split-Path (Split-Path $binding.workerExecutable -Parent) -Parent
    if($prior -ieq $Root){continue}
    $owner=Get-OpenCCInstallationJournal $prior
    if($owner.status -eq 'installed' -and @($owner.hostTransactions|Where-Object {$_.path -ieq $app.path -and $_.status -eq 'committed'}).Count -eq 1 -and
       @($owner.files|Where-Object {$_.path -ieq $config -and $_.sha256 -ceq (Hash $config)}).Count -eq 1){
      throw "AutoSubs is connected to OpenCC in $prior. Select that installation folder to update OpenCC."
    }
  }
}

# Upgrade the existing 1.1 host bindings under the normal installer mutex.
function Sync-OpenCCReleaseFile($State,$Rows,[string]$Source,[string]$Path,[string]$Expected) {
  $row=$Rows[$Path]
  $parent=Split-Path $Path -Parent
  $ancestor=$parent
  while(!(Test-FSPath -LiteralPath $ancestor)){$ancestor=Split-Path $ancestor -Parent}
  Assert-DirectoryChain $ancestor
  $exists=Test-FSPath -LiteralPath $Path
  if($exists -and !$row){throw "Preserve the existing file: $Path"}
  if($exists){
    $actual=Hash $Path
    Assert-OpenCCOwnedHostFile $Path $actual
    if($actual -cnotin @($row.sha256,$row.releaseUpdate)){throw "The installed file has changed: $Path"}
    if($actual -ceq $Expected -and !$row.releaseUpdate){return}
  }
  if((Hash $Source) -cne $Expected){throw "Release file failed verification: $Source"}
  if($row.releaseUpdate -and $row.releaseUpdate -cne $Expected){throw 'Run the installer that started this update.'}
  if(!$row){
    $row=[pscustomobject]@{path=$Path;sha256=$Expected}
    $State.files+=@($row)
    $Rows[$Path]=$row
  }
  $row|Add-Member -NotePropertyName releaseUpdate -NotePropertyValue $Expected -Force
  Save-OpenCCHostTransactions $State
  New-FSDirectory $parent|Out-Null
  Assert-DirectoryChain $parent
  if(!$exists -or $actual -cne $Expected){
    $stage="$Path.opencc-release-stage"
    if(!(Test-FSPath -LiteralPath $stage)){Copy-New $Source $stage}
    Assert-OpenCCOwnedHostFile $stage $Expected
    if($exists){Assert-OpenCCOwnedHostFile $Path $actual;Replace-FSFile $stage $Path $null}
    else{Move-FSFile $stage $Path}
  }
  Assert-OpenCCOwnedHostFile $Path $Expected
  $row.sha256=$Expected
  $row.PSObject.Properties.Remove('releaseUpdate')
  Save-OpenCCHostTransactions $State
}

function Restore-OpenCCLiveRepairDirectories($State,[string]$PackageRoot) {
  # The installed 1.x repair script can replace files only in existing
  # folders. Keep its identity and ownership checks intact after upgrade.
  $root=[IO.Path]::GetFullPath($State.installRoot).TrimEnd('\')
  $prefix=(Join-Path $root 'ui\streaming')+'\'
  $pending=@{}
  foreach($row in $State.files){
    $dest=[IO.Path]::GetFullPath($row.path)
    if(!$dest.StartsWith($prefix,[StringComparison]::OrdinalIgnoreCase)){continue}
    $parent=Split-Path $dest -Parent
    if(!(Test-FSPath -LiteralPath $parent -PathType Container)){
      $pending[$dest]=$row.sha256
    }
  }
  if(!$pending.Count){return}
  Assert-DirectoryChain $root
  $pin=Get-Content -Raw -Encoding UTF8 -LiteralPath (Join-Path $PackageRoot 'CORE-ARCHIVE.json')|ConvertFrom-Json
  $manifestPath=Join-Path $PackageRoot 'CORE-MANIFEST.json'
  if((Hash $manifestPath) -cne $pin.manifestSha256){throw 'The release manifest failed verification.'}
  $manifest=Get-Content -Raw -Encoding UTF8 -LiteralPath $manifestPath|ConvertFrom-Json
  $folders=@{}
  foreach($file in $manifest.files){
    if($file.path -cnotlike 'payload/ui/streaming/*'){continue}
    $relative=$file.path.Substring(8)
    $dest=[IO.Path]::GetFullPath((Join-Path $root $relative))
    if(!$pending.ContainsKey($dest)){continue}
    if($relative -cne $dest.Substring($root.Length+1).Replace('\','/') -or
       $file.sha256 -cne $pending[$dest] -or
       (Hash (Package-Source $PackageRoot $relative)) -cne $file.sha256){
      throw "Verified repair source unavailable: $dest"
    }
    $pending.Remove($dest)
    $folder=Split-Path $dest -Parent
    while(!(Test-FSPath -LiteralPath $folder -PathType Container)){
      if(!$folder.StartsWith($root+'\',[StringComparison]::OrdinalIgnoreCase) -or
          (Test-FSPath -LiteralPath $folder)){throw "Invalid Live repair directory: $folder"}
      $folders[$folder]=$true
      $folder=Split-Path $folder -Parent
    }
    Assert-DirectoryChain $folder
  }
  if($pending.Count){throw 'The installer does not contain the missing Live components.'}
  foreach($folder in @($folders.Keys|Sort-Object Length)){
    Assert-DirectoryChain (Split-Path $folder -Parent)
    New-FSDirectory $folder|Out-Null
    Assert-DirectoryChain $folder
  }
}

function Update-OpenCCRelease($State,[string]$PackageRoot) {
  $pin=Get-Content -Raw -Encoding UTF8 -LiteralPath (Join-Path $PackageRoot 'CORE-ARCHIVE.json')|ConvertFrom-Json
  $manifestPath=Join-Path $PackageRoot 'CORE-MANIFEST.json'
  if((Hash $manifestPath) -cne $pin.manifestSha256){throw 'The release manifest failed verification.'}
  $manifest=Get-Content -Raw -Encoding UTF8 -LiteralPath $manifestPath|ConvertFrom-Json
  $root=$State.installRoot
  if($State.stockBuzz.status -eq 'committed'){Initialize-OpenCCBuzzReceiverDirectory}
  $ui=Join-Path $root 'ui/OpenCC.exe'
  $rows=@{}
  foreach($row in $State.files){$rows[[IO.Path]::GetFullPath($row.path)]=$row}
  $uiEntry=@($manifest.files|Where-Object path -ceq 'payload/ui/OpenCC.exe')
  if($uiEntry.Count -ne 1){throw 'The release manifest has no unique OpenCC app.'}
  $newSha=$uiEntry[0].sha256
  $recognitionFiles=@($manifest.files|Where-Object path -clike 'payload/ui/streaming/*')
  $recognitionRoot=[IO.Path]::GetFullPath((Join-Path $root 'ui/streaming')).TrimEnd('\')+'\'
  $runtimePaths=@('payload/runtime/OpenCC.Plugin.TaskHost.dll','payload/runtime/OpenCC.WorkerClient.dll')
  if($recognitionFiles.Count){$runtimePaths+=@('payload/runtime/TaskHostRunner.dll')}
  $runtimeFiles=@($manifest.files|Where-Object {$_.path -cin $runtimePaths})
  if($runtimeFiles.Count -ne $runtimePaths.Count){throw 'The release is missing subtitle processing components.'}
  $workerPath='payload/worker/opencc-se-worker.exe'
  $workerEntry=@($manifest.files|Where-Object path -ceq $workerPath)
  if($workerEntry.Count -ne 1){throw 'The release is missing the speech processing worker.'}
  $files=@($manifest.files|Where-Object {$_.path -clike 'payload/ui/stem-separation/*' -or $_.path -clike 'payload/ui/stem-hosts/*'}) + $recognitionFiles + $runtimeFiles + $workerEntry
  $changed=@($files|Where-Object {
    $destination=[IO.Path]::GetFullPath((Join-Path $root $_.path.Substring(8)))
    $rows[$destination].sha256 -cne $_.sha256
  })
  $resourceRoot=[IO.Path]::GetFullPath((Join-Path $root 'resources')).TrimEnd('\')+'\'
  $resourceChanges=@(foreach($file in $manifest.files){
    if($file.path -cnotlike 'payload/resources/*'){continue}
    $target=[IO.Path]::GetFullPath((Join-Path $root $file.path.Substring(8)))
    if(!$target.StartsWith($resourceRoot,[StringComparison]::OrdinalIgnoreCase)){throw 'Invalid inference resource destination.'}
    if($rows[$target].sha256 -cne $file.sha256 -or $rows[$target].releaseUpdate){$file}
  })
  $appCurrent=$rows[$ui].sha256 -ceq $newSha -and !$changed.Count
  $resourcesToken='resources-'+$pin.manifestSha256
  $resourcesOnly=$appCurrent -and (!$State.releaseUpdate -or $State.releaseUpdate -ceq $resourcesToken)
  if(!$State.releaseUpdate -and $appCurrent -and !$resourceChanges.Count){return}
  if($State.releaseUpdate -and $State.releaseUpdate -cnotin @($pin.manifestSha256,$newSha,$resourcesToken)){throw 'Finish the pending OpenCC update first.'}
  Confirm-OpenCCHostTransactions $State
  $bound=@(Get-OpenCCInstalledBindings $root)
  if($resourcesOnly){Assert-OpenCCSelectedIdle @() $root}else{Assert-OpenCCSelectedIdle $bound $root}
  if(!$resourcesOnly -and $State.stockBuzz){Confirm-OpenCCStockBuzzEntry $State;Assert-OpenCCStockBuzzIdle $root}
  if(!(Test-FSPath -LiteralPath (Join-Path $PackageRoot 'Core/PAYLOAD.json'))){& (Join-Path $PackageRoot 'Extract-Core.ps1')|Out-Null}
  $State|Add-Member -NotePropertyName releaseUpdate -NotePropertyValue $(if($resourcesOnly){$resourcesToken}else{$pin.manifestSha256}) -Force
  Save-OpenCCHostTransactions $State
  # Install immutable payloads before making the new catalog visible to the worker.
  foreach($file in @($resourceChanges | Sort-Object { if($_.path -ceq 'payload/resources/distribution.json'){2}elseif($_.path -ceq 'payload/resources/CONTENTS.json'){1}else{0} })){
    $relative=$file.path.Substring(8)
    $target=[IO.Path]::GetFullPath((Join-Path $root $relative))
    Sync-OpenCCReleaseFile $State $rows (Package-Source $PackageRoot $relative) $target $file.sha256
  }
  if($resourcesOnly){
    $State.PSObject.Properties.Remove('releaseUpdate')
    Save-OpenCCHostTransactions $State
    return
  }
  if(!$files.Count){throw 'Stem Separation files are missing from the release.'}
  Set-InstallerProgress 'install-payload' 'Updating OpenCC' $files.Count
  foreach($file in $files){
    $relative=$file.path.Substring(8)
    $target=[IO.Path]::GetFullPath((Join-Path $root $relative))
    if($file.path -clike 'payload/ui/streaming/*'){
      if(!$target.StartsWith($recognitionRoot,[StringComparison]::OrdinalIgnoreCase)){throw 'Invalid Live recognition destination.'}
    }elseif($file.path -cne $workerPath -and $file.path -cnotin $runtimePaths -and !$target.StartsWith((Join-Path $root 'ui\stem-'),[StringComparison]::OrdinalIgnoreCase)){throw 'Invalid release destination.'}
    Sync-OpenCCReleaseFile $State $rows (Package-Source $PackageRoot $relative) $target $file.sha256
    Complete-InstallerProgressItem
  }
  $source=Package-Source $PackageRoot 'ui/OpenCC.exe'
  Sync-OpenCCReleaseFile $State $rows $source $ui $newSha
  $runtimeConfigs=@((Join-Path $root 'ui/validation-config.json'),(Join-Path $root 'runtime/validation-config.backup.json'))
  foreach($hostEntry in $State.hosts){
    $dir=Split-Path $hostEntry.path -Parent
    if($hostEntry.kind -eq 'AutoSubs'){
      $runtimeConfigs+=Join-Path $dir 'opencc/validation-config.json'
      $target=Join-Path $dir 'opencc/OpenCC.exe'
      if(!$rows[$target]){throw 'AutoSubs ownership could not be verified.'}
      Sync-OpenCCReleaseFile $State $rows $source $target $newSha
    }
  }
  foreach($target in ($runtimeConfigs|Select-Object -Unique)){
    if(!$rows[$target]){throw "Missing ownership for the OpenCC runtime configuration: $target"}
    $config=Get-Content -Raw -Encoding UTF8 -LiteralPath $target|ConvertFrom-Json
    foreach($file in $runtimeFiles){
      $name=[IO.Path]::GetFileName($file.path)
      $entry=@($config.taskHostFiles|Where-Object name -ceq $name)
      if($entry.Count -ne 1){throw "Missing runtime checksum for $name"}
      $entry[0].sha256=$file.sha256
    }
    $bytes=[Text.UTF8Encoding]::new($false).GetBytes(($config|ConvertTo-Json -Depth 8 -Compress))
    $temp=Join-Path $PackageRoot ([Guid]::NewGuid().ToString('N')+'.json')
    try{Write-NewBytes $temp $bytes;Sync-OpenCCReleaseFile $State $rows $temp $target (Hash-Bytes $bytes)}
    finally{[IO.File]::Delete($temp)}
  }
  $configs=@((Join-Path $root 'adapters/OpenCC.SE.Adapter.json'))
  foreach($entry in @($State.hosts|Where-Object kind -eq 'SubtitleEdit')){
    $configs+=Join-Path (Split-Path $entry.path -Parent) 'OpenCC.SE.Adapter.json'
  }
  foreach($target in $configs){
    if(!$rows[$target]){continue}
    $config=Get-Content -Raw -Encoding UTF8 -LiteralPath $target|ConvertFrom-Json
    if($config.uiPath -ine $ui){throw 'Subtitle Edit is connected to another OpenCC installation.'}
    $config.uiSha256=$newSha
    $bytes=[Text.UTF8Encoding]::new($false).GetBytes(($config|ConvertTo-Json -Compress))
    $temp=Join-Path $PackageRoot ([Guid]::NewGuid().ToString('N')+'.json')
    try{Write-NewBytes $temp $bytes;Sync-OpenCCReleaseFile $State $rows $temp $target (Hash-Bytes $bytes)}
    finally{[IO.File]::Delete($temp)}
  }
  if($State.stockBuzz -and $State.stockBuzz.uiSha256 -cne $newSha){
    $entry=$State.stockBuzz
    $prior=Get-OpenCCStockBuzzOwned $entry.cache $root $entry.pluginSha256
    if($prior){
      $installed=Get-Content -LiteralPath (Join-Path $prior.directory 'opencc-install.json') -Raw|ConvertFrom-Json
      if($installed.sha256 -cne $newSha){[void](Remove-OpenCCStockBuzz $entry.cache $root $entry.pluginSha256)}
    }
    [void](Install-OpenCCStockBuzz $entry.cache $root (Get-OpenCCStockBuzzAsset $PackageRoot) $script:OpenCCStockBuzzPluginSha $newSha)
    $entry.pluginSha256=$script:OpenCCStockBuzzPluginSha
    $entry.uiSha256=$newSha
  }
  $State.PSObject.Properties.Remove('releaseUpdate')
  Save-OpenCCHostTransactions $State
}
