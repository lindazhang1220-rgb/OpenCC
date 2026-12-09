$script:OpenCCPotPlayerCompatibleUi=@(
  '3d6eb6287e5270dd2d94586e9684a4c9aa4b0a37641b8bfe565d53de2d2f474d',
  '411c51f2fe352a3b69a5542da863210bd18000e7b67a441952845841dcd78c1c',
  '69700a96da9d64c09a0365014322005b40be8acffbd92bbdad0d1ce6071c1b36',
  '28fe542e079e888ebf5f632f51fe5785ac2ba7be7da17b6135f758b514e34dee',
  'edeeaf3a6f25e335bb17fa1e3265a3fb415f72780dbd63c80043f5036baad05d',
  '4f911d334d4e8b8fbec39e112f23f5636ba74ccb492872a6e2006f65528a64e4',
  '4405f55b782d2665dc0e25cad62f3a89fe0f2c98001f37993a4443dce95663b5',
  '4cc9d55a368c0a315d99fb55d87ed541c91ba36868041868a4adda0d98335442',
  'dae87c0a074d2944a62c08a78aff2e51b809eec3ca565cef8e4bcc0def890cc5',
  'caf457923f607508d52a69bb7828f5f0d9d70865f286c736eb3a44271bace2ae',
  "6beadca28477d1d7dd1ed920fb90e78a8bf1eb1d6b476ad95c4ea3fffe7e08d6",
  'ee2ee82919219abedc160aadebb7cdddc5028b021a4dd47eaad689daeeb93c4e',
  '74c6bb84f0af61dc69aa464b932755ddd7d3eb1b7e306096f09236a57f097a0a'
  'ec336d6248545d022272b9fb5bc82966cce11719c19fa62863933a382589a88b'
)
$script:OpenCCPotPlayerExe='6f0f63bee95d6715e0656f8b0bcbcce0cc3b27f03f012c8b8c4c34557a2e1cb7'
$script:OpenCCPotPlayerAdapter='8da2f43f9dd720d8c4c822531ab0c2caca83c2b3fb9ffef8ea4f35007024fcb9'
$script:OpenCCPotPlayerPreviousAdapter='66ca8120f71c4c29f20c9a8aed057fddf24f89cfec7444492dd9076a4b85497a'
$script:OpenCCPotPlayerProtocol='Software\Classes\opencc-potplayer'

function Test-OpenCCPotPlayerProtocol([string]$Ui) {
  $path=$script:OpenCCPotPlayerProtocol
  $key=[Microsoft.Win32.Registry]::CurrentUser.OpenSubKey($path)
  if(!$key){return $false}
  try {
    $command=$key.OpenSubKey('shell\open\command')
    try {
      return $key.GetValue('') -ceq 'URL:OpenCC PotPlayer Session' -and
        $key.GetValueNames() -contains 'URL Protocol' -and $command -and
        $command.GetValue('') -ceq ('"'+$Ui+'" "%1"')
    } finally {if($command){$command.Dispose()}}
  } finally {$key.Dispose()}
}

function Set-OpenCCPotPlayerProtocol([string]$Ui,[switch]$Remove) {
  $registry=[Microsoft.Win32.Registry]::CurrentUser
  $path=$script:OpenCCPotPlayerProtocol
  $existing=$registry.OpenSubKey($path)
  if($existing){
    $existing.Dispose()
    if(!(Test-OpenCCPotPlayerProtocol $Ui)){throw 'An existing OpenCC PotPlayer activation belongs to a different installation.'}
    if($Remove){$registry.DeleteSubKeyTree($path)}
    return
  }
  if($Remove){return}
  $key=$registry.CreateSubKey($path)
  try {
    $key.SetValue('','URL:OpenCC PotPlayer Session')
    $key.SetValue('URL Protocol','')
    $command=$key.CreateSubKey('shell\open\command')
    try {$command.SetValue('',('"'+$Ui+'" "%1"'))} finally {$command.Dispose()}
  } finally {$key.Dispose()}
  if(!(Test-OpenCCPotPlayerProtocol $Ui)){throw 'Could not register the OpenCC PotPlayer activation.'}
}

function Get-OpenCCPotPlayerIdentity([string]$Path,$Record) {
  if([IO.Path]::GetFileName($Path) -ine 'PotPlayerMini64.exe' -or
     !(Test-OpenCCVlcFile $Path $script:OpenCCPotPlayerExe)){return}
  $extension=Join-Path (Split-Path $Path -Parent) 'Extension/Subtitle/Search'
  if(!(Test-FSPath -LiteralPath $extension -PathType Container)){return}
  Assert-DirectoryChain $extension
  if($Record -and ($Record.kind -cne 'PotPlayer' -or $Record.path -ine $Path -or
     $Record.version -cne '261021' -or $Record.hash -cne $script:OpenCCPotPlayerExe -or
     $Record.adapter -cnotin @($script:OpenCCPotPlayerAdapter,$script:OpenCCPotPlayerPreviousAdapter) -or $Record.launcher -cnotmatch '^[0-9a-f]{64}$' -or
     $Record.status -cnotin @('applying','installed','removing'))){throw 'Invalid PotPlayer recovery record.'}
  $settings=Join-Path $extension 'OpenCC-launcher.txt'
  $complete=$Record.status -eq 'installed' -and $Record.adapter -ceq $script:OpenCCPotPlayerAdapter -and
    (Test-OpenCCVlcFile (Join-Path $extension 'SubtitleSearch - OpenCC.as') $Record.adapter) -and
    (Test-OpenCCVlcFile $settings $Record.launcher) -and
    (Test-OpenCCPotPlayerProtocol ([IO.File]::ReadAllText($settings)))
  [pscustomobject]@{kind='PotPlayer';path=$Path;version='261021';hash=$script:OpenCCPotPlayerExe;complete=$complete}
}

