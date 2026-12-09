$script:OpenCCVlcExe='63d0d02df6e466d642b824dc66be6b5a134bf98b26747ffac8ec0d879dc180d7'
$script:OpenCCVlcCompatibleUi=@(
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
  '74c6bb84f0af61dc69aa464b932755ddd7d3eb1b7e306096f09236a57f097a0a',
  'ac1d6c1bb1a03dc74a224a60290cbc0110b7c785f4f1a6bacf40c2cf9ce11b82',
  '44a78f3bf5e4a4c98dd9b131fabbe275dceb97d4b58796528f0ade5c7ec6fc2b',
  'aa53e045326933e1c84172b7dfc3dbc657364673b8b471af67ebea3ca71ab091',
  'ffb0a7e1814cdd4f8fe7ab63db1ce1dcc8a7e2637088d986c2bc32c6a177e6a5',
  '576c4ba734baab0a2122925d8b19433ac543a913c13a0ee2b28894a968c30def',
  '3313824058f61119edae6cdc6ad2f97462fd2cfb863a2392a84896e7e5e4d1f0'
  '84f0c614a879841fc1a13de7f07f2af18ad1cca26a00fc911af0cc8ef37ef40c'
  'ec336d6248545d022272b9fb5bc82966cce11719c19fa62863933a382589a88b'
  '58a587114447ff8b25f09fd6a2cd800b4167f3ecbd41c65259ce59ad636c63b1',
  'b2ce6a641fd0b7f0cf51f1ea26994fef9eedb5db9eca142fd07b5496e4f33687'
)
$script:OpenCCVlcAdapter='952cbd0cf4068248a0b914616b1b52431165f01cd56ce7566e453f53f15fbe6b'
$script:PreviousOpenCCVlcAdapters=@(
  '25048b67eff9c5f975d789198c14f721e204f6ecad81621d1c0d759279c27b0c',
  'a50308b883724e1c2e718b47fc947d2a27379077ffafc448ebfc999b4cfbd85a',
  'bd7263aa300a7d0d33d5b7f73f1312e03955c33505fee903b51c901a718ea058',
  'd6b7ff0a14245107975a0035c482c2329ef333643b49f7e255c5faa6bc13f362',
  '8171774862ab4ac1cd959295074804962f5284ed709bc2061bc6a907a8554af1',
  'b689eaf104c1d8dfa6c5388727995b2131230bf190766e7d873cc817b7ed9776',
  'db2d22d4471b5215b24ddb784601aae57de89751774907a7e9a4240ad2f578c2',
  'e757b07ad320080d94311d8f5e0ed613a899ad9b7e2a35cd2c405d4f12e6e784'
)
$script:OpenCCVlcModules=@(
  @{file='plugins/gui/libqt_plugin.dll';original='3291b10563ce246549b3a2607466becb6697f3e81486df421aaed441003f2f81';patched='d4bd25fa632253cc87b59439a9bb732257370e5b79137e531cde8d36f5181701'}
  @{file='plugins/lua/liblua_plugin.dll';original='f6a2a08dcbf7ce812a8222a77001b9cd927ede037efaa363d0687389dde3e546';previous=@('833ba8d371b5f86f5f60dceb2b84a0fe08965c08b8a255d7ff8fe0bc895eb0a1','cb7b6b3cf3f171b5a59a3e7d7e471a23911ea039438256981911a704d49bf194');patched='09c2eba177d3e4210c1a0081aed83d80a6b637f032233991f34fc935f4fe7a35'}
)

