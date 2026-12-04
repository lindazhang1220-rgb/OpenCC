param([Parameter(Mandatory)][string]$InstallRoot,[Parameter(Mandatory)][string]$ModelCacheRoot,[string[]]$Target=@(),[switch]$PlanOnly,[switch]$StandaloneOnly,[hashtable]$TargetProgress,[hashtable]$OperationResult,[pscustomobject]$BuzzSelection)
. "$PSScriptRoot/Common.ps1"
. "$PSScriptRoot/HostTransactions.ps1"
. "$PSScriptRoot/InstallerDiscovery.ps1"
. "$PSScriptRoot/BuzzConnection.ps1"
. "$PSScriptRoot/StockBuzzSetup.ps1"
function Assert-NewInstallRoot([string]$Path){
  if([IO.Path]::GetFullPath($Path).TrimEnd('\') -ieq [IO.Path]::GetPathRoot($Path).TrimEnd('\')){throw 'Choose a plugin subdirectory, not a volume or share root.'}
  try{$item=Get-FSItem -LiteralPath $Path -Force -ErrorAction Stop}catch [Management.Automation.ItemNotFoundException]{return}
  Assert-DirectoryChain $Path
  # Observations are unowned preserved data, never added to the new removal journal.
  $pending=[Collections.Generic.Queue[string]]::new()
  foreach($child in @(Get-FSChildren -LiteralPath $Path -Force)){
    if(!$child.PSIsContainer -or $child.Name -ine 'observations' -or ($child.Attributes -band [IO.FileAttributes]::ReparsePoint)){throw "Preserve existing installation destination: $($child.FullName). Use maintenance/recovery for an existing installation."}
    $pending.Enqueue($child.FullName)
  }
  while($pending.Count){
    $directory=$pending.Dequeue()
    foreach($child in @(Get-FSChildren -LiteralPath $directory -Force)){
      if($child.Attributes -band [IO.FileAttributes]::ReparsePoint){throw "Preserve reparse point in existing observations: $($child.FullName)"}
      if($child.PSIsContainer){$pending.Enqueue($child.FullName)}
    }
  }
}
$install=[IO.Path]::GetFullPath($InstallRoot);$cache=[IO.Path]::GetFullPath($ModelCacheRoot)
if($install.Length -gt [IO.Path]::GetPathRoot($install).Length){$install=$install.TrimEnd('\')}
if([IO.Path]::GetPathRoot($cache) -ieq 'C:\'){throw 'Choose a model cache on a non-C drive.'}
if($cache.StartsWith($install.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase) -or $cache -ieq $install){throw 'Model cache must be outside the install root.'}
Assert-NewInstallRoot $install
if(!(Test-FSPath -LiteralPath (Split-Path $install -Parent) -PathType Container)){throw 'Install root parent must exist.'}
Assert-DirectoryChain (Split-Path $install -Parent)
if(Test-FSPath -LiteralPath $cache -PathType Container){Assert-DirectoryChain $cache;$cache=(Resolve-Path -LiteralPath $cache).Path}
else {Assert-DirectoryChain (Split-Path $cache -Parent)}
if([IO.Path]::GetPathRoot($cache) -ieq 'C:\'){throw 'Resolved model cache is on C.'}
$buzzBridge=$null
$stockBuzz=$null
if($BuzzSelection){
  $path=$BuzzSelection.path
  $dir=Split-Path $path -Parent
  if([IO.Path]::GetFileName($path) -ine 'Buzz.exe' -or !$dir -or
     (Get-OpenCCFileIdentity $path) -cne $BuzzSelection.identity -or !(Test-OpenCCBuzzSupportedVersion $BuzzSelection.version)){
    throw 'The installed Buzz executable changed. Return and click Rescan.'
  }
  if($install.StartsWith($dir.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase) -or
     $dir.StartsWith($install.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase) -or $dir -ieq $install){
    throw 'Choose a separate OpenCC installation folder.'
  }
  if($BuzzSelection.version -ceq '1.4.5'){$stockBuzz=New-OpenCCStockBuzzEntry $BuzzSelection $install $PSScriptRoot}
  else{$buzzBridge=Get-OpenCCBuzzBridge $PSScriptRoot}
}
if($StandaloneOnly){
  if($Target.Count -or $BuzzSelection){throw 'Standalone setup must not change host applications.'}
}else{
  if(!$Target.Count -and !$BuzzSelection){$Target=@(Discover-Hosts)}
  if(!$Target.Count -and !$BuzzSelection){throw 'No supported host was detected.'}
}
$hosts=@();$seen=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
Set-InstallerProgress 'check-hosts' '核对宿主与运行库'
foreach($path in $Target){
  if($null -ne $TargetProgress){$TargetProgress[$path]='checking'}
  $h=Detect-Host $path;if(!$seen.Add($h.path)){throw 'Duplicate host target.'};Check-Stopped $h.path;$hosts+=,$h
  if($null -ne $TargetProgress){$TargetProgress.Remove($path)}
}
foreach($name in (Vc-Names)){Assert-MicrosoftRuntime (Join-Path $PSScriptRoot ('Support/VC/'+$name))}
$source=Join-Path $PSScriptRoot 'Core/payload';$manifest=Get-Content -Encoding UTF8 -Raw -LiteralPath "$PSScriptRoot/Core/PAYLOAD.json" | ConvertFrom-Json
if($manifest.schema -ne 'OpenCC.UnifiedPrototypePayload/1'){throw 'Invalid payload manifest.'}
Set-InstallerProgress 'verify-payload' '校验新版本文件' $manifest.files.Count
foreach($f in $manifest.files){$p=[IO.Path]::GetFullPath((Join-Path $source $f.path));if(!$p.StartsWith($source.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase) -or (Hash $p) -ne $f.sha256){throw "Payload identity mismatch: $($f.path)"};Complete-InstallerProgressItem}
$uiHash=Hash "$source/ui/OpenCC.exe";$adapterHash=Hash "$source/adapters/OpenCC.SE.Adapter.dll"
foreach($h in $hosts){
  if($null -ne $TargetProgress){$TargetProgress[$h.path]='checking'}
  $dir=Split-Path $h.path -Parent
  Assert-DirectoryChain $dir
  if($install.StartsWith($dir.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase) -or $dir.StartsWith($install.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Install root and host directory must be separate.'}
  if($null -ne $TargetProgress){$TargetProgress.Remove($h.path)}
}
foreach($relative in @($manifest.files|ForEach-Object path)+@('Common.ps1','Recover.ps1','Repair.ps1','Uninstall.ps1','Initialize-WindowsPowerShell.ps1','InstallerDiscovery.ps1','AegisubIntegration.ps1','VlcIntegration.ps1','PotPlayerIntegration.ps1','BuzzConnection.ps1','ScanInstalledHosts.ps1')+@('install-state.json')){if(Test-FSPath -LiteralPath (Join-Path $install $relative)){throw "Preserve existing file at the new installation destination: $relative"}}
if($PlanOnly){foreach($h in $hosts){Assert-OpenCCHostIntegrationReady $h $PSScriptRoot};[pscustomobject]@{mode='plan';installRoot=$install;modelCache=$cache;hosts=$hosts;buzzConnection=[bool]$BuzzSelection;stockBuzzToolbar=[bool]$stockBuzz;payloadFiles=$manifest.files.Count;uiSha256=$uiHash}|ConvertTo-Json -Depth 6;return}
Assert-NewInstallRoot $install
New-FSDirectory $cache|Out-Null;Assert-DirectoryChain $cache
New-FSDirectory $install|Out-Null
$state=@{schema='OpenCC.UnifiedPrototypeInstall/1';status='installing';installRoot=$install;modelCache=$cache;hosts=$hosts;files=[Collections.Generic.List[object]]::new();hostDirectories=@();se=@()}
if($StandaloneOnly){$state.standaloneOnly=$true}
if($BuzzSelection){$state.buzzConnection=$true}
if($stockBuzz){$state.stockBuzz=$stockBuzz}
$statePath=Join-Path $install 'install-state.json'
$observations=Join-Path $install 'observations'
$hadObservations=Test-FSPath -LiteralPath $observations
if(!$hadObservations){New-FSDirectory $observations|Out-Null}
Assert-DirectoryChain $observations
$stageName='installer-staging-'+[Guid]::NewGuid().ToString('N')
$staging=Join-Path $observations $stageName
$state.fileIntentLog='observations/'+$stageName+'/file-intents.jsonl'
$fileIntentPath=Join-Path $staging 'file-intents.jsonl'
$fileIntents=$null
New-FSDirectory $staging|Out-Null;Assert-DirectoryChain $staging
function Save-InstallState([switch]$First){
  $draft=Join-Path $staging 'journal.tmp'
  $bytes=[Text.UTF8Encoding]::new($false).GetBytes(($state|ConvertTo-Json -Depth 20))
  Write-NewBytes $draft $bytes
  if($First){Move-FSFile $draft $statePath}else{Replace-FSFile $draft $statePath $null}
}
function Add-File([string]$path,[string]$hash,[string]$draft){
  $entry=@{path=$path;sha256=$hash;fileId=(Get-OpenCCOwnedFileIdentity $draft)}
  $bytes=[Text.UTF8Encoding]::new($false).GetBytes(($entry|ConvertTo-Json -Compress)+[char]10)
  # Persist one ownership intent, then publish exactly that file instance.
  $fileIntents.Write($bytes,0,$bytes.Length)
  $fileIntents.Flush($true)
  $state.files.Add(@{path=$path;sha256=$hash})
}
function Publish-InstallFile([string]$Destination,[string]$Expected,[string]$Source,[byte[]]$Bytes){
  $draft=Join-Path $staging 'payload.tmp'
  if($Source){Copy-New $Source $draft}else{Write-NewBytes $draft $Bytes}
  if((Hash $draft) -cne $Expected){throw "Staged file identity differs: $Destination"}
  Assert-DirectoryChain (Split-Path $Destination -Parent)
  Add-File $Destination $Expected $draft
  Move-FSFile $draft $Destination
}
$journalStarted=$false
$hostPhasePublished=$false
try {
  $fileIntents=[IO.File]::Open((Io-Path $fileIntentPath),[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::Read)
  Save-InstallState -First
  $journalStarted=$true
  Set-InstallerProgress 'install-payload' '安装插件资源' $manifest.files.Count
  foreach($f in $manifest.files){$to=Join-Path $install $f.path;$dir=Split-Path $to -Parent;New-FSDirectory $dir|Out-Null;$from=Package-Source $PSScriptRoot $f.path;Publish-InstallFile $to (Hash $from) -Source $from;Complete-InstallerProgressItem}
  Set-InstallerProgress 'install-runtime'  '安装与核对运行库' (4*@(Vc-Names).Count)
  foreach($subdirectory in @('ui','runtime','worker','adapters/se/patcher')){foreach($name in (Vc-Names)){$from=Join-Path $PSScriptRoot ('Support/VC/'+$name);$to=Join-Path $install ($subdirectory+'/'+$name);$expected=Hash $from;if(Test-FSPath -LiteralPath $to){if((Hash $to) -ne $expected){throw 'Core runtime conflicts with private CRT.'};Complete-InstallerProgressItem;continue};Publish-InstallFile $to $expected -Source $from;Complete-InstallerProgressItem}}

  Set-InstallerProgress 'install-maintenance' '安装维护脚本' 11
  foreach($name in @('Common.ps1','Recover.ps1','Repair.ps1','Uninstall.ps1','Initialize-WindowsPowerShell.ps1','InstallerDiscovery.ps1','AegisubIntegration.ps1','VlcIntegration.ps1','PotPlayerIntegration.ps1','BuzzConnection.ps1','ScanInstalledHosts.ps1')){$to=Join-Path $install $name;$from=Join-Path $PSScriptRoot $name;Publish-InstallFile $to (Hash $from) -Source $from;Complete-InstallerProgressItem}
  Set-InstallerProgress 'configure-runtime' '配置并校验运行环境'
  $runtime=Join-Path $install 'runtime';$config=@{workerExecutable=(Join-Path $install 'worker/opencc-se-worker.exe');resourceDirectory=(Join-Path $install 'resources');cacheDirectory=$cache;taskHostExecutable=(Join-Path $runtime 'TaskHostRunner.exe');diagnosticsDirectory=(Join-Path $install 'observations');taskHostFiles=@(Get-FSChildren -LiteralPath $runtime -File|Sort-Object Name|ForEach-Object{@{name=$_.Name;sha256=Hash $_.FullName}})}
  $configBytes=[Text.UTF8Encoding]::new($false).GetBytes(($config|ConvertTo-Json -Depth 10));$configHash=(Hash-Bytes $configBytes)
  $globalConfig=Join-Path $install 'ui/validation-config.json';Publish-InstallFile $globalConfig $configHash -Bytes $configBytes
  $configMirror=Join-Path $install 'runtime/validation-config.backup.json';Publish-InstallFile $configMirror $configHash -Bytes $configBytes
  if(@($hosts|Where-Object {$_.kind -eq 'SubtitleEdit'}).Count){
    $seConfigSource=Join-Path $install 'adapters/OpenCC.SE.Adapter.json';$adapter=@{adapterPath=(Join-Path $install 'adapters/OpenCC.SE.Adapter.dll');adapterSha256=$adapterHash;uiPath=(Join-Path $install 'ui/OpenCC.exe');uiSha256=$uiHash;qaDiagnostics=$false}
    $seConfigBytes=[Text.UTF8Encoding]::new($false).GetBytes(($adapter|ConvertTo-Json));$seConfigHash=(Hash-Bytes $seConfigBytes)
    Publish-InstallFile $seConfigSource $seConfigHash -Bytes $seConfigBytes
  }
  if($buzzBridge){
    $connectionDirectory=Join-Path $install 'connections/Buzz'
    New-FSDirectory $connectionDirectory|Out-Null
    Assert-DirectoryChain $connectionDirectory
    $user=[Security.Principal.WindowsIdentity]::GetCurrent().User
    $acl=[Security.AccessControl.DirectorySecurity]::new()
    $acl.SetAccessRuleProtection($true,$false)
    $allow=[Security.AccessControl.FileSystemAccessRule]::new($user,'FullControl','ContainerInherit,ObjectInherit','None','Allow')
    $acl.AddAccessRule($allow)
    Set-Acl -LiteralPath $connectionDirectory -AclObject $acl
    Publish-InstallFile (Join-Path $connectionDirectory 'OpenCC.BuzzBridge.exe') $buzzBridge.sha256 -Source $buzzBridge.path
    $settings=New-OpenCCBuzzSettings $config
    $data=[Text.UTF8Encoding]::new($false).GetBytes(($settings|ConvertTo-Json -Compress))
    $digest=Hash-Bytes $data
    foreach($name in @('connection.json','connection.backup.json')){
      Publish-InstallFile (Join-Path $connectionDirectory $name) $digest -Bytes $data
    }
  }
  $state.hostTransactions=@(foreach($h in $hosts){@{path=$h.path;status='pending';error=$null}})
  Confirm-OpenCCHostTransactions $state
  $state.status='partial'
  $fileIntents.Dispose();$fileIntents=$null
  $pendingLog=$state.fileIntentLog
  [void]$state.Remove('fileIntentLog')
  $state.files=$state.files.ToArray()
  try{Save-InstallState}catch{[void]$state.Remove('hostTransactions');$state.fileIntentLog=$pendingLog;throw}
  $hostPhasePublished=$true
  $complete=Invoke-OpenCCHostTransactions $state install $PSScriptRoot $TargetProgress
  if($complete){Complete-OpenCCStockBuzzEntry $state $PSScriptRoot;"Installed OpenCC at $install"}
  else {
    if($null -eq $OperationResult){throw 'Some application locations failed. Use normal Repair to retry their integration.'}
    $OperationResult.partial=$true
  }
} catch {
  $cause=$_.Exception.Message
  if($hostPhasePublished){throw}
  if($journalStarted -and (Test-FSPath -LiteralPath $statePath -PathType Leaf)){
    $state.status='recovery-required'
    try{Save-InstallState}catch{Write-Warning 'The last complete installation journal was retained.'}
  }
  throw "Installation stopped. Reopen this installer, select the same plugin location, Rescan, then choose Repair for an interrupted copy or Uninstall to restore an integrated host. $cause"
} finally {
  if($fileIntents){$fileIntents.Dispose()}
  try{
    if($hostPhasePublished -and (Test-FSPath -LiteralPath $fileIntentPath -PathType Leaf)){
      Remove-FSItem -LiteralPath $fileIntentPath -Force
    }
    if(@(Get-FSChildren -LiteralPath $staging -Force).Count -eq 0){Remove-FSItem -LiteralPath $staging -Force}
    if(!$hadObservations -and @(Get-FSChildren -LiteralPath $observations -Force).Count -eq 0){Remove-FSItem -LiteralPath $observations -Force}
  }catch{Write-Warning 'The private installation staging directory was retained.'}
}