function Set-OpenCCPotPlayerIntegration($State,$Selection,[string]$PackageRoot,[switch]$Remove) {
  $path=$Selection.path
  $dir=Split-Path $path -Parent
  $root=$State.installRoot.TrimEnd('\')+'\'
  if($path.StartsWith($root,[StringComparison]::OrdinalIgnoreCase) -or
     $root.StartsWith($dir.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase)){
    throw 'Choose a separate OpenCC installation folder.'
  }
  foreach($process in @(Get-Process PotPlayerMini64 -ErrorAction SilentlyContinue)){
    if(!$process.Path -or $process.Path -ieq $path){throw 'Close PotPlayer before changing its OpenCC integration.'}
  }
  $rows=@($State.potplayer | Where-Object {$_})
  $matches=@($rows | Where-Object path -ieq $path)
  if($matches.Count -gt 1){throw 'Duplicate PotPlayer recovery record.'}
  $record=$matches | Select-Object -First 1
  if(!(Get-OpenCCPotPlayerIdentity $path $record) -or
     (!$record -and ($Remove -or $Selection.sha256 -cne $script:OpenCCPotPlayerExe))){
    throw 'PotPlayer changed. Rescan installed applications.'
  }
  $extension=Join-Path $dir 'Extension/Subtitle/Search'
  $adapter=Join-Path $extension 'SubtitleSearch - OpenCC.as'
  $launcher=Join-Path $extension 'OpenCC-launcher.txt'
  $ui=Get-OpenCCSharedHostSource $State 'ui/OpenCC.exe'
  if(!$Remove -and $ui.sha256 -cnotin $script:OpenCCPotPlayerCompatibleUi){throw 'Choose the folder containing the current OpenCC app to connect PotPlayer.'}
  $data=[Text.UTF8Encoding]::new($false).GetBytes($ui.path)
  $launcherHash=Hash-Bytes $data
  if($record -and $record.launcher -cne $launcherHash){throw 'PotPlayer launcher ownership changed.'}
  if(!$record -and ((Test-FSPath -LiteralPath $adapter) -or (Test-FSPath -LiteralPath $launcher))){
    throw 'PotPlayer already has an OpenCC extension. Keep the existing files and uninstall that integration before continuing.'
  }
  $actualAdapter=if($record -and (Test-OpenCCVlcFile $adapter $script:OpenCCPotPlayerPreviousAdapter)){
    $script:OpenCCPotPlayerPreviousAdapter
  }else{$script:OpenCCPotPlayerAdapter}
  Assert-OpenCCOwnedHostFile $adapter $actualAdapter
  Assert-OpenCCOwnedHostFile $launcher $launcherHash
  $staged=$adapter+'.opencc-stage'
  if(!$record -and (Test-FSPath -LiteralPath $staged)){throw 'An unrelated PotPlayer staging file already exists.'}
  Assert-OpenCCOwnedHostFile $staged $script:OpenCCPotPlayerAdapter
  if(!$Remove){
    $source=Join-Path $PackageRoot 'Support/PotPlayer/SubtitleSearch - OpenCC.as'
    if(!(Test-OpenCCVlcFile $source $script:OpenCCPotPlayerAdapter)){throw 'PotPlayer payload verification failed.'}
    if($record.status -eq 'removing'){throw 'Finish removing the previous PotPlayer integration.'}
  }
  if(!$record){
    $record=[pscustomobject]@{kind='PotPlayer';path=$path;version='261021';hash=$script:OpenCCPotPlayerExe;
      adapter=$script:OpenCCPotPlayerAdapter;launcher=$launcherHash;status='applying'}
    Add-Member -InputObject $State -NotePropertyName potplayer -NotePropertyValue @($rows+@($record)) -Force
  }
  $record.status=if($Remove){'removing'}else{'applying'}
  Save-OpenCCHostTransactions $State
  if($Remove){
    if($rows.Count -eq 1){Set-OpenCCPotPlayerProtocol $ui.path -Remove}
    foreach($file in @($adapter,$launcher,$staged)){
      if(Test-FSPath -LiteralPath $file){Remove-Item -LiteralPath $file -Force -ErrorAction Stop}
    }
    $State.potplayer=@($rows | Where-Object path -ine $path)
  }else{
    Set-OpenCCPotPlayerProtocol $ui.path
    if(!(Test-FSPath -LiteralPath $launcher)){Write-NewBytes $launcher $data}
    if($actualAdapter -cne $script:OpenCCPotPlayerAdapter){
      if(!(Test-FSPath -LiteralPath $staged)){Copy-New $source $staged}
      Replace-FSFile $staged $adapter $null
    }elseif(!(Test-FSPath -LiteralPath $adapter)){Copy-New $source $adapter}
    Assert-OpenCCOwnedHostFile $launcher $launcherHash
    Assert-OpenCCOwnedHostFile $adapter $script:OpenCCPotPlayerAdapter
    $record.adapter=$script:OpenCCPotPlayerAdapter
    $record.status='installed'
  }
  Save-OpenCCHostTransactions $State
}
