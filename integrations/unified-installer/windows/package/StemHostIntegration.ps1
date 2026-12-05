function Get-OpenCCStemHosts([string]$Root) {
  $assets=Join-Path $Root 'ui/stem-hosts'
  $audacity=Join-Path $env:ProgramW6432 'Audacity/Audacity.exe'
  $audacityPin='e8cea9ca2430c7d510d61dd417bfd2edd9a989704562391289f557b1d6574462'
  $modulePin='20a4fdac7c07762d94089ba97934774859c9d8223aebdb1e28492fa2f5fc3994'
  if((Test-Path -LiteralPath (Join-Path $assets 'OpenCCAudacityReceiver.exe') -PathType Leaf) -and
     (Test-Path -LiteralPath $audacity -PathType Leaf) -and (Hash $audacity) -ceq $audacityPin) {
    $module=Join-Path (Split-Path $audacity) 'modules/mod-opencc-stems.dll'
    $installed=(Test-Path -LiteralPath $module -PathType Leaf) -and (Hash $module) -ceq $modulePin
    if($installed -or !(Test-Path -LiteralPath $module)) {
      @{id='Audacity';name='Audacity';version='3.7.7';status=$(if($installed){'connected'}else{'ready'});
        running=[bool](Get-Process -Name Audacity -ErrorAction SilentlyContinue)}
    }
  }

  $scriptPath=Join-Path $assets 'stemdeck/install-receiver.py'
  if(!(Test-Path -LiteralPath $scriptPath -PathType Leaf)){return}
  $uninstall=@('HKLM:/SOFTWARE/Microsoft/Windows/CurrentVersion/Uninstall/*',
              'HKLM:/SOFTWARE/WOW6432Node/Microsoft/Windows/CurrentVersion/Uninstall/*',
              'HKCU:/SOFTWARE/Microsoft/Windows/CurrentVersion/Uninstall/*')
  $registered=Get-ItemProperty -Path $uninstall -ErrorAction SilentlyContinue |
    Where-Object DisplayName -eq 'StemDeck Ultra' | ForEach-Object InstallLocation
  $default=@(Join-Path $env:LOCALAPPDATA 'StemDeck Ultra')+@(Join-Path $env:ProgramW6432 'StemDeck Ultra')
  $driveRoots=Get-PSDrive -PSProvider FileSystem | Where-Object DisplayRoot -eq $null |
    ForEach-Object {Join-Path $_.Root 'StemDeck Ultra'}
  foreach($directory in @($registered)+$default+@($driveRoots) | Where-Object {$_} | Select-Object -Unique) {
    $launcher=Join-Path $directory 'StemDeck Ultra.exe'
    $python=Join-Path $directory 'python/Scripts/python.exe'
    $pythonBase=Join-Path $directory 'python/base/python.exe'
    $backend=Join-Path $directory 'backend'
    if(!(Test-Path -LiteralPath $launcher -PathType Leaf) -or !(Test-Path -LiteralPath $python -PathType Leaf) -or
       !(Test-Path -LiteralPath $pythonBase -PathType Leaf)){continue}
    if((Hash $launcher) -cnotin @('4964d741d2837dd252cda2f51295bf0f66c9b0bb7fe5486e0d4da4b86cd1831d',
                                 'b147519db313c9a565a185563ccf6b08b952a6aa0ceef0373c5f3fc2ccb5bd9c') -or
       (Hash $python) -cne '2204195cec25879507d958a8b6949add67091244b8b4da9cf3672f993548fa49' -or
       (Hash $pythonBase) -cne '372c2eae555b344520bf147be0096e009069aeca4e7f78d6aecea6d53158056a'){continue}
    $line=& $python -I -B $scriptPath status $backend 2>$null
    if($LASTEXITCODE -ne 0){continue}
    try{$report=$line|ConvertFrom-Json -ErrorAction Stop}catch{continue}
    if($report.host -cne 'StemDeck' -or $report.status -cnotin @('ready','connected')){continue}
    @{id='StemDeck';name='StemDeck Ultra';version='';status=$report.status;
      running=[bool](Get-Process -Name 'StemDeck Ultra' -ErrorAction SilentlyContinue);python=$python;backend=$backend}
    break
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
    $null=& $target.python -I -B (Join-Path $assets 'stemdeck/install-receiver.py') install $target.backend
    if($LASTEXITCODE -ne 0){return $LASTEXITCODE}
  }
  $updated=Get-OpenCCStemHosts $Root | Where-Object id -ceq $Kind | Select-Object -First 1
  if($updated.status -ceq 'connected'){return 0}
  return 1
}
