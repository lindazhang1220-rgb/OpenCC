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

function Update-OpenCCRelease($State,[string]$PackageRoot) {
  $pin=Get-Content -Raw -Encoding UTF8 -LiteralPath (Join-Path $PackageRoot 'CORE-ARCHIVE.json')|ConvertFrom-Json
  $manifestPath=Join-Path $PackageRoot 'CORE-MANIFEST.json'
  if((Hash $manifestPath) -cne $pin.manifestSha256){throw 'The release manifest failed verification.'}
  $manifest=Get-Content -Raw -Encoding UTF8 -LiteralPath $manifestPath|ConvertFrom-Json
  $root=$State.installRoot
  $ui=Join-Path $root 'ui/OpenCC.exe'
  $rows=@{}
  foreach($row in $State.files){$rows[[IO.Path]::GetFullPath($row.path)]=$row}
  $uiEntry=@($manifest.files|Where-Object path -ceq 'payload/ui/OpenCC.exe')
  if($uiEntry.Count -ne 1){throw 'The release manifest has no unique OpenCC app.'}
  $newSha=$uiEntry[0].sha256
  $files=@($manifest.files|Where-Object {$_.path -clike 'payload/ui/stem-separation/*' -or $_.path -clike 'payload/ui/stem-hosts/*'})
  $changed=@($files|Where-Object {
    $destination=[IO.Path]::GetFullPath((Join-Path $root $_.path.Substring(8)))
    $rows[$destination].sha256 -cne $_.sha256
  })
  if(!$State.releaseUpdate -and $rows[$ui].sha256 -ceq $newSha -and !$changed.Count){return}
  if($State.releaseUpdate -and $State.releaseUpdate -cne $newSha){throw 'Finish the pending OpenCC update first.'}
  Confirm-OpenCCHostTransactions $State
  $bound=@(Get-OpenCCInstalledBindings $root)
  Assert-OpenCCSelectedIdle $bound $root
  if($State.stockBuzz){Confirm-OpenCCStockBuzzEntry $State;Assert-OpenCCStockBuzzIdle $root}
  if(!(Test-FSPath -LiteralPath (Join-Path $PackageRoot 'Core/PAYLOAD.json'))){& (Join-Path $PackageRoot 'Extract-Core.ps1')|Out-Null}
  $State|Add-Member -NotePropertyName releaseUpdate -NotePropertyValue $newSha -Force
  Save-OpenCCHostTransactions $State
  if(!$files.Count){throw 'Stem Separation files are missing from the release.'}
  Set-InstallerProgress 'install-payload' 'Updating OpenCC' $files.Count
  foreach($file in $files){
    $relative=$file.path.Substring(8)
    $target=[IO.Path]::GetFullPath((Join-Path $root $relative))
    if(!$target.StartsWith((Join-Path $root 'ui\stem-'),[StringComparison]::OrdinalIgnoreCase)){throw 'Invalid release destination.'}
    Sync-OpenCCReleaseFile $State $rows (Package-Source $PackageRoot $relative) $target $file.sha256
    Complete-InstallerProgressItem
  }
  $source=Package-Source $PackageRoot 'ui/OpenCC.exe'
  Sync-OpenCCReleaseFile $State $rows $source $ui $newSha
  foreach($hostEntry in $State.hosts){
    $dir=Split-Path $hostEntry.path -Parent
    if($hostEntry.kind -eq 'AutoSubs'){
      $target=Join-Path $dir 'opencc/OpenCC.exe'
      if(!$rows[$target]){throw 'AutoSubs ownership could not be verified.'}
      Sync-OpenCCReleaseFile $State $rows $source $target $newSha
    }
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
