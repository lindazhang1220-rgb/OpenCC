$script:OpenCCAegisubPin = @{
  version = '3.5.1'
  original = '5bbe9b628505871aefab59a3fcb3e12aaeadf3340e10877dfc59e345c0a23610'
  patched = '9e2a60656bb5b97b9469ea585592195fde8d4008c4be1e4012adae221ed7d2ca'
  previousPatched = @(
    '11b2ff1c1c9045878248ddc4d27ace5d9bd81604b5a702fd4da93a48ef5b8bc1'
    '91d219c26a0d080fb3074b90decc87b9dd2af5e7d0d0d4ef07b863e984abec29'
    '2e92ed575fd7277dd5ae4b9404ff091bc16d9528b89b8f5e395c0f338f42e9a0'
    'c37fafb6c08f91c7dc9352c35c5c96cf1b02057ce5220d9120969548edc8d4f2'
    'e83fd322bcb120aacf239ee5db8702b498cdfc6cd394d6903f57ac0a18ebc1a2'
    '00d242851d54306e4079497f0c1cfba1073743ed11936e5a58b413029c7bfd98'
  )
  adapter = '25f4aed89fc4e1bdbd08e898a982af235f35d94ac65d8843cb7065f730dd77a5'
  previousAdapters = @(
    'b9946f6bb52a1a0e99de7c2bff0ccd24af2b9b0d2903a298f817292f03e16904'
    '12ad806875b54e0e3f37d77f9d9ce66ffb5a77259b52d5af70abfca18e79ace9'
  )
}

function Get-OpenCCAegisubPaths([string]$Path) {
  $automation=Join-Path (Split-Path $Path -Parent) 'automation'
  return [ordered]@{
    backup=$Path+'.opencc-aegisub-original'
    stage=$Path+'.opencc-aegisub-stage'
    adapter=Join-Path $automation 'autoload/opencc.lua'
    adapterStage=Join-Path $automation 'autoload/opencc.lua.opencc-stage'
    settings=Join-Path $automation 'include/opencc_file_host_config.lua'
  }
}

function Get-OpenCCAegisubIdentity([string]$Path,$Record) {
  $Path=[IO.Path]::GetFullPath($Path)
  $pin=$script:OpenCCAegisubPin
  if([IO.Path]::GetFileName($Path) -ine 'aegisub.exe'){return}
  Assert-DirectoryChain (Split-Path $Path -Parent)
  $item=Get-FSItem -LiteralPath $Path -Force
  if($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)){throw 'Expected a regular Aegisub application executable.'}
  $actual=Hash $Path
  if(!$Record){
    $paths=Get-OpenCCAegisubPaths $Path
    foreach($destination in @($paths.adapter,$paths.settings)){
      if(!(Test-FSPath -LiteralPath (Split-Path $destination -Parent) -PathType Container)){return}
    }
  }
  if($Record -and ($Record.path -ine $Path -or $Record.version -cne $pin.version -or
      $Record.hash -cne $pin.original -or $Record.patched -cnotin (@($pin.patched) + $pin.previousPatched) -or
      $Record.adapter -cnotmatch '^[a-f0-9]{64}$' -or $Record.settings -cnotmatch '^[a-f0-9]{64}$' -or
      $Record.status -cnotin @('applying','installed','removing'))){throw 'Aegisub recovery record is invalid.'}
  if($actual -cne $pin.original -and (!$Record -or $actual -cne $Record.patched)){return}
  $updateAvailable=$Record -and $Record.status -eq 'installed' -and $actual -ceq $pin.patched -and
    $Record.adapter -cin $pin.previousAdapters
  if($updateAvailable){
    $adapter=(Get-OpenCCAegisubPaths $Path).adapter
    $updateAvailable=(Test-OpenCCVlcFile $adapter $Record.adapter) -or (Test-OpenCCVlcFile $adapter $pin.adapter)
  }
  return [pscustomobject]@{kind='Aegisub';path=$Path;version=$pin.version;hash=$actual;updateAvailable=[bool]$updateAvailable}
}

