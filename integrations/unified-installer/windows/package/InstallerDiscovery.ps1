# Presentation/discovery wrapper only. Core file transactions remain in their existing scripts.
. "$PSScriptRoot/AegisubIntegration.ps1"
. "$PSScriptRoot/VlcIntegration.ps1"
. "$PSScriptRoot/PotPlayerIntegration.ps1"
. "$PSScriptRoot/StemHostIntegration.ps1"

$script:OpenCCSetupStrings=$null
if($env:OPENCC_SETUP_LANGUAGE -and (Test-Path -LiteralPath "$PSScriptRoot/setup-locales.json")){
  $catalog=Get-Content -LiteralPath "$PSScriptRoot/setup-locales.json" -Encoding UTF8 -Raw|ConvertFrom-Json
  $script:OpenCCSetupStrings=$catalog|Where-Object locale -eq $env:OPENCC_SETUP_LANGUAGE|Select-Object -First 1
}
function Get-OpenCCSetupText([string]$Key,[string]$Fallback){
  if($script:OpenCCSetupStrings -and $script:OpenCCSetupStrings.$Key){return $script:OpenCCSetupStrings.$Key}
  return $Fallback
}

$script:OpenCCDiscoveredExecutables=@{
  'autosubs.exe'=@{kind='AutoSubs';name='AutoSubs';registry='AutoSubs';folders=@('AutoSubs','AutoSubs-Ultra')}
  'SubtitleEdit.exe'=@{kind='SubtitleEdit';name='Subtitle Edit';registry='Subtitle\s*Edit';folders=@('Subtitle Edit')}
  'aegisub.exe'=@{kind='Aegisub';name='Aegisub';registry='^Aegisub\b';folders=@('Aegisub')}
  'vlc.exe'=@{kind='VLC';name='VLC';registry='^VLC\b';folders=@('VideoLAN/VLC');pending=$true}
  'PotPlayerMini64.exe'=@{kind='PotPlayer';name='PotPlayer';registry='^(?:Daum\s+|Kakao\s+)?PotPlayer\b';folders=@('DAUM/PotPlayer','PotPlayer');pending=$true}
}

