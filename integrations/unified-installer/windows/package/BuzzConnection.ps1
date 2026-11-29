function Test-OpenCCBuzzSupportedVersion([string]$Version){
  return $Version -cin @('1.4.3','1.4.4','1.4.5')
}

function Get-OpenCCBuzzInstallations {
  param([switch]$IncludeUnsupported)
  $known=@{}
  function Add-Buzz([string]$HostDirectory,[string]$RegisteredVersion){
    if(!$HostDirectory){return}
    $file=[IO.Path]::GetFullPath((Join-Path $HostDirectory 'Buzz.exe'))
    if($known.ContainsKey($file) -or !(Test-OpenCCInstalledPath $file) -or !(Test-FSPath -LiteralPath $file -PathType Leaf)){return}
    Assert-DirectoryChain (Split-Path $file -Parent)
    $entry=Get-FSItem -LiteralPath $file -Force
    if($entry.PSIsContainer -or ($entry.Attributes -band [IO.FileAttributes]::ReparsePoint)){return}
    $info=$entry.VersionInfo
    $version=if($info.ProductVersion -match '^([0-9]+\.[0-9]+\.[0-9]+)(?:\.0)?$'){$Matches[1]}elseif($RegisteredVersion -match '^([0-9]+\.[0-9]+\.[0-9]+)(?:\.0)?$'){$Matches[1]}
    if($info.ProductName -notmatch '^\s*Buzz\b' -and !$RegisteredVersion){return}
    $compatible=Test-OpenCCBuzzSupportedVersion $version
    if(!$compatible -and !$IncludeUnsupported){return}
    if(!$version){$version='unknown version'}
    $known[$file]=[pscustomobject]@{path=$file;version=$version;identity=(Get-OpenCCFileIdentity $file);compatible=$compatible}
  }
  foreach($key in @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*')){
    foreach($entry in @(Get-ItemProperty $key -ErrorAction SilentlyContinue)){
      if($entry.DisplayName -notmatch '^Buzz(?:\s+version)?(?:\s+v?[0-9.]+)?$'){continue}
      try{
        if($entry.InstallLocation){Add-Buzz (Normalize-InstallLocation $entry.InstallLocation) $entry.DisplayVersion}
        if($entry.DisplayIcon -match '^\s*"?([A-Za-z]:[^"]+[\\/]Buzz\.exe)"?(?:,\s*\d+)?\s*$'){Add-Buzz (Split-Path $Matches[1] -Parent) $entry.DisplayVersion}
      }catch{}
    }
  }
  foreach($root in @($env:ProgramFiles,[Environment]::GetEnvironmentVariable('ProgramFiles(x86)'),(Join-Path $env:LOCALAPPDATA 'Programs'))){
    if($root){try{Add-Buzz (Join-Path $root 'Buzz') ''}catch{}}
  }
  return @($known.Values|Sort-Object path)
}

function Resolve-OpenCCBuzzSelection([string]$DiscoveryFile,[string]$InstallRoot,[switch]$AllowMissing){
  $displayed=Get-Content -LiteralPath $DiscoveryFile -Raw -Encoding UTF8|ConvertFrom-Json
  if($displayed.schema -ne 'OpenCC.InstallerApplicationDiscovery/2' -or $displayed.installRoot -ine $InstallRoot){throw 'The application list is stale. Return and click Rescan.'}
  $confirmed=@(Get-OpenCCBuzzInstallations)
  foreach($row in @($displayed.buzz)){
    if(!$row){continue}
    $matching=@($confirmed|Where-Object {$_.path -ieq $row.path -and $_.version -ceq $row.version -and $_.identity -ceq $row.identity})
    if($matching.Count -eq 1){return $matching[0]}
  }
  if($AllowMissing){return}
  throw 'Install Buzz separately or click Rescan if you have already installed it.'
}

function Get-OpenCCBuzzBridge([string]$PackageRoot){
  $directory=Join-Path $PackageRoot 'Support/BuzzConnection'
  $asset=Join-Path $directory 'OpenCC.BuzzBridge.exe'
  $binding=Get-Content -LiteralPath (Join-Path $directory 'BRIDGE.json') -Raw -Encoding UTF8|ConvertFrom-Json
  if($binding.schema -cne 'OpenCC.BuzzBridgeAsset/1' -or $binding.sha256 -cnotmatch '^[a-f0-9]{64}$' -or
     (Get-FSItem -LiteralPath $asset).Length -ne $binding.bytes -or (Hash $asset) -cne $binding.sha256){
    throw 'The OpenCC local bridge did not match the installer.'
  }
  return @{path=$asset;sha256=$binding.sha256}
}

function New-OpenCCBuzzSettings($Runtime){
  $tokens=New-Object byte[] 32
  $rng=[Security.Cryptography.RandomNumberGenerator]::Create()
  try{$rng.GetBytes($tokens)}finally{$rng.Dispose()}
  $listener=[Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback,0)
  try{$listener.Start();$port=$listener.LocalEndpoint.Port}finally{$listener.Stop()}
  return [ordered]@{schema='OpenCC.BuzzLoopback/1';port=$port;accessToken=([BitConverter]::ToString($tokens).Replace('-','').ToLowerInvariant());
    runner=$Runtime.taskHostExecutable;runnerSha256=(Hash $Runtime.taskHostExecutable);worker=$Runtime.workerExecutable;workerSha256=(Hash $Runtime.workerExecutable);
    resourceDirectory=$Runtime.resourceDirectory;catalogueSha256=(Hash (Join-Path $Runtime.resourceDirectory 'distribution.json'));
    cacheDirectory=$Runtime.cacheDirectory;modelId='large-v3-turbo';backend='cpu';device=0;sourceLanguage='auto';translationModelId='hy1.8b'}
}

