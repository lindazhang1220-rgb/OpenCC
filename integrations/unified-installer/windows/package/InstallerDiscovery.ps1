# Presentation/discovery wrapper only. Core file transactions remain in their existing scripts.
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
  return @($state.hosts)
}
function Get-OpenCCDiscoveredHost([string]$Path,[object[]]$Bindings){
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



function Get-OpenCCApplications([string]$InstallRoot,[string[]]$PreviouslyRunningSubtitleEdit=@()){
  $candidates=@{};$owned=@{};$problems=@();$stats=@{directories=0;shortcuts=0;bounded=$true}
  function Add-Candidate([string]$Path,[string]$Origin,[string]$DisplayName){
    if(!$Path -or [IO.Path]::GetFileName($Path) -notin @('autosubs.exe','SubtitleEdit.exe')){return}
    try{$full=[IO.Path]::GetFullPath($Path);if((Test-OpenCCInstalledPath $full) -and (Test-FSPath -LiteralPath $full -PathType Leaf)){if(!$candidates.ContainsKey($full)){$candidates[$full]=@{path=$full;origin=$Origin;displayName=$DisplayName}}}}catch{}
  }
  foreach($key in @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*')){
    foreach($entry in @(Get-ItemProperty $key -ErrorAction SilentlyContinue)){
      if($entry.DisplayName -notmatch '(?i)autosubs|subtitle edit'){continue}
      $exe=if($entry.DisplayName -match 'autosubs'){'autosubs.exe'}else{'SubtitleEdit.exe'}
      try {
        if($entry.InstallLocation){Add-Candidate (Join-Path (Normalize-InstallLocation $entry.InstallLocation) $exe) 'Installed application' $entry.DisplayName}
        elseif($entry.DisplayIcon -match '^\s*"?([A-Za-z]:[^"]+?\.exe)"?(?:,\s*-?\d+)?\s*$'){
          Add-Candidate $Matches[1] 'Registered application' $entry.DisplayName
        }
      }catch{}
    }
  }

  $journal=$null
  try{$journal=Get-OpenCCInstallationJournal $InstallRoot;if($journal){foreach($binding in $journal.hosts){$owned[$binding.path]=$binding;Add-Candidate $binding.path 'Current installation'}}}catch{$problems+=$_.Exception.Message}
  foreach($process in @(Get-Process -Name 'autosubs','SubtitleEdit' -ErrorAction SilentlyContinue)){try{if($process.MainWindowHandle -ne 0){Add-Candidate $process.Path 'Running application'}}catch{}}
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
  $knownRoots=@((Join-Path $env:LOCALAPPDATA 'Programs/AutoSubs'),(Join-Path $env:LOCALAPPDATA 'AutoSubs'))
  foreach($parent in @($env:ProgramFiles,${env:ProgramFiles(x86)})){if($parent){$knownRoots+=Join-Path $parent 'AutoSubs';$knownRoots+=Join-Path $parent 'AutoSubs-Ultra';$knownRoots+=Join-Path $parent 'Subtitle Edit'}}
  foreach($dir in $knownRoots){if(Test-FSPath -LiteralPath $dir -PathType Container){Add-Candidate (Join-Path $dir 'autosubs.exe') 'Standard application folder';Add-Candidate (Join-Path $dir 'SubtitleEdit.exe') 'Standard application folder';foreach($child in @(Get-FSChildren -LiteralPath $dir -Directory -ErrorAction SilentlyContinue|Select-Object -First 32)){if(!($child.Attributes -band [IO.FileAttributes]::ReparsePoint)){Add-Candidate (Join-Path $child.FullName 'autosubs.exe') 'Standard application folder';Add-Candidate (Join-Path $child.FullName 'SubtitleEdit.exe') 'Standard application folder'}}}}
  # A portable Subtitle Edit may have been visible only through its running window.
  # After it closes, re-probe paths from the displayed install list through the same checks.
  foreach($path in $PreviouslyRunningSubtitleEdit){
    if($path -and [IO.Path]::GetFileName($path) -ieq 'SubtitleEdit.exe'){Add-Candidate $path 'Previously running application'}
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
      $kind=if($exe.Name -ieq 'SubtitleEdit.exe'){'SubtitleEdit'}else{'AutoSubs'}
      $name=if($candidate.displayName){$candidate.displayName}else{$info.ProductName}
      if($name -notmatch '(?i)autosubs|subtitle\s*edit'){$name=if($kind -eq 'SubtitleEdit'){'Subtitle Edit'}else{'AutoSubs'}}
      $name=($name -replace '[\x00-\x1F]+',' ' -replace '\s+[vV]?\d+(?:\.\d+)+(?:\s+\([^)]*\))?$', '').Trim()
      if($name.Length -gt 90){$name=$name.Substring(0,90)}
      $record=$null
      try{$record=Get-OpenCCDiscoveredHost $candidate.path @($owned.Values)}catch{}
      $version=if($record){$record.version}elseif($info.ProductVersion -match '\d+(?:\.\d+){1,3}'){$Matches[0]}else{'Unknown version'}
      $ownedHere=$owned.ContainsKey($candidate.path)
      $hash=if($record){$record.hash}else{$null}
      $builtIn=$kind -eq 'AutoSubs' -and $name -match '^AutoSubs[- ]Ultra$' -and
        (Test-FSPath -LiteralPath (Join-Path (Split-Path $candidate.path -Parent) 'resources/opencc/distribution.json') -PathType Leaf)
      if($builtIn){$record=$null;$hash=$null}
      $commit=@($journal.hostTransactions|Where-Object {$_.path -ieq $candidate.path -and $_.status -eq 'committed'}).Count -eq 1
      $label=if($builtIn){'OpenCC built in'}elseif($ownedHere -and $record -and ($journal.status -eq 'installed' -or $commit)){'OpenCC installed'}elseif($ownedHere){'OpenCC installation needs attention'}elseif($record){'Ready to install'}else{'Unsupported, skipped'}
      $rows+=,[pscustomobject]@{identity=$identity;origin=$candidate.origin;name=$name;kind=$kind;version=$version;path=$candidate.path;sha256=$hash;owned=$ownedHere;supported=($null -ne $record);label=$label}
    }catch{$problems+=$_.Exception.Message}
  }
  return [pscustomobject]@{schema='OpenCC.InstallerApplicationDiscovery/2';installRoot=[IO.Path]::GetFullPath($InstallRoot);
    applications=@($rows|Sort-Object name,version,path);problems=$problems;bounds=$stats}
}

