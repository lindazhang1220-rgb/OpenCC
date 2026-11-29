param([string]$InstallRoot=$PSScriptRoot,[switch]$PlanOnly,[switch]$StockBuzzRestored)
. "$PSScriptRoot/Common.ps1"
$statePath=Join-Path $InstallRoot 'install-state.json'
$state=Get-Content -Encoding UTF8 -LiteralPath $statePath -Raw | ConvertFrom-Json
$root=[IO.Path]::GetFullPath($InstallRoot)
if($state.schema -ne 'OpenCC.UnifiedPrototypeInstall/1' -or ![string]::Equals($state.installRoot,$root,[StringComparison]::OrdinalIgnoreCase)){throw 'Install journal identity invalid.'}
if($state.stockBuzz -and !$StockBuzzRestored){throw 'Use the OpenCC installer Uninstall action to restore the Buzz toolbar first.'}
foreach($p in @(Get-Process -Name 'autosubs','SubtitleEdit','OpenCC','TaskHostRunner','opencc-se-worker' -ErrorAction SilentlyContinue)){
  if(!$p.Path){throw 'Cannot inspect a running process. Stop the host and OpenCC before recovery.'}
  if($p.Path.StartsWith($root.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase) -or @($state.hosts|Where-Object {[string]::Equals($_.path,$p.Path,[StringComparison]::OrdinalIgnoreCase)}).Count){throw 'Stop the host and OpenCC before recovery.'}
}
$allowed=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
foreach($h in $state.hosts){$dir=Split-Path $h.path -Parent;if($h.kind -eq 'AutoSubs'){foreach($n in (@('opencc/OpenCC.exe','opencc/validation-config.json','msvcp140_1.dll','opencc_msvcp140_1_original.dll')+(Vc-Companions))){[void]$allowed.Add([IO.Path]::GetFullPath((Join-Path $dir $n)))}}elseif($h.kind -eq 'SubtitleEdit'){[void]$allowed.Add([IO.Path]::GetFullPath((Join-Path $dir 'OpenCC.SE.Adapter.json')))}else{throw 'Unknown host in journal.'}}
Set-InstallerProgress 'verify-owned' '核对已安装文件' $state.files.Count
foreach($file in $state.files){
  $p=[IO.Path]::GetFullPath($file.path);if(!$p.StartsWith($root.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase) -and !$allowed.Contains($p)){throw 'Journal file outside owned paths.'}
  if($file.sha256 -notmatch '^[0-9a-f]{64}$'){throw 'Invalid owned hash.'}
  if(Test-FSPath -LiteralPath $p){$item=Get-FSItem -LiteralPath $p -Force;if($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -or (Hash $p) -ne $file.sha256){throw "Owned file changed; recovery stopped: $p"}}
  Complete-InstallerProgressItem
}
foreach($s in $state.se){
  $identity=Get-SeIdentity $s.original
  if(!(Test-SePatchIdentity $identity $s.patched) -or $s.backup -ne ($s.path+'.opencc-original') -or $s.temporary -ne ($s.path+'.opencc-patched')){throw 'SE recovery identity invalid.'}
  $hostEntry=@($state.hosts|Where-Object {$_.kind -eq 'SubtitleEdit' -and $_.path -eq $s.path -and $_.hash -eq $s.original -and $_.version -eq $identity.version});if($hostEntry.Count -ne 1){throw 'SE recovery host mismatch.'}
  Check-Stopped $s.path
  $current=Hash $s.path;$hasBackup=Test-FSPath -LiteralPath $s.backup;$replaced=$s.path+'.opencc-replaced';$restore=$s.path+'.opencc-restore'
  if($hasBackup -and (Hash $s.backup) -ne $s.original){throw 'SE backup changed; recovery stopped.'}
  if($current -eq $s.patched -and (!$hasBackup -or (Test-FSPath -LiteralPath $replaced))){throw 'SE backup missing or replaced file unexpectedly exists.'}
  if($current -ne $s.patched -and $current -ne $s.original){throw 'SE host changed; recovery stopped.'}
  if((Test-FSPath -LiteralPath $replaced) -and ((Hash $replaced) -ne $s.patched -or $current -ne $s.original)){throw 'SE replaced file differs; preserve it for inspection.'}
  if((Test-FSPath -LiteralPath $restore) -and (Hash $restore) -ne $s.original){throw 'SE restore stage differs; preserve it for inspection.'}
  if((Test-FSPath -LiteralPath $s.temporary) -and (Hash $s.temporary) -ne $s.patched){throw 'SE temporary patch differs; preserve it for inspection.'}
}
if($PlanOnly){[pscustomobject]@{status='owned-and-idle';installRoot=$root;files=$state.files.Count};return}
Set-InstallerProgress 'restore-host' '恢复宿主入口' $state.se.Count
$seBridge=Join-Path $PSScriptRoot 'Support/adapters/se/SeInstallBridge.ps1';if(!(Test-FSPath -LiteralPath $seBridge)){$seBridge=Join-Path $root 'adapters/se/SeInstallBridge.ps1'}
foreach($s in $state.se){
  $replaced=$s.path+'.opencc-replaced';$restore=$s.path+'.opencc-restore'
  if((Hash $s.path) -eq $s.patched){
    if(!(Test-FSPath -LiteralPath $restore)){$record=(& $seBridge -Action PrepareRestore -TargetPath $s.path -BackupPath $s.backup -StagePath $restore -RecordedTargetPath $s.path -RecordedOriginalSha256 $s.original -RecordedPatchedSha256 $s.patched | ConvertFrom-Json);if($record.originalSha256 -ne $s.original){throw 'SE restore stage mismatch.'}}
    if((Hash $s.path) -ne $s.patched -or (Hash $restore) -ne $s.original){throw 'SE changed before restore.'}
    Check-Stopped $s.path
    [IO.File]::Replace($restore,$s.path,$replaced);if((Hash $s.path) -ne $s.original -or (Hash $replaced) -ne $s.patched){throw 'SE restore verification failed.'}
  }
  foreach($owned in @($replaced,$restore,$s.backup,$s.temporary)){if(Test-FSPath -LiteralPath $owned){Remove-FSItem -LiteralPath $owned -Force}}
  Complete-InstallerProgressItem
}
Set-InstallerProgress 'remove-owned' '移除插件文件' $state.files.Count
foreach($file in $state.files){if(Test-FSPath -LiteralPath $file.path){Remove-FSItem -LiteralPath $file.path -Force};Complete-InstallerProgressItem}
Set-InstallerProgress 'remove-empty-directories' '清理插件空目录'
foreach($dir in $state.hostDirectories){$full=[IO.Path]::GetFullPath($dir);if(!$allowed.Contains((Join-Path $full 'OpenCC.exe'))){throw 'Invalid owned directory.'};if((Test-FSPath -LiteralPath $full) -and @(Get-FSChildren -LiteralPath $full -Force).Count -eq 0){Remove-FSItem -LiteralPath $full -Force}}
Remove-FSItem -LiteralPath $statePath -Force
$ownedDirs=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
foreach($file in $state.files){$parent=Split-Path $file.path -Parent;while($parent.StartsWith($root.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase)){[void]$ownedDirs.Add($parent);$parent=Split-Path $parent -Parent}}
foreach($dir in @($ownedDirs|Sort-Object Length -Descending)){if((Test-FSPath -LiteralPath $dir -PathType Container) -and @(Get-FSChildren -LiteralPath $dir -Force).Count -eq 0){Remove-FSItem -LiteralPath $dir -Force}}
if(@(Get-FSChildren -LiteralPath $root -Force).Count -eq 0){Remove-FSItem -LiteralPath $root -Force}
'Recovery complete; model cache and any observation data were preserved.'
