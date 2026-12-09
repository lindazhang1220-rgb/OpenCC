param([Parameter(Mandatory)][string]$Root,[Parameter(Mandatory)][string]$Action,[Parameter(Mandatory)][string]$Output)
$ErrorActionPreference='Stop'
. "$PSScriptRoot/Initialize-WindowsPowerShell.ps1"
. "$PSScriptRoot/Common.ps1"
. "$PSScriptRoot/InstallerDiscovery.ps1"
. "$PSScriptRoot/BuzzConnection.ps1"
$root=Normalize-OpenCCInstallRoot $Root
$state=Get-OpenCCInstallationJournal $root
$apps=Get-OpenCCApplications $root
$held=[Collections.Generic.List[string]]::new()
$paths=@{}
$setupIdentity=[Security.Principal.WindowsIdentity]::GetCurrent()
$isAdministrator=([Security.Principal.WindowsPrincipal]$setupIdentity).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
$programFolders=@($env:ProgramW6432,$env:ProgramFiles,${env:ProgramFiles(x86)} |
  Where-Object {$_} | Select-Object -Unique | ForEach-Object {$_.TrimEnd('\')+'\'})
$subtitleEditNeedsElevation=$false
# Include connected hosts only when setup changes their shared application or task host.
$touchConnected=$Action -ne 'install' -or ($state -and ($state.status -ne 'installed' -or ($state.releaseUpdate -and $state.releaseUpdate -notlike 'resources-*')))
if($state -and !$touchConnected){
  $owned=@{}
  foreach($file in $state.files){$owned[$file.path]=$file.sha256}
  $manifest=Get-Content -Encoding UTF8 -Raw -LiteralPath "$PSScriptRoot/CORE-MANIFEST.json"|ConvertFrom-Json
  foreach($file in $manifest.files){
    if($file.path -in @('payload/ui/OpenCC.exe','payload/worker/opencc-se-worker.exe','payload/runtime/OpenCC.WorkerClient.dll','payload/runtime/OpenCC.Plugin.TaskHost.dll') -or
       $file.path -like 'payload/ui/stem-hosts/*' -or $file.path -like 'payload/ui/stem-separation/*'){
      if($owned[(Join-Path $root $file.path.Substring(8))] -ne $file.sha256){$touchConnected=$true;break}
    }
  }
}
foreach($app in $apps.applications){
  if($app.supported -and ($touchConnected -or !$app.owned -or $app.updateAvailable)){
    $paths[$app.path]=$app.kind -replace 'SubtitleEdit','Subtitle Edit'
    if(!$isAdministrator -and $app.kind -eq 'SubtitleEdit'){
      foreach($folder in $programFolders){
        if($app.path.StartsWith($folder,[StringComparison]::OrdinalIgnoreCase)){$subtitleEditNeedsElevation=$true;break}
      }
    }
  }
}
foreach($buzz in @(Get-OpenCCBuzzInstallations|Where-Object compatible)){
  if($touchConnected -or !($state.stockBuzz.status -eq 'committed' -or $state.buzzConnection)){$paths[$buzz.path]='Buzz'}
}
foreach($proc in @(Get-Process -Name OpenCC,opencc-se-worker,TaskHostRunner,autosubs,SubtitleEdit,vlc,aegisub,PotPlayerMini64,Buzz -ErrorAction SilentlyContinue)){
  $exe=$proc.Path
  if(!$exe){continue}
  if($paths[$exe]){$held.Add($paths[$exe])}
  elseif($proc.Name -in @('OpenCC','TaskHostRunner','opencc-se-worker') -and
    ($exe.StartsWith($root.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase) -or ($state -and $owned -and $owned.ContainsKey($exe)))){$held.Add('OpenCC')}
}
if($Action -eq 'install'){
  $assets=Join-Path $PSScriptRoot 'StemDiscovery'
  if(!(Test-Path -LiteralPath $assets)){$assets=$null}
  foreach($row in @(Get-OpenCCStemHosts $root $assets)){if($row.running -and $row.status -eq 'ready'){$held.Add($row.name)}}
}
[IO.File]::WriteAllLines($Output,@(
  '[Setup]'
  'Running='+(($held|Sort-Object -Unique) -join ', ')
  'AccountSid='+$setupIdentity.User.Value
  'SubtitleEditNeedsElevation='+[int]$subtitleEditNeedsElevation
),[Text.Encoding]::Unicode)