function Test-OpenCCVlcFile([string]$Path,[string]$Expected) {
  if(!(Test-FSPath -LiteralPath $Path -PathType Leaf)){return $false}
  $item=Get-FSItem -LiteralPath $Path -Force
  return !($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -and (Hash $Path) -ceq $Expected
}

function Get-OpenCCVlcIdentity([string]$Path,$Record) {
  if([IO.Path]::GetFileName($Path) -ine 'vlc.exe'){return}
  $dir=Split-Path $Path -Parent
  Assert-DirectoryChain $dir
  if(!(Test-OpenCCVlcFile $Path $script:OpenCCVlcExe)){return}
  $core=Join-Path $dir 'libvlccore.dll'
  if(!(Test-OpenCCVlcFile $core 'c089f281affe1e85c61edd5996c2b496191f82fa5cdc7ef709b0c09bf754cdbe')){return}
  if($Record -and ($Record.kind -cne 'VLC' -or $Record.path -ine $Path -or $Record.hash -cne $script:OpenCCVlcExe -or
      $Record.version -cne '3.0.24' -or $Record.settings -cnotmatch '^[0-9a-f]{64}$' -or
      $Record.status -cnotin @('applying','installed','removing'))){throw 'VLC recovery record is invalid.'}
  $integrated=$null -ne $Record -and $Record.status -eq 'installed'
  $moduleUpdate=$false
  foreach($module in $script:OpenCCVlcModules){
    $file=Join-Path $dir $module.file
    Assert-DirectoryChain (Split-Path $file -Parent)
    if(!(Test-FSPath -LiteralPath $file -PathType Leaf)){return}
    $actual=Hash $file
    $previous=@($module.previous)
    if($actual -cne $module.original -and (!$Record -or $actual -cnotin (@($module.patched)+$previous))){return}
    if((Get-FSItem -LiteralPath $file -Force).Attributes -band [IO.FileAttributes]::ReparsePoint){return}
    $moduleUpdate=$moduleUpdate -or $actual -cin $previous
    $integrated=$integrated -and $actual -cne $module.original -and (Test-OpenCCVlcFile ($file+'.opencc-original') $module.original)
  }
  $ext=Join-Path $dir 'lua/extensions'
  Assert-DirectoryChain $ext
  $adapter=Join-Path $ext 'opencc.lua'
  $integrated=$integrated -and (Test-OpenCCVlcFile (Join-Path $ext 'opencc-launcher.txt') $Record.settings)
  $adapterCurrent=$integrated -and (Test-OpenCCVlcFile $adapter $script:OpenCCVlcAdapter)
  $adapterUpdate=$integrated -and [bool]($script:PreviousOpenCCVlcAdapters |
    Where-Object {Test-OpenCCVlcFile $adapter $_} | Select-Object -First 1)
  $updateAvailable=$adapterUpdate -or ($adapterCurrent -and $moduleUpdate)
  $complete=$adapterCurrent -and !$moduleUpdate
  return [pscustomobject]@{kind='VLC';path=$Path;version='3.0.24';hash=$script:OpenCCVlcExe;complete=$complete;updateAvailable=$updateAvailable}
}

function Assert-OpenCCVlcStopped([string]$Path) {
  foreach($process in @(Get-Process vlc -ErrorAction SilentlyContinue)){
    if(!$process.Path -or $process.Path -ieq $Path){throw 'Close VLC before changing its OpenCC integration.'}
  }
}

function Set-OpenCCVlcIntegration($State,$Selection,[string]$PackageRoot,[switch]$Remove) {
  $path=$Selection.path
  $dir=Split-Path $path -Parent
  $root=$State.installRoot.TrimEnd('\')+'\'
  if($path.StartsWith($root,[StringComparison]::OrdinalIgnoreCase) -or $root.StartsWith($dir.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Choose a separate OpenCC installation folder.'}
  Assert-OpenCCVlcStopped $path
  $records=@($State.vlc | Where-Object {$_})
  $matches=@($records | Where-Object path -ieq $path)
  if($matches.Count -gt 1){throw 'Duplicate VLC recovery records.'}
  $record=$matches | Select-Object -First 1
  if(!(Get-OpenCCVlcIdentity $path $record) -or (!$record -and ($Remove -or $Selection.sha256 -cne $script:OpenCCVlcExe))){throw 'VLC changed. Rescan installed applications.'}
  $ext=Join-Path $dir 'lua/extensions'
  Assert-DirectoryChain $ext
  $adapter=Join-Path $ext 'opencc.lua'
  $settings=Join-Path $ext 'opencc-launcher.txt'
  if(!$Remove){
    if($record.status -eq 'removing'){throw 'Finish removing the previous VLC integration.'}
    $userLua=Join-Path $env:APPDATA 'vlc/lua/extensions/opencc.lua'
    if(Test-FSPath -LiteralPath $userLua){throw "An existing VLC user extension must be moved before installation: $userLua"}
    $ui=Get-OpenCCSharedHostSource $State 'ui/OpenCC.exe'
    if($ui.sha256 -notin $script:OpenCCVlcCompatibleUi){throw 'Choose the folder containing the current OpenCC app to connect VLC.'}
    $bytes=[Text.UTF8Encoding]::new($false).GetBytes($ui.path)
    $settingsHash=Hash-Bytes $bytes
    if($record -and $settingsHash -cne $record.settings){throw 'VLC launcher ownership changed.'}
    $support=Join-Path $PackageRoot 'Support/VLC'
    $payload=@{'opencc.lua'=$script:OpenCCVlcAdapter}
    foreach($module in $script:OpenCCVlcModules){$payload[[IO.Path]::GetFileName($module.file)]=$module.patched}
    foreach($name in $payload.Keys){
      $source=Join-Path $support $name
      if(!(Test-FSPath -LiteralPath $source -PathType Leaf)){throw "Missing VLC payload: $name"}
      Assert-OpenCCOwnedHostFile $source $payload[$name]
    }
  }else{$settingsHash=$record.settings}
  $owned=@{}
  $previousAdapter=if($record){$script:PreviousOpenCCVlcAdapters | Where-Object { Test-OpenCCVlcFile $adapter $_ } | Select-Object -First 1}
  $owned[$adapter]=if($previousAdapter){$previousAdapter}else{$script:OpenCCVlcAdapter}
  $adapterStage=$adapter+'.opencc-stage'
  $owned[$adapterStage]=$script:OpenCCVlcAdapter
  $owned[$settings]=$settingsHash
  foreach($module in $script:OpenCCVlcModules){
    $file=Join-Path $dir $module.file
    $owned[$file+'.opencc-original']=$module.original
    $owned[$file+'.opencc-stage']=$module.patched
    if((Hash $file) -cne $module.original -and !(Test-FSPath -LiteralPath ($file+'.opencc-original'))){throw 'Original VLC module backup is missing.'}
  }
  foreach($file in $owned.Keys){
    if(!$record -and (Test-FSPath -LiteralPath $file)){throw "Preserve existing VLC file: $file"}
    Assert-OpenCCOwnedHostFile $file $owned[$file]
  }
  if(!$record){
    $record=[pscustomobject]@{kind='VLC';path=$path;version='3.0.24';hash=$script:OpenCCVlcExe;status='applying';settings=$settingsHash}
    Add-Member -InputObject $State -NotePropertyName vlc -NotePropertyValue @($records+@($record)) -Force
  }
  $record.status=if($Remove){'removing'}else{'applying'}
  Save-OpenCCHostTransactions $State
  if(!$Remove){
    if($previousAdapter){
      if(!(Test-FSPath -LiteralPath $adapterStage)){Copy-New (Join-Path $support 'opencc.lua') $adapterStage}
      Assert-OpenCCOwnedHostFile $adapterStage $script:OpenCCVlcAdapter
      Assert-OpenCCVlcStopped $path
      Assert-OpenCCOwnedHostFile $adapter $previousAdapter
      Replace-FSFile $adapterStage $adapter $null
    }
    if(!(Test-FSPath -LiteralPath $adapter)){Copy-New (Join-Path $support 'opencc.lua') $adapter}
    if(!(Test-FSPath -LiteralPath $settings)){Write-NewBytes $settings $bytes}
    Assert-OpenCCOwnedHostFile $adapter $script:OpenCCVlcAdapter
    Assert-OpenCCOwnedHostFile $settings $settingsHash
  }
  foreach($module in $script:OpenCCVlcModules){
    $file=Join-Path $dir $module.file
    $backup=$file+'.opencc-original'
    $stage=$file+'.opencc-stage'
    Assert-OpenCCVlcStopped $path
    if($Remove){
      if((Hash $file) -cin (@($module.patched)+@($module.previous))){
        Assert-OpenCCOwnedHostFile $backup $module.original
        Replace-FSFile $backup $file $null
      }
      Assert-OpenCCOwnedHostFile $file $module.original
    }else{
      if(!(Test-FSPath -LiteralPath $backup)){Copy-New $file $backup}
      Assert-OpenCCOwnedHostFile $backup $module.original
      if((Hash $file) -cin (@($module.original)+@($module.previous))){
        if(!(Test-FSPath -LiteralPath $stage)){Copy-New (Join-Path $support ([IO.Path]::GetFileName($file))) $stage}
        Assert-OpenCCOwnedHostFile $stage $module.patched
        Replace-FSFile $stage $file $null
      }
      Assert-OpenCCOwnedHostFile $file $module.patched
    }
  }
  if($Remove){
    foreach($file in $owned.Keys){
      if(Test-FSPath -LiteralPath $file){Assert-OpenCCOwnedHostFile $file $owned[$file];Remove-FSItem -LiteralPath $file -Force}
    }
    $State.vlc=@($records | Where-Object path -ine $path)
  }else{$record.status='installed'}
  Save-OpenCCHostTransactions $State
}
