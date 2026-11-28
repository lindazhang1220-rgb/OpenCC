param([Parameter(Mandatory)][string]$PackageRoot)
. "$PSScriptRoot/Common.ps1"
$root=[IO.Path]::GetFullPath($PSScriptRoot);$package=[IO.Path]::GetFullPath($PackageRoot)
Assert-DirectoryChain $root;Assert-DirectoryChain $package
$state=Get-Content -Encoding UTF8 -LiteralPath (Join-Path $root 'install-state.json') -Raw|ConvertFrom-Json
if($state.schema -ne 'OpenCC.UnifiedPrototypeInstall/1' -or $state.status -ne 'installed' -or $state.installRoot -ine $root){throw 'Installed journal is invalid or incomplete; use recovery.'}
$hostMap=@{};foreach($h in $state.hosts){
  Check-Stopped $h.path
  if($h.kind -eq 'AutoSubs'){$hostInfo=Detect-Host $h.path;if($hostInfo.hash -ne $h.hash -or $hostInfo.version -ne $h.version){throw 'Host identity changed.'}}
  elseif($h.kind -eq 'SubtitleEdit'){
    $identity=Get-SeIdentity $h.hash;$owned=@($state.se|Where-Object {$_.path -eq $h.path -and $_.original -eq $h.hash -and (Test-SePatchIdentity $identity $_.patched)})
    if($identity.version -ne $h.version -or $owned.Count -ne 1 -or $owned[0].backup -ne ($h.path+'.opencc-original')){throw 'SE ownership record invalid; preserve it.'}
    Assert-DirectoryChain (Split-Path $h.path -Parent)
    foreach($ownedFile in @($h.path,$owned[0].backup)){$item=Get-FSItem -LiteralPath $ownedFile -Force;if($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)){throw 'SE host or backup is not an ordinary file.'}}
    if((Hash $h.path) -ne $owned[0].patched -or (Hash $owned[0].backup) -ne $h.hash){throw 'SE host or owned backup changed; preserve it.'}
  }else{throw 'Unknown host in journal.'}
  $hostMap[[IO.Path]::GetFullPath((Split-Path $h.path -Parent))]=$h
}
Set-InstallerProgress 'repair-check' '核对修复文件与来源' $state.files.Count
$planned=@();$seen=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
foreach($record in $state.files){
  $dest=[IO.Path]::GetFullPath($record.path);if(!$seen.Add($dest) -or $record.sha256 -notmatch '^[0-9a-f]{64}$'){throw 'Invalid recorded ownership.'}
  $source=$null
  if($dest.StartsWith($root.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase)){
    $relative=$dest.Substring($root.TrimEnd('\').Length+1)
    if($relative -in @('Common.ps1','Recover.ps1','Repair.ps1','Uninstall.ps1')){$source=Join-Path $package $relative}
    elseif($relative -match '^connections[\\/]+Buzz[\\/]+OpenCC\.BuzzBridge\.exe$'){$source=Join-Path $package 'Support/BuzzConnection/OpenCC.BuzzBridge.exe'}
    elseif($relative -match '^connections[\\/]+Buzz[\\/]+connection(?:\.backup)?\.json$'){
      $backup=if([IO.Path]::GetFileName($relative) -eq 'connection.json'){'connection.backup.json'}else{'connection.json'}
      $source=Join-Path $root ('connections/Buzz/'+$backup)
    }
    elseif($relative -in @('ui/validation-config.json','ui\validation-config.json')){
      $candidate=Join-Path $root 'runtime/validation-config.backup.json';if((Test-FSPath -LiteralPath $candidate -PathType Leaf) -and (Hash $candidate) -eq $record.sha256){$source=$candidate}
      foreach($dir in $hostMap.Keys){$candidate=Join-Path $dir 'opencc/validation-config.json';if((Test-FSPath -LiteralPath $candidate -PathType Leaf) -and (Hash $candidate) -eq $record.sha256){$source=$candidate;break}}
    }elseif($relative -in @('runtime/validation-config.backup.json','runtime\validation-config.backup.json')){$source=Join-Path $root 'ui/validation-config.json'}
    elseif($relative -in @('adapters/OpenCC.SE.Adapter.json','adapters\OpenCC.SE.Adapter.json')){
      foreach($dir in $hostMap.Keys){if($hostMap[$dir].kind -ne 'SubtitleEdit'){continue};$candidate=Join-Path $dir 'OpenCC.SE.Adapter.json';if((Test-FSPath -LiteralPath $candidate -PathType Leaf) -and (Hash $candidate) -eq $record.sha256){$source=$candidate;break}}
    }else{$source=Package-Source $package $relative}
  }else{
    foreach($dir in $hostMap.Keys){$h=$hostMap[$dir]
      if($h.kind -eq 'AutoSubs' -and $dest -ieq (Join-Path $dir 'opencc/OpenCC.exe')){$source=Join-Path $package 'payload/ui/OpenCC.exe'}
      elseif($h.kind -eq 'AutoSubs' -and $dest -ieq (Join-Path $dir 'opencc/validation-config.json')){$source=Join-Path $root 'ui/validation-config.json'}
      elseif($h.kind -eq 'AutoSubs' -and $dest -ieq (Join-Path $dir 'msvcp140_1.dll')){$source=Join-Path $package "payload/adapters/autosubs-$($h.version).dll"}
      elseif($h.kind -eq 'AutoSubs' -and $dest -ieq (Join-Path $dir 'opencc_msvcp140_1_original.dll')){$source=Join-Path $package 'Support/VC/msvcp140_1.dll'}
      elseif($h.kind -eq 'AutoSubs' -and (Vc-Companions) -contains ([IO.Path]::GetFileName($dest)) -and (Split-Path $dest -Parent) -ieq $dir){$source=Join-Path $package ('Support/VC/'+[IO.Path]::GetFileName($dest))}
      elseif($h.kind -eq 'SubtitleEdit' -and $dest -ieq (Join-Path $dir 'OpenCC.SE.Adapter.json')){$source=Join-Path $root 'adapters/OpenCC.SE.Adapter.json'}
      if($source){break}
    }
    if(!$source){throw 'Journal contains an unowned host path.'}
  }
  $existing=$false;$previousSha=$null
  if(Test-FSPath -LiteralPath $dest){$item=Get-FSItem -LiteralPath $dest -Force;if($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)){throw "Owned path is not an ordinary file: $dest"};$existing=$true;$previousSha=Hash $dest;if($previousSha -eq $record.sha256){Complete-InstallerProgressItem;continue}}
  if(!$source -or !(Test-FSPath -LiteralPath $source -PathType Leaf) -or (Hash $source) -ne $record.sha256){throw "Verified repair source unavailable: $dest"}
  $parent=Split-Path $dest -Parent;if(!(Test-FSPath -LiteralPath $parent -PathType Container)){throw "Repair parent unavailable: $parent"};Assert-DirectoryChain $parent
  $planned+=@{source=$source;destination=$dest;sha256=$record.sha256;existing=$existing;previousSha256=$previousSha}
  Complete-InstallerProgressItem
}
foreach($h in $state.hosts){Check-Stopped $h.path;$expected=if($h.kind -eq 'SubtitleEdit'){@($state.se|Where-Object {$_.path -eq $h.path})[0].patched}else{$h.hash};if((Hash $h.path) -ne $expected){throw 'Host changed before repair.'};if($h.kind -eq 'SubtitleEdit' -and (Hash ($h.path+'.opencc-original')) -ne $h.hash){throw 'SE backup changed before repair.'}}
$changed=@($planned|Where-Object existing);$quarantine=$null;$applied=@()
if($changed.Count){
  $quarantineRoot=Join-Path $root '.repair-quarantine'
  if(Test-FSPath -LiteralPath $quarantineRoot){Assert-DirectoryChain $quarantineRoot}else{New-FSDirectory $quarantineRoot|Out-Null;Assert-DirectoryChain $quarantineRoot}
  $quarantine=Join-Path $quarantineRoot ([Guid]::NewGuid().ToString('N'))
  New-FSDirectory $quarantine|Out-Null;Assert-DirectoryChain $quarantine
  $counter=0
  Set-InstallerProgress 'repair-preserve' '保留损坏文件' $changed.Count
  foreach($item in $changed){
    $counter++;$backup=Join-Path $quarantine ("$counter.damaged")
    if(!(Test-FSPath -LiteralPath $item.destination -PathType Leaf) -or (Hash $item.destination) -ne $item.previousSha256){throw 'Owned file changed during repair preflight.'}
    Copy-New $item.destination $backup
    if((Hash $backup) -ne $item.previousSha256 -or (Hash $item.destination) -ne $item.previousSha256){throw 'Damaged-file preservation failed; original retained.'}
    $item.backup=$backup
    Complete-InstallerProgressItem
  }
  Write-Json (Join-Path $quarantine 'receipt.json') @{schema='OpenCC.RepairQuarantine/1';installRoot=$root;files=@($changed|ForEach-Object {@{destination=$_.destination;damagedCopy=$_.backup;damagedSha256=$_.previousSha256;expectedSha256=$_.sha256}})}
}
try{
  Set-InstallerProgress 'repair-files' '修复并验证插件文件' $planned.Count
  foreach($item in $planned){
    $parent=Split-Path $item.destination -Parent;Assert-DirectoryChain $parent
    $stage=Join-Path $parent ('.opencc-repair-'+[Guid]::NewGuid().ToString('N')+'.tmp')
    Copy-New $item.source $stage
    try{
      if((Hash $stage) -ne $item.sha256){throw 'Staged repair identity mismatch.'}
      if($item.existing){
        $current=Get-FSItem -LiteralPath $item.destination -Force
        if($current.PSIsContainer -or ($current.Attributes -band [IO.FileAttributes]::ReparsePoint) -or (Hash $item.destination) -ne $item.previousSha256){throw 'Owned file changed during repair.'}
        Replace-FSFile $stage $item.destination $null
      }else{Move-FSFile $stage $item.destination}
      $applied+=,$item
      if((Hash $item.destination) -ne $item.sha256){throw 'Repair copy failed verification.'}
      Complete-InstallerProgressItem
    }finally{if(Test-FSPath -LiteralPath $stage){Remove-FSItem -LiteralPath $stage -Force}}
  }
}catch{
  $cause=$_.Exception.Message;$rollbackErrors=@()
  Set-InstallerProgress 'repair-rollback' '恢复修复前文件'
  [array]::Reverse($applied)
  foreach($item in $applied){try{
    if(!(Test-FSPath -LiteralPath $item.destination -PathType Leaf) -or (Hash $item.destination) -ne $item.sha256){throw 'Destination changed; preserve it.'}
    if($item.existing){
      if(!(Test-FSPath -LiteralPath $item.backup -PathType Leaf) -or (Hash $item.backup) -ne $item.previousSha256){throw 'Preserved damaged copy changed.'}
      $stage=Join-Path (Split-Path $item.destination -Parent) ('.opencc-rollback-'+[Guid]::NewGuid().ToString('N')+'.tmp')
      Copy-New $item.backup $stage
      try{Replace-FSFile $stage $item.destination $null}finally{if(Test-FSPath -LiteralPath $stage){Remove-FSItem -LiteralPath $stage -Force}}
    }else{Remove-FSItem -LiteralPath $item.destination -Force}
  }catch{$rollbackErrors+=$_.Exception.Message}}
  throw "Repair stopped: $cause. Rollback conflicts: $($rollbackErrors -join '; '). Preserved copies: $quarantine"
}
[pscustomobject]@{mode='repair';restored=$planned.Count;damagedPreserved=$changed.Count;quarantine=$quarantine;modelCachePreserved=$true;scope='Recorded owned files only; changed originals retained in quarantine'}|ConvertTo-Json -Compress