function Write-OpenCCDiscovery([string]$Path,[string]$InstallRoot){
  $result=Get-OpenCCApplications $InstallRoot
  $detectedBuzz=@(Get-OpenCCBuzzInstallations -IncludeUnsupported)
  $buzz=@($detectedBuzz|Where-Object compatible|Sort-Object @{Expression={$_.version -ceq '1.4.5'};Descending=$true},path)
  $record=Get-OpenCCInstallationJournal $InstallRoot
  $buzzOwned=$null -ne $record -and $record.buzzConnection -eq $true
  $stockAvailable=$buzz.Count -gt 0 -and $buzz[0].version -ceq '1.4.5' -and !$record.stockBuzz
  Add-Member -InputObject $result -NotePropertyName buzz -NotePropertyValue $buzz
  $ready=@($result.applications|Where-Object {$_.supported -and !$_.owned -and $_.version -cne '5.5.0-beta14'}).Count
  $preview=@($result.applications|Where-Object {$_.supported -and !$_.owned -and $_.version -ceq '5.5.0-beta14'}).Count
  $owned=@($result.applications|Where-Object owned).Count
  $canAppend=$null -ne $record -and $record.status -eq 'installed' -and !$record.pendingHostAppend -and $record.stockBuzz.status -ne 'pending' -and
    @($record.hostTransactions|Where-Object status -ne 'committed').Count -eq 0
  $lines=@('[Hosts]','Count=3',('Ready='+$ready),('PreviewReady='+$preview),('Owned='+($owned+[int]$buzzOwned)),
    ('BuzzReady='+$(if(!$buzzOwned -or $stockAvailable){$buzz.Count}else{0})),('AppendBlocked='+[int]($null -ne $record -and !$canAppend)),
    ('ModelCache='+$(if($record){$record.modelCache}else{''})))
  $hosts=@(@{kind='AutoSubs';label='AutoSubs'},@{kind='SubtitleEdit';label='Subtitle Edit'})
  for($i=0;$i -lt $hosts.Count;$i++){
    $hostEntry=$hosts[$i]
    $group=@($result.applications|Where-Object kind -eq $hostEntry.kind)
    $label=$hostEntry.label
    if($group.Count){
      $app=@($group|Where-Object supported|Select-Object -First 1)
      if(!$app.Count){$app=@($group[0])}
      $app=$app[0]
      $label+=' '+$app.version
      $summary=switch($app.label){
        'Ready to install' {if($app.version -ceq '5.5.0-beta14'){'Ready to add OpenCC (compatibility preview).'}else{'Ready to add OpenCC.'}}
        'Unsupported, skipped' {'Found, but this version is unsupported.'}
        default {$app.label}
      }
      if($group.Count -gt 1){$summary+=' ('+$group.Count+' copies found)'}
    }else{$summary='Not detected on this computer.'}
    $lines+=('Label'+$i+'='+$label+' -- '+$summary)
  }
  $lines+=if($buzz.Count){
    'Label2=Buzz '+$buzz[0].version+' -- '+$(
      if($record.stockBuzz.status -eq 'pending'){'Toolbar setup needs Repair.'}
      elseif($record.stockBuzz.status -eq 'committed' -and $buzz[0].version -ceq '1.4.5'){'OpenCC is available in the Buzz toolbar.'}
      elseif($stockAvailable){'Ready to add OpenCC to the Buzz toolbar.'}
      elseif($buzzOwned){'OpenCC connection installed.'}
      else{'Ready to connect.'})
  }elseif($detectedBuzz.Count){
    'Label2=Buzz '+$detectedBuzz[0].version+' -- Found. OpenCC supports Buzz 1.4.2-1.4.5.'
  }else{'Label2=Buzz 1.4.2-1.4.5 -- Not detected on this computer.'}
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
       @($owned.hostTransactions|Where-Object status -ne 'committed').Count)){
      throw 'This installation needs attention. Use Repair or Uninstall before adding applications.'
    }
    if($SkipNative){if(!$AllowEmpty){throw 'Choose one or more integrations.'};return}
    $formerly=@($displayed.applications|Where-Object {$_.supported -and !$_.owned -and ($IncludePreview -or $_.version -cne '5.5.0-beta14')})
    $previouslyRunningSubtitleEdit=@($formerly|Where-Object {$_.kind -eq 'SubtitleEdit' -and $_.origin -eq 'Running application'}|ForEach-Object path)
    $fresh=Get-OpenCCApplications $InstallRoot -PreviouslyRunningSubtitleEdit $previouslyRunningSubtitleEdit
    $current=@($fresh.applications|Where-Object {$_.supported -and !$_.owned -and ($IncludePreview -or $_.version -cne '5.5.0-beta14')})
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
  foreach($process in @(Get-Process -Name 'autosubs','SubtitleEdit','OpenCC','TaskHostRunner','opencc-se-worker','OpenCC.BuzzBridge','OpenCC-1.4.2','OpenCC-1.4.3','OpenCC-1.4.4','OpenCC-1.4.5','python','pythonw' -ErrorAction SilentlyContinue)){
    try{$path=$process.Path}catch{continue};if(!$path){continue}
    $match=@($Applications|Where-Object {[string]::Equals($_.path,$path,[StringComparison]::OrdinalIgnoreCase)})
    if($match.Count){$held+=($match[0].name+' '+$match[0].version+' (PID '+$process.Id+')')}
    elseif($path.StartsWith($root,[StringComparison]::OrdinalIgnoreCase)){$held+=('OpenCC plugin session for this installation (PID '+$process.Id+')')}
  }
  if($held.Count){$busyFailure=[IO.IOException]::new(('In use: '+($held -join '; ')+'. Save your work, finish or cancel active tasks normally, and close these application or plugin windows. Then click Retry.'));$busyFailure.Data['OpenCC.InstallationBusy']=$true;throw $busyFailure}
}
function Get-OpenCCMaintenanceError([string]$Message){
  if($Message -match '^Cannot inspect a running (host|process)') {return 'A running process could not be inspected safely. Retry with sufficient access. No application has been closed and all existing ownership checks remain active.'}
  return $Message
}
