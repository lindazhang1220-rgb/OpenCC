function Test-OpenCCStemHostCore($State,[string]$Root) {
  if(!$State -or $State.status -cnotin @('installed','partial')){return $false}
  if($State.status -ceq 'installed'){return $true}
  $files=@('ui/OpenCC.exe','ui/stem-separation/runtime.json','StemHostIntegration.ps1',
           'ui/stem-hosts/OpenCCAudacityReceiver.exe','ui/stem-hosts/stemdeck/install-receiver.py',
           'ui/stem-hosts/stemdeck/desktop-profiles.json','ui/stem-hosts/stemdeck/windows-release.json',
           'ui/stem-hosts/stemdeck/prepare-source.py',
           'ui/stem-hosts/stemdeck/opencc-stems.js','ui/stem-hosts/stemdeck/opencc_stems.py')
  foreach($relative in $files){
    $path=Join-Path $Root $relative
    $records=@($State.files | Where-Object path -ieq $path)
    if($records.Count -ne 1 -or !(Test-Path -LiteralPath $path -PathType Leaf) -or
       (Hash $path) -cne $records[0].sha256){return $false}
  }
  return $true
}

function Get-OpenCCStemHosts([string]$Root,[string]$SetupAssets) {
  $assets=if($SetupAssets){$SetupAssets}else{Join-Path $Root 'ui/stem-hosts'}
  $audacity=Join-Path $env:ProgramW6432 'Audacity/Audacity.exe'
  $audacityVersions=@{
    'e8cea9ca2430c7d510d61dd417bfd2edd9a989704562391289f557b1d6574462'='3.7.7'
    '300a173a11ebed0d5786e5d5ed984bd812e6e9b944c58c9ae97233e52dbed33f'='3.7.9'
  }
  $modulePin='0ec05c5e7eb2b58fd9c78d4fd99d774ac01b6dcaa0dcfa4c10b56cc2fde91b23'
  $previousModulePin='20a4fdac7c07762d94089ba97934774859c9d8223aebdb1e28492fa2f5fc3994'
  $audacityVersion=if((Test-Path -LiteralPath $audacity -PathType Leaf) -and
     ($SetupAssets -or (Test-Path -LiteralPath (Join-Path $assets 'OpenCCAudacityReceiver.exe') -PathType Leaf))) {
    $audacityVersions[(Hash $audacity)]
  }
  if($audacityVersion) {
    $module=Join-Path (Split-Path $audacity) 'modules/mod-opencc-stems.dll'
    $installed=(Test-Path -LiteralPath $module -PathType Leaf) -and (Hash $module) -ceq $modulePin
    if($installed -or !(Test-Path -LiteralPath $module) -or (Hash $module) -ceq $previousModulePin) {
      @{id='Audacity';name='Audacity';version=$audacityVersion;status=$(if($installed){'connected'}else{'ready'});
        running=[bool](Get-Process -Name Audacity -ErrorAction SilentlyContinue)}
    }
  }

  $scriptPath=Join-Path $assets 'stemdeck/install-receiver.py'
  $identity=Join-Path $assets 'stemdeck/windows-release.json'
  if(!(Test-Path -LiteralPath $scriptPath -PathType Leaf) -or !(Test-Path -LiteralPath $identity -PathType Leaf)){return}
  $release=Get-Content -LiteralPath $identity -Encoding UTF8 -Raw | ConvertFrom-Json
  if($release.version -cne '0.21.0'){return}
  $releases=@($release)
  if($release.PSObject.Properties['additional']){
    $releases+=@($release.additional | Where-Object version -ceq '0.22.4')
  }
  $uninstall=@('HKLM:/SOFTWARE/Microsoft/Windows/CurrentVersion/Uninstall/*',
              'HKLM:/SOFTWARE/WOW6432Node/Microsoft/Windows/CurrentVersion/Uninstall/*',
              'HKCU:/SOFTWARE/Microsoft/Windows/CurrentVersion/Uninstall/*')
  $registered=Get-ItemProperty -Path $uninstall -ErrorAction SilentlyContinue |
    Where-Object DisplayName -eq 'StemDeck' | ForEach-Object InstallLocation
  $default=@(Join-Path $env:LOCALAPPDATA 'Programs/StemDeck')+@(Join-Path $env:ProgramW6432 'StemDeck')
  $downloads=(Get-ItemProperty -LiteralPath 'HKCU:/Software/Microsoft/Windows/CurrentVersion/Explorer/User Shell Folders' -ErrorAction SilentlyContinue).'{374DE290-123F-4565-9164-39C4925E467B}'
  if(!$downloads){$downloads=Join-Path $env:USERPROFILE 'Downloads'}
  $userRoots=@([Environment]::ExpandEnvironmentVariables($downloads),[Environment]::GetFolderPath('DesktopDirectory'))
  foreach($parent in $userRoots | Where-Object {$_} | Select-Object -Unique){
    $default+=Join-Path $parent 'StemDeck-Windows-x64'
    $default+=Join-Path $parent 'StemDeck-Windows-x64.NVIDIA'
    $default+=Join-Path $parent 'StemDeck'
  }
  $driveRoots=Get-PSDrive -PSProvider FileSystem | Where-Object DisplayRoot -eq $null |
    ForEach-Object {Join-Path $_.Root 'StemDeck'}
  $running=@(Get-Process -Name StemDeck -ErrorAction SilentlyContinue)
  $openDirectories=@($running|ForEach-Object {if($_.Path){Split-Path $_.Path -Parent}})
  $targets=@(foreach($directory in @($registered)+$default+@($driveRoots)+$openDirectories |
      Where-Object {$_} | Group-Object | ForEach-Object Name) {
    $launcher=Join-Path $directory 'StemDeck.exe'
    $python=Join-Path $directory 'python/Scripts/python.exe'
    $pythonBase=Join-Path $directory 'python/base/python.exe'
    $backend=Join-Path $directory 'backend'
    if(!(Test-Path -LiteralPath $launcher -PathType Leaf) -or !(Test-Path -LiteralPath $python -PathType Leaf) -or
       !(Test-Path -LiteralPath $pythonBase -PathType Leaf)){continue}
    $launcherSha=Hash $launcher
    $matching=@($releases | Where-Object {
      $launcherSha -ceq $_.launcherSha256 -or
        ($_.PSObject.Properties['nvidiaLauncherSha256'] -and $launcherSha -ceq $_.nvidiaLauncherSha256)
    })
    if($matching.Count -ne 1 -or (Hash $python) -cne $matching[0].pythonSha256 -or
       (Hash $pythonBase) -cne $matching[0].pythonBaseSha256){continue}
    # The bundled venv is relocated by StemDeck at launch. The receiver uses the pinned base Python.
    try { $line=& $pythonBase -I -B $scriptPath status $backend 2>$null } catch { continue }
    if($LASTEXITCODE -ne 0){continue}
    try{$report=$line|ConvertFrom-Json -ErrorAction Stop}catch{continue}
    if($report.host -cne 'StemDeck' -or $report.status -cnotin @('ready','connected') -or
       $report.profile -cne ("github-v"+$matching[0].version)){continue}
    @{status=$report.status;python=$pythonBase;backend=$backend;version=$matching[0].version}
  })
  if($targets.Count){
    $ready=@($targets|Where-Object status -ceq 'ready')
    $versions=($targets | ForEach-Object version | Sort-Object -Unique) -join ', '
    @{id='StemDeck';name='StemDeck';version=$versions;status=$(if($ready.Count){'ready'}else{'connected'});
      running=[bool]$running.Count;targets=$targets}
  }
}

function Connect-OpenCCStemHost([string]$Root,[string]$Kind) {
  $target=Get-OpenCCStemHosts $Root | Where-Object id -ceq $Kind | Select-Object -First 1
  if(!$target){return 1}
  if($target.status -ceq 'connected'){return 0}
  if($target.running){return 73}
  $assets=Join-Path $Root 'ui/stem-hosts'
  if($Kind -ceq 'Audacity'){
    try {
      $result=Start-Process -FilePath (Join-Path $assets 'OpenCCAudacityReceiver.exe') -Verb RunAs -Wait -PassThru
      if($result.ExitCode -ne 0){return $result.ExitCode}
    } catch {return 1}
  } else {
    $script=Join-Path $assets 'stemdeck/install-receiver.py'
    foreach($receiver in @($target.targets|Where-Object status -ceq 'ready')){
      $null=& $receiver.python -I -B $script install $receiver.backend
      if($LASTEXITCODE -ne 0){return $LASTEXITCODE}
    }
  }
  $updated=Get-OpenCCStemHosts $Root | Where-Object id -ceq $Kind | Select-Object -First 1
  if($updated.status -ceq 'connected'){return 0}
  return 1
}