function Assert-OpenCCAegisubStopped([string]$Path) {
  foreach($process in @(Get-Process aegisub -ErrorAction SilentlyContinue)){
    if(!$process.Path -or $process.Path -ieq $Path){throw 'Close Aegisub before changing its OpenCC integration.'}
  }
}

function Get-OpenCCAegisubConfig([string]$Launcher) {
  $delimiter='='
  while($Launcher.Contains(']'+$delimiter+']')){$delimiter+='='}
  $line='return { executable = ['+$delimiter+'['+$Launcher+']'+$delimiter+'] }'
  return ,([Text.UTF8Encoding]::new($false).GetBytes($line+"`n"))
}

function Set-OpenCCAegisubRecords($State,[object[]]$Records) {
  Add-Member -InputObject $State -NotePropertyName aegisub -NotePropertyValue $Records -Force
  Save-OpenCCHostTransactions $State
}

function Set-OpenCCAegisubIntegration($State,$Selection,[string]$PackageRoot) {
  $path=$Selection.path
  $directory=(Split-Path $path -Parent).TrimEnd('\')+'\'
  $install=$State.installRoot.TrimEnd('\')+'\'
  if($path.StartsWith($install,[StringComparison]::OrdinalIgnoreCase) -or $install.StartsWith($directory,[StringComparison]::OrdinalIgnoreCase)){
    throw 'Choose a separate OpenCC installation folder.'
  }
  Assert-OpenCCAegisubStopped $path
  $matches=@($State.aegisub | Where-Object path -ieq $path)
  if($matches.Count -gt 1){throw 'Aegisub has duplicate recovery records.'}
  $record=$matches | Select-Object -First 1
  $identity=Get-OpenCCAegisubIdentity $path $record
  if(!$identity -or (!$record -and $identity.hash -cne $Selection.sha256)){throw 'Aegisub changed. Rescan the installed applications.'}
  $paths=Get-OpenCCAegisubPaths $path
  foreach($destination in $paths.Values){Assert-DirectoryChain (Split-Path $destination -Parent)}
  $pin=$script:OpenCCAegisubPin
  $support=Join-Path $PackageRoot 'Support/Aegisub'
  $patch=Join-Path $support 'aegisub.exe'
  $adapter=Join-Path $support 'opencc.lua'
  Assert-OpenCCOwnedHostFile $patch $pin.patched
  Assert-OpenCCOwnedHostFile $adapter $pin.adapter
  if(!(Test-FSPath -LiteralPath $patch -PathType Leaf) -or !(Test-FSPath -LiteralPath $adapter -PathType Leaf)){throw 'Aegisub payload is incomplete.'}
  $ui=Get-OpenCCSharedHostSource $State 'ui/OpenCC.exe'
  $settings=Get-OpenCCAegisubConfig $ui.path
  $settingsHash=Hash-Bytes $settings
  if(!$record){
    foreach($destination in $paths.Values){
      if(Test-FSPath -LiteralPath $destination){throw "Preserve existing Aegisub file: $destination"}
    }
    $record=[pscustomobject]@{
      kind='Aegisub';path=$path;version=$pin.version;hash=$pin.original;patched=$pin.patched
      adapter=$pin.adapter;settings=$settingsHash;status='applying'
    }
    Set-OpenCCAegisubRecords $State (@($State.aegisub | Where-Object {$_})+@($record))
  }
  $upgradeAdapter=$record.adapter -cin $pin.previousAdapters
  if($record.status -eq 'removing' -or $record.patched -cne $pin.patched -or
      ($record.adapter -cne $pin.adapter -and !$upgradeAdapter) -or $record.settings -cne $settingsHash){
    throw 'Use Uninstall to finish recovering the previous Aegisub integration.'
  }
  $expected=@{backup=$record.hash;stage=$record.patched;adapter=$record.adapter;adapterStage=$pin.adapter;settings=$record.settings}
  if($upgradeAdapter -and (Test-FSPath -LiteralPath $paths.adapter) -and (Hash $paths.adapter) -ceq $pin.adapter){
    $expected.adapter=$pin.adapter
  }
  foreach($key in $paths.Keys){Assert-OpenCCOwnedHostFile $paths[$key] $expected[$key]}
  if(!(Test-FSPath -LiteralPath $paths.backup)){
    if($identity.hash -cne $pin.original){throw 'Aegisub original backup is missing.'}
    Copy-New $path $paths.backup
    Assert-OpenCCOwnedHostFile $paths.backup $pin.original
  }
  if(!(Test-FSPath -LiteralPath $paths.adapter)){
    Copy-New $adapter $paths.adapter
  }elseif($upgradeAdapter -and $expected.adapter -cne $pin.adapter){
    if(!(Test-FSPath -LiteralPath $paths.adapterStage)){Copy-New $adapter $paths.adapterStage}
    Assert-OpenCCOwnedHostFile $paths.adapterStage $pin.adapter
    Assert-OpenCCAegisubStopped $path
    if((Hash $paths.adapter) -cne $record.adapter){throw 'The Aegisub adapter changed before replacement.'}
    Replace-FSFile $paths.adapterStage $paths.adapter $null
  }
  if(!(Test-FSPath -LiteralPath $paths.settings)){Write-NewBytes $paths.settings $settings}
  Assert-OpenCCOwnedHostFile $paths.adapter $pin.adapter
  Assert-OpenCCOwnedHostFile $paths.settings $record.settings
  if($identity.hash -ceq $pin.original){
    if(!(Test-FSPath -LiteralPath $paths.stage)){Copy-New $patch $paths.stage}
    Assert-OpenCCOwnedHostFile $paths.stage $pin.patched
    Assert-OpenCCAegisubStopped $path
    if((Hash $path) -cne $pin.original){throw 'Aegisub changed before replacement.'}
    Replace-FSFile $paths.stage $path $null
  }
  Assert-OpenCCOwnedHostFile $path $pin.patched
  $record.adapter=$pin.adapter
  $record.status='installed'
  Save-OpenCCHostTransactions $State
}

function Remove-OpenCCAegisubIntegration($State,$Record) {
  $path=$Record.path
  Assert-OpenCCAegisubStopped $path
  $identity=Get-OpenCCAegisubIdentity $path $Record
  if(!$identity){throw 'Aegisub changed. Its files and OpenCC recovery record were preserved.'}
  $paths=Get-OpenCCAegisubPaths $path
  $pin=$script:OpenCCAegisubPin
  $expected=@{backup=$Record.hash;stage=$Record.patched;adapter=$Record.adapter;adapterStage=$pin.adapter;settings=$Record.settings}
  if($Record.adapter -cin $pin.previousAdapters -and (Test-FSPath -LiteralPath $paths.adapter) -and (Hash $paths.adapter) -ceq $pin.adapter){
    $expected.adapter=$pin.adapter
  }
  foreach($key in $paths.Keys){
    Assert-DirectoryChain (Split-Path $paths[$key] -Parent)
    Assert-OpenCCOwnedHostFile $paths[$key] $expected[$key]
  }
  $Record.status='removing'
  Save-OpenCCHostTransactions $State
  if($identity.hash -ceq $Record.patched){
    if(!(Test-FSPath -LiteralPath $paths.backup -PathType Leaf)){throw 'Aegisub original backup is missing.'}
    Assert-OpenCCAegisubStopped $path
    if((Hash $path) -cne $Record.patched){throw 'Aegisub changed before restoration.'}
    Replace-FSFile $paths.backup $path $null
    Assert-OpenCCOwnedHostFile $path $Record.hash
  }
  foreach($key in $paths.Keys){
    if(Test-FSPath -LiteralPath $paths[$key]){
      Assert-OpenCCOwnedHostFile $paths[$key] $expected[$key]
      Remove-FSItem -LiteralPath $paths[$key] -Force
    }
  }
  Set-OpenCCAegisubRecords $State @($State.aegisub | Where-Object path -ine $path)
}