function Normalize-OpenCCInstallRoot([string]$Path){
  $root=Normalize-InstallLocation $Path
  if($root.Length -gt [IO.Path]::GetPathRoot($root).Length){$root=$root.TrimEnd('\')}
  return $root
}
function Get-OpenCCInstallationJournal([string]$InstallRoot){
  $path=Join-Path $InstallRoot 'install-state.json';if(!(Test-FSPath -LiteralPath $path -PathType Leaf)){return}
  Assert-DirectoryChain $InstallRoot
  $item=Get-FSItem -LiteralPath $path -Force
  if($item.Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Preserve the installation journal reparse point.'}
  $state=Get-Content -LiteralPath $path -Raw -Encoding UTF8|ConvertFrom-Json
  if($state.schema -ne 'OpenCC.UnifiedPrototypeInstall/1' -or (Normalize-OpenCCInstallRoot $state.installRoot) -ine (Normalize-OpenCCInstallRoot $InstallRoot)){throw 'The installation record does not belong to this location. Preserve it and use recovery.'}
  return $state
}
function Get-OpenCCInstalledBindings([string]$InstallRoot){
  $state=Get-OpenCCInstallationJournal $InstallRoot
  if(!$state){return @()}
  return @($state.hosts | Where-Object {$_})+@($state.aegisub | Where-Object {$_})+@($state.vlc | Where-Object {$_})+@($state.potplayer | Where-Object {$_})
}
function Get-OpenCCDiscoveredHost([string]$Path,[object[]]$Bindings){
  if([IO.Path]::GetFileName($Path) -ieq 'vlc.exe'){
    $owned=@($Bindings|Where-Object {$_.kind -eq 'VLC' -and $_.path -ieq $Path})
    if($owned.Count -gt 1){throw 'Duplicate VLC recovery record.'}
    return Get-OpenCCVlcIdentity $Path ($owned|Select-Object -First 1)
  }
  if([IO.Path]::GetFileName($Path) -ieq 'PotPlayerMini64.exe'){
    $owned=@($Bindings|Where-Object {$_.kind -eq 'PotPlayer' -and $_.path -ieq $Path})
    if($owned.Count -gt 1){throw 'Duplicate PotPlayer recovery record.'}
    return Get-OpenCCPotPlayerIdentity $Path ($owned|Select-Object -First 1)
  }
  if([IO.Path]::GetFileName($Path) -ieq 'aegisub.exe'){
    $owned=@($Bindings|Where-Object {$_.kind -eq 'Aegisub' -and $_.path -ieq $Path})
    if($owned.Count -gt 1){throw 'Duplicate Aegisub recovery record.'}
    return Get-OpenCCAegisubIdentity $Path ($owned|Select-Object -First 1)
  }
  Assert-DirectoryChain (Split-Path $Path -Parent)
  $item=Get-FSItem -LiteralPath $Path -Force
  if($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)){throw 'The application executable must be a regular file.'}
  try{return Detect-Host $Path}catch{
    $binding=@($Bindings|Where-Object {$_.path -ieq $Path -and $_.kind -eq 'SubtitleEdit'})
    if($binding.Count -ne 1){throw}
    $identity=Get-SeIdentity $binding[0].hash;$actual=Hash $Path
    if(!(Test-SePatchIdentity $identity $actual)){throw 'The installed application identity changed. Preserve its recovery records.'}
    return @{kind='SubtitleEdit';path=[IO.Path]::GetFullPath($Path);hash=$actual;version=$identity.version}
  }
}
function Test-OpenCCInstalledPath([string]$Path){
  if($Path -notmatch '^[A-Za-z]:[\\/]'){return $false}
  foreach($part in ($Path -split '[\\/]')){
    if($part -match '^(?:Downloads?|Trash|Temp|Tmp|ProgramData\.old|Windows\.old|[$]Recycle\.Bin|node_modules|Payload|SubtitleEdit-OpenCC-Candidate|actual-normal-file-closure)$' -or
       $part -match '(?:^|[ ._-])(?:qa[0-9]*|ultra[0-9]+|tests?|testing|fixtures?|dev(?:elopment)?|codex|builds?|dist|staging|backups?|artifacts?|caches?|research|source)(?:$|[ ._-])' -or $part -match '\.opencc-'){return $false}
  }
  $volume=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($Path))
  if($volume.DriveType -notin @([IO.DriveType]::Fixed,[IO.DriveType]::Removable)){return $false}
  $directory=[IO.DirectoryInfo]::new((Split-Path $Path -Parent))
  while($directory -and $directory.Parent){
    if(Test-FSPath -LiteralPath (Join-Path $directory.FullName '.git')){return $false}
    $directory=$directory.Parent
  }
  return $true
}

function Get-OpenCCFileIdentity([string]$Path){
  if(-not ('OpenCC.Installer.SourceFileIdentity' -as [type])){
    Add-Type -TypeDefinition @'
using System;
using System.ComponentModel;
using System.IO;
using System.Runtime.InteropServices;
using Microsoft.Win32.SafeHandles;
namespace OpenCC.Installer {
    public static class SourceFileIdentity {
        [StructLayout(LayoutKind.Sequential)]
        struct Info {
            public uint Attributes;
            public System.Runtime.InteropServices.ComTypes.FILETIME Created, Accessed, Modified;
            public uint Volume, SizeHigh, SizeLow, Links, IndexHigh, IndexLow;
        }
        [DllImport("kernel32.dll",SetLastError=true)]
        static extern bool GetFileInformationByHandle(SafeFileHandle file,out Info info);
        public static string Read(string path) {
            using (var f=File.Open(path,FileMode.Open,FileAccess.Read,FileShare.ReadWrite|FileShare.Delete)) {
                Info info;
                if(!GetFileInformationByHandle(f.SafeFileHandle,out info)) throw new Win32Exception(Marshal.GetLastWin32Error());
                return info.Volume.ToString("x8")+":"+info.IndexHigh.ToString("x8")+info.IndexLow.ToString("x8");
            }
        }
    }
}
'@
  }
  return [OpenCC.Installer.SourceFileIdentity]::Read((Io-Path $Path))
}



function Get-OpenCCApplications([string]$InstallRoot,[string[]]$PreviouslyRunningApplications=@()){
  $candidates=@{};$owned=@{};$problems=@();$stats=@{directories=0;shortcuts=0;bounded=$true}
  function Add-Candidate([string]$Path,[string]$Origin,[string]$DisplayName){
    if(!$Path -or !$script:OpenCCDiscoveredExecutables.ContainsKey([IO.Path]::GetFileName($Path))){return}
    try{$full=[IO.Path]::GetFullPath($Path);if((Test-OpenCCInstalledPath $full) -and (Test-FSPath -LiteralPath $full -PathType Leaf)){if(!$candidates.ContainsKey($full)){$candidates[$full]=@{path=$full;origin=$Origin;displayName=$DisplayName}}}}catch{}
  }
  foreach($key in @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*')){
    foreach($entry in @(Get-ItemProperty $key -ErrorAction SilentlyContinue)){
      $exe=$script:OpenCCDiscoveredExecutables.Keys|Where-Object {$entry.DisplayName -match $script:OpenCCDiscoveredExecutables[$_].registry}|Select-Object -First 1
      if(!$exe){continue}
      try {
        if($entry.InstallLocation){Add-Candidate (Join-Path (Normalize-InstallLocation $entry.InstallLocation) $exe) 'Installed application' $entry.DisplayName}
        elseif($entry.DisplayIcon -match '^\s*"?([A-Za-z]:[^"]+?\.exe)"?(?:,\s*-?\d+)?\s*$'){
          Add-Candidate $Matches[1] 'Registered application' $entry.DisplayName
        }
      }catch{}
    }
  }

  $journal=$null
  try{$journal=Get-OpenCCInstallationJournal $InstallRoot;if($journal){foreach($binding in @($journal.hosts | Where-Object {$_})+@($journal.aegisub | Where-Object {$_})+@($journal.vlc | Where-Object {$_})+@($journal.potplayer | Where-Object {$_})){$owned[$binding.path]=$binding;Add-Candidate $binding.path 'Current installation'}}}catch{$problems+=$_.Exception.Message}
  $names=@($script:OpenCCDiscoveredExecutables.Keys|ForEach-Object {[IO.Path]::GetFileNameWithoutExtension($_)})
  foreach($process in @(Get-Process -Name $names -ErrorAction SilentlyContinue)){try{if($process.MainWindowHandle -ne 0){Add-Candidate $process.Path 'Running application'}}catch{}}
  $roots=@([Environment]::GetFolderPath('StartMenu'),[Environment]::GetFolderPath('CommonStartMenu'),[Environment]::GetFolderPath('Desktop'),[Environment]::GetFolderPath('CommonDesktopDirectory'))
  $queue=[Collections.Generic.Queue[object]]::new();foreach($dir in $roots){if($dir -and (Test-FSPath -LiteralPath $dir -PathType Container)){$queue.Enqueue(@{path=$dir;depth=0})}}
  $shell=$null;try{$shell=New-Object -ComObject WScript.Shell}catch{}
  while($queue.Count -gt 0 -and $stats.directories -lt 256 -and $stats.shortcuts -lt 4096){
    $next=$queue.Dequeue();$stats.directories++
    foreach($item in @(Get-FSChildren -LiteralPath $next.path -Force -ErrorAction SilentlyContinue)){
      if($item.Attributes -band [IO.FileAttributes]::ReparsePoint){continue}
      if($item.PSIsContainer){if($next.depth -lt 4){$queue.Enqueue(@{path=$item.FullName;depth=($next.depth+1)})};continue}
      if($shell -and $item.Extension -ieq '.lnk' -and $item.BaseName -notmatch '(?i)(?:^|[ ._-])(?:qa[0-9]*|test(?:ing)?|dev|backup|build)(?:$|[ ._-])'){$stats.shortcuts++;try{$shortcut=$shell.CreateShortcut($item.FullName);$target=$shortcut.TargetPath;if($target -and !$target.StartsWith('\\')){Add-Candidate $target 'Application shortcut'}}catch{}}
    }
  }
  if($null -ne $shell){[void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($shell)}
  $standardParents=@($env:ProgramFiles,${env:ProgramFiles(x86)},(Join-Path $env:LOCALAPPDATA 'Programs'))
  foreach($exe in $script:OpenCCDiscoveredExecutables.Keys){
    $descriptor=$script:OpenCCDiscoveredExecutables[$exe]
    $knownRoots=@(foreach($parent in $standardParents){if($parent){foreach($folder in $descriptor.folders){Join-Path $parent $folder}}})
    if($descriptor.kind -eq 'AutoSubs'){$knownRoots+=Join-Path $env:LOCALAPPDATA 'AutoSubs'}
    foreach($dir in $knownRoots){
      if(!(Test-FSPath -LiteralPath $dir -PathType Container)){continue}
      Add-Candidate (Join-Path $dir $exe) 'Standard application folder'
      foreach($child in @(Get-FSChildren -LiteralPath $dir -Directory -ErrorAction SilentlyContinue|Select-Object -First 32)){
        if(!($child.Attributes -band [IO.FileAttributes]::ReparsePoint)){Add-Candidate (Join-Path $child.FullName $exe) 'Standard application folder'}
      }
    }
  }
  # A portable host may have been visible only through its running window.
  # After it closes, re-probe paths from the displayed install list through the same checks.
  foreach($path in $PreviouslyRunningApplications){
    if($path -and [IO.Path]::GetFileName($path) -in @('SubtitleEdit.exe','aegisub.exe','vlc.exe','PotPlayerMini64.exe')){Add-Candidate $path 'Previously running application'}
  }
  $rows=@();$seen=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
  foreach($candidate in @($candidates.Values|Sort-Object path|Select-Object -First 256)){
    try{
      Assert-DirectoryChain (Split-Path $candidate.path -Parent)
      $exe=Get-FSItem -LiteralPath $candidate.path -Force
      if($exe.PSIsContainer -or ($exe.Attributes -band [IO.FileAttributes]::ReparsePoint)){continue}
      $identity=Get-OpenCCFileIdentity $candidate.path
      if(!$seen.Add($identity)){continue}
      $info=$exe.VersionInfo
      $descriptor=$script:OpenCCDiscoveredExecutables[$exe.Name]
      $kind=$descriptor.kind
      $name=if($candidate.displayName){$candidate.displayName}else{$info.ProductName}
      if($name -notmatch $descriptor.registry){$name=$descriptor.name}
      $name=($name -replace '[\x00-\x1F]+',' ' -replace '\s+[vV]?\d+(?:\.\d+)+(?:\s+\([^)]*\))?$', '').Trim()
      if($name.Length -gt 90){$name=$name.Substring(0,90)}
      $record=$null
      try{$record=Get-OpenCCDiscoveredHost $candidate.path @($owned.Values)}catch{}
      $version=if($record){$record.version}elseif($info.ProductVersion -match '\d+(?:\.\d+){1,3}'){$Matches[0]}else{'Unknown version'}
      $ownedHere=$owned.ContainsKey($candidate.path)
      $olderVlcUi=$kind -eq 'VLC' -and $record -and $journal -and !$ownedHere -and
        (!(Test-FSPath -LiteralPath (Join-Path $InstallRoot 'ui/OpenCC.exe') -PathType Leaf) -or
         (Hash (Join-Path $InstallRoot 'ui/OpenCC.exe')) -notin $script:OpenCCVlcCompatibleUi)
      if($olderVlcUi){$record=$null}
      $hash=if($record){$record.hash}else{$null}
      $builtIn=$kind -eq 'AutoSubs' -and $name -match '^AutoSubs[- ]Ultra$' -and
        (Test-FSPath -LiteralPath (Join-Path (Split-Path $candidate.path -Parent) 'resources/opencc/distribution.json') -PathType Leaf)
      if($builtIn){$record=$null;$hash=$null}
      $commit=@($journal.hostTransactions|Where-Object {$_.path -ieq $candidate.path -and $_.status -eq 'committed'}).Count -eq 1
      $integrated=if($kind -in @('VLC','PotPlayer')){$record.complete}elseif($kind -eq 'Aegisub'){
        $owned[$candidate.path].status -eq 'installed' -and $record.hash -ceq $script:OpenCCAegisubPin.patched -and
          $owned[$candidate.path].adapter -ceq $script:OpenCCAegisubPin.adapter
      }else{$journal.status -eq 'installed' -or $commit}
      $updateAvailable=$ownedHere -and $record -and [bool]$record.updateAvailable
      $label=if($builtIn){'OpenCC built in'}elseif($updateAvailable){'OpenCC update available'}elseif($ownedHere -and $record -and $integrated){'OpenCC installed'}elseif($ownedHere){'OpenCC installation needs attention'}elseif($record){'Ready to install'}elseif($descriptor.pending){'Host installed.'}else{'Unsupported, skipped'}
      if($olderVlcUi){$label='Host installed. Choose the folder containing the current OpenCC app to connect VLC.'}
      $rows+=,[pscustomobject]@{identity=$identity;origin=$candidate.origin;name=$name;kind=$kind;version=$version;path=$candidate.path;sha256=$hash;owned=$ownedHere;supported=($null -ne $record);updateAvailable=$updateAvailable;label=$label}
    }catch{$problems+=$_.Exception.Message}
  }
  return [pscustomobject]@{schema='OpenCC.InstallerApplicationDiscovery/2';installRoot=[IO.Path]::GetFullPath($InstallRoot);
    applications=@($rows|Sort-Object name,version,path);problems=$problems;bounds=$stats}
}

function Get-OpenCCExistingBuzzNotice([string]$InstallRoot){
  $directory=Join-Path $env:LOCALAPPDATA 'Buzz/Buzz/Cache/plugins/org.openstems.opencc'
  if(!(Test-FSPath -LiteralPath $directory)){return}
  try{
    Assert-DirectoryChain $directory
    $path=Join-Path $directory 'opencc-owner.json'
    $item=Get-FSItem -LiteralPath $path -Force -ErrorAction Stop
    if($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -or $item.Length -gt 8192){throw 'Invalid ownership record'}
    $owner=Get-Content -LiteralPath $path -Raw -Encoding UTF8 | ConvertFrom-Json -ErrorAction Stop
    if($owner.schema -cne 'OpenCC.StockBuzzOwnership/1' -or !$owner.installRoot){throw 'Invalid ownership record'}
    if($owner.installRoot -ine $InstallRoot){return 'Connected to another OpenCC installation.'}
  }catch{return 'Existing Buzz plug-in folder needs review.'}
}

function Get-OpenCCProductApplications($Applications) {
  foreach($group in @($Applications | Where-Object {
    $_.supported -and $_.label -in @('OpenCC built in','OpenCC installed','Ready to install','OpenCC update available')
  } | Group-Object kind | Sort-Object Name)){
    $group.Group | Sort-Object @{Expression={$_.origin -in @('Installed application','Registered application')};Descending=$true},
        @{Expression={$_.label -in @('OpenCC installed','OpenCC built in')};Descending=$true},path | Select-Object -First 1
  }
}

function Write-OpenCCDiscovery([string]$Path,[string]$InstallRoot){
  $result=Get-OpenCCApplications $InstallRoot
  $detectedBuzz=@(Get-OpenCCBuzzInstallations -IncludeUnsupported)
  $buzz=@($detectedBuzz|Where-Object compatible|Sort-Object @{Expression={$_.version -ceq '1.4.5'};Descending=$true},path)
  $record=Get-OpenCCInstallationJournal $InstallRoot
  $buzzOwned=$null -ne $record -and $record.buzzConnection -eq $true
  $buzzNotice=if($buzz.Count -gt 0 -and $buzz[0].version -ceq '1.4.5' -and !$record.stockBuzz){Get-OpenCCExistingBuzzNotice $InstallRoot}
  $stockAvailable=$buzz.Count -gt 0 -and $buzz[0].version -ceq '1.4.5' -and !$record.stockBuzz -and !$buzzNotice
  Add-Member -InputObject $result -NotePropertyName buzz -NotePropertyValue $buzz
  $ready=@($result.applications|Where-Object {$_.supported -and (!$_.owned -or $_.updateAvailable) -and $_.version -cne '5.5.0-beta14'}).Count
  $preview=@($result.applications|Where-Object {$_.supported -and !$_.owned -and $_.version -ceq '5.5.0-beta14'}).Count
  $owned=@($result.applications|Where-Object owned).Count
  $canAppend=$null -ne $record -and $record.status -eq 'installed' -and !$record.pendingHostAppend -and $record.stockBuzz.status -ne 'pending' -and
    @($record.hostTransactions|Where-Object {$_ -and $_.status -ne 'committed'}).Count -eq 0 -and
    @($record.aegisub|Where-Object {$_ -and $_.status -ne 'installed'}).Count -eq 0 -and
    @($record.vlc|Where-Object {$_ -and $_.status -ne 'installed'}).Count -eq 0 -and
    @($record.potplayer|Where-Object {$_ -and $_.status -ne 'installed'}).Count -eq 0
  $lines=@('[Hosts]',('Ready='+$ready),('PreviewReady='+$preview),('Owned='+($owned+[int]$buzzOwned)),('HasInstallation='+[int]($null -ne $record)),
    ('BuzzReady='+$(if(!$buzzNotice -and (!$buzzOwned -or $stockAvailable)){$buzz.Count}else{0})),('AppendBlocked='+[int]($null -ne $record -and !$canAppend)),
    ('ModelCache='+$(if($record){$record.modelCache}else{''})))
  $visible=0
  foreach($app in @(Get-OpenCCProductApplications $result.applications)){
    $name=if($app.kind -eq 'SubtitleEdit'){'Subtitle Edit'}else{$app.kind}
    $status=if($app.label -in @('OpenCC installed','OpenCC built in')){Get-OpenCCSetupText 'installed' 'Installed'}else{Get-OpenCCSetupText 'ready' 'Ready to install'}
    $lines+=('Label'+$visible+'='+$name+' '+$app.version+' - '+$status)
    $visible++
  }
  if($buzz.Count){
    $status=if($record.stockBuzz.status -eq 'committed' -or $buzzOwned){Get-OpenCCSetupText 'installed' 'Installed'}else{Get-OpenCCSetupText 'ready' 'Ready to install'}
    $lines+=('Label'+$visible+'=Buzz '+$buzz[0].version+' - '+$status)
    $visible++
  }
  $setupAssets=Join-Path $PSScriptRoot 'StemDiscovery'
  if(!(Test-Path -LiteralPath $setupAssets -PathType Container)){$setupAssets=$null}
  foreach($hostRow in @(Get-OpenCCStemHosts $InstallRoot $setupAssets)){
    $status=if($hostRow.status -eq 'connected'){Get-OpenCCSetupText 'installed' 'Installed'}else{Get-OpenCCSetupText 'ready' 'Ready to install'}
    $lines+=('Label'+$visible+'='+$hostRow.name+' '+$hostRow.version+' - '+$status)
    $visible++
  }
  $lines+=('Count='+$visible)
  [IO.File]::WriteAllLines($Path,$lines,[Text.Encoding]::Unicode)
  [IO.File]::WriteAllText(($Path+'.json'),($result|ConvertTo-Json -Depth 8),[Text.UTF8Encoding]::new($false))
}

function Resolve-OpenCCApplications([string]$Path,[string]$InstallRoot,[string]$Action,[switch]$AllowEmpty,[switch]$IncludePreview,[switch]$SkipNative){
  $displayed=Get-Content -LiteralPath $Path -Raw -Encoding UTF8|ConvertFrom-Json
  if($displayed.schema -ne 'OpenCC.InstallerApplicationDiscovery/2' -or $displayed.installRoot -ine [IO.Path]::GetFullPath($InstallRoot)){
    throw 'The application list is stale. Return and click Rescan.'
  }
  if($Action -eq 'install'){
    $owned=Get-OpenCCInstallationJournal $InstallRoot
    if($owned -and ($owned.status -ne 'installed' -or $owned.pendingHostAppend -or $owned.stockBuzz.status -eq 'pending' -or
       @($owned.hostTransactions|Where-Object {$_ -and $_.status -ne 'committed'}).Count -or
       @($owned.aegisub|Where-Object {$_ -and $_.status -ne 'installed'}).Count -or
       @($owned.vlc|Where-Object {$_ -and $_.status -ne 'installed'}).Count -or
       @($owned.potplayer|Where-Object {$_ -and $_.status -ne 'installed'}).Count)){
      throw 'This installation needs attention. Use Repair or Uninstall before adding applications.'
    }
    if($SkipNative){if(!$AllowEmpty){throw 'Choose one or more integrations.'};return}
    $formerly=@($displayed.applications|Where-Object {$_.supported -and (!$_.owned -or $_.updateAvailable) -and ($IncludePreview -or $_.version -cne '5.5.0-beta14')})
    $previouslyRunning=@($formerly|Where-Object {$_.kind -in @('SubtitleEdit','Aegisub','VLC','PotPlayer') -and $_.origin -eq 'Running application'}|ForEach-Object path)
    $fresh=Get-OpenCCApplications $InstallRoot -PreviouslyRunningApplications $previouslyRunning
    $current=@($fresh.applications|Where-Object {$_.supported -and (!$_.owned -or $_.updateAvailable) -and ($IncludePreview -or $_.version -cne '5.5.0-beta14')})
  }else{
    $fresh=Get-OpenCCApplications $InstallRoot
    $formerly=@($displayed.applications|Where-Object owned)
    $current=@($fresh.applications|Where-Object owned)
    if(@(Get-OpenCCInstalledBindings $InstallRoot).Count -ne $current.Count -or @($current|Where-Object {!$_.supported}).Count){
      throw 'Existing application ownership could not be verified. Preserve its recovery records.'
    }
  }
  if(!$current.Count -and !$AllowEmpty){throw 'No supported applications can be processed. Install or launch AutoSubs or Subtitle Edit, then Rescan.'}
  $oldRows=@($formerly|ForEach-Object {$_.path+'|'+$_.identity+'|'+$_.sha256}|Sort-Object)
  $newRows=@($current|ForEach-Object {$_.path+'|'+$_.identity+'|'+$_.sha256}|Sort-Object)
  if($oldRows.Count -ne $newRows.Count -or @(Compare-Object $oldRows $newRows).Count){throw 'The installed application list changed. Return and click Rescan.'}
  return $current
}



function Assert-OpenCCSelectedIdle([object[]]$Applications,[string]$InstallRoot){
  $root=[IO.Path]::GetFullPath($InstallRoot).TrimEnd('\')+'\';$held=@()
  foreach($process in @(Get-Process -Name 'autosubs','SubtitleEdit','aegisub','vlc','PotPlayerMini64','OpenCC','TaskHostRunner','opencc-se-worker','OpenCC.Streaming.Worker','OpenCC.BuzzBridge','OpenCC-1.4.2','OpenCC-1.4.3','OpenCC-1.4.4','OpenCC-1.4.5','python','pythonw' -ErrorAction SilentlyContinue)){
    try{$path=$process.Path}catch{continue};if(!$path){continue}
    $match=@($Applications|Where-Object {[string]::Equals($_.path,$path,[StringComparison]::OrdinalIgnoreCase)})
    if($match.Count){$held+=($match[0].name+' '+$match[0].version)}
    elseif($path.StartsWith($root,[StringComparison]::OrdinalIgnoreCase)){$held+=('OpenCC')}
  }
  if($held.Count){$busyFailure=[IO.IOException]::new(('In use: '+($held -join '; ')+'. Save your work, finish or cancel active tasks normally, and close these application or plugin windows. Then click Retry.'));$busyFailure.Data['OpenCC.InstallationBusy']=$true;throw $busyFailure}
}
function Get-OpenCCMaintenanceError([string]$Message){
  if($Message -match '^Cannot inspect a running (host|process)') {return 'A running process could not be inspected safely. Retry with sufficient access. No application has been closed and all existing ownership checks remain active.'}
  return $Message
}
