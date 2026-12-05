param([Parameter(Mandatory)][string]$InstallRoot)
$ErrorActionPreference='Stop'
[Console]::OutputEncoding=[System.Text.UTF8Encoding]::new($false)
. "$PSScriptRoot/Initialize-WindowsPowerShell.ps1"
. "$PSScriptRoot/Common.ps1"
. "$PSScriptRoot/InstallerDiscovery.ps1"
. "$PSScriptRoot/BuzzConnection.ps1"
. "$PSScriptRoot/StemHostIntegration.ps1"

$root=Normalize-OpenCCInstallRoot $InstallRoot
$state=Get-OpenCCInstallationJournal $root
if(!$state -or $state.status -cne 'installed'){throw 'OpenCC installation requires attention.'}
$apps=(Get-OpenCCApplications $root).applications
$processNames=@('Buzz')+@($script:OpenCCDiscoveredExecutables.Keys|ForEach-Object {[IO.Path]::GetFileNameWithoutExtension($_)})
$running=@(Get-Process -Name $processNames -ErrorAction SilentlyContinue | ForEach-Object {try{$_.Path}catch{}})
$rows=@(
  foreach($app in @(Get-OpenCCProductApplications $apps)){
    $name=if($app.kind -eq 'SubtitleEdit'){'Subtitle Edit'}else{$app.kind}
    $status=if($app.label -in @('OpenCC installed','OpenCC built in')){'connected'}else{'ready'}
    @{id=$app.kind;name=$name;version=$app.version;status=$status;running=($app.path -in $running)}
  }
  $buzz=@(Get-OpenCCBuzzInstallations | Where-Object compatible | Sort-Object version -Descending | Select-Object -First 1)
  if($buzz.Count){
    $status=if($state.stockBuzz.status -eq 'committed' -or $state.buzzConnection -eq $true){'connected'}else{'ready'}
    @{id='Buzz';name='Buzz';version=$buzz[0].version;status=$status;running=($buzz[0].path -in $running)}
  }
  foreach($stemHost in @(Get-OpenCCStemHosts $root)){
    @{id=$stemHost.id;name=$stemHost.name;version=$stemHost.version;status=$stemHost.status;running=$stemHost.running}
  }
)
ConvertTo-Json -InputObject $rows -Depth 4 -Compress
