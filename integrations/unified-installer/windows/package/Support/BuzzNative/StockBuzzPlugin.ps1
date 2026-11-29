# OpenCC's two files for the original Buzz 1.4.5 loader.
# The caller supplies the normal installation's verified UI and the official user cache.
function Get-OpenCCStockBuzzRoot {
  $local=$env:LOCALAPPDATA
  if(!$local -or $local -cnotmatch '^[A-Za-z]:[\\/]'){throw 'The current user Buzz cache is unavailable.'}
  Join-Path $local 'Buzz/Buzz/Cache'
}

function Get-OpenCCStockBuzzPaths([string]$CacheRoot){
  $root=[IO.Path]::GetFullPath($CacheRoot)
  $plugins=Join-Path $root 'plugins'
  [pscustomobject]@{cache=$root;plugins=$plugins;directory=(Join-Path $plugins 'org.openstems.opencc')}
}

function Get-OpenCCStockBuzzOwned([string]$CacheRoot,[string]$InstallRoot,[string]$PluginSha){
  $paths=Get-OpenCCStockBuzzPaths $CacheRoot
  if(!(Test-FSPath -LiteralPath $paths.directory)){return}
  Assert-DirectoryChain $paths.directory
  $owner=Join-Path $paths.directory 'opencc-owner.json'
  $item=Get-FSItem -LiteralPath $owner -Force -ErrorAction SilentlyContinue
  if(!$item -or $item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -or $item.Length -gt 8192){
    throw 'Preserve the existing Buzz plugin folder. OpenCC ownership is unavailable.'
  }
  $record=Get-Content -LiteralPath $owner -Raw -Encoding UTF8|ConvertFrom-Json
  $root=[IO.Path]::GetFullPath($InstallRoot)
  if($record.schema -cne 'OpenCC.StockBuzzOwnership/1' -or
     $record.installRoot -ine $root -or $record.pluginSha256 -cne $PluginSha -or
     $record.configSha256 -cnotmatch '^[0-9a-f]{64}$'){
    throw 'Preserve the existing Buzz plugin folder. Its OpenCC ownership differs.'
  }
  foreach($file in @(@{Name='plugin.py';Hash=$record.pluginSha256},@{Name='opencc-install.json';Hash=$record.configSha256})){
    $path=Join-Path $paths.directory $file.Name
    $owned=Get-FSItem -LiteralPath $path -Force -ErrorAction SilentlyContinue
    if($owned -and ($owned.PSIsContainer -or ($owned.Attributes -band [IO.FileAttributes]::ReparsePoint) -or (Hash $path) -cne $file.Hash)){
      throw "Preserve the changed Buzz plugin file: $path"
    }
  }
  [pscustomobject]@{directory=$paths.directory;owner=$owner;record=$record}
}

function Install-OpenCCStockBuzz([string]$CacheRoot,[string]$InstallRoot,[string]$PluginPath,[string]$PluginSha,[string]$UiSha){
  if($PluginSha -cnotmatch '^[0-9a-f]{64}$' -or $UiSha -cnotmatch '^[0-9a-f]{64}$' -or (Hash $PluginPath) -cne $PluginSha){
    throw 'The OpenCC Buzz package input failed verification.'
  }
  $root=[IO.Path]::GetFullPath($InstallRoot)
  $ui=Join-Path $root 'ui/OpenCC.exe'
  Assert-DirectoryChain (Split-Path $ui -Parent)
  $uiItem=Get-FSItem -LiteralPath $ui -Force
  if($uiItem.PSIsContainer -or ($uiItem.Attributes -band [IO.FileAttributes]::ReparsePoint) -or (Hash $ui) -cne $UiSha){
    throw 'The installed OpenCC window is incompatible with the Buzz plugin.'
  }
  $utf8=[Text.UTF8Encoding]::new($false)
  $config=$utf8.GetBytes(([ordered]@{schema='OpenCC.StockBuzzPluginInstall/1';binary=$ui;sha256=$UiSha}|ConvertTo-Json -Compress))
  $configurationHash=Hash-Bytes $config
  $paths=Get-OpenCCStockBuzzPaths $CacheRoot
  $prior=Get-OpenCCStockBuzzOwned $CacheRoot $root $PluginSha
  if($prior){
    if($prior.record.configSha256 -cne $configurationHash -or
       !(Test-FSPath -LiteralPath (Join-Path $prior.directory 'plugin.py') -PathType Leaf) -or
       !(Test-FSPath -LiteralPath (Join-Path $prior.directory 'opencc-install.json') -PathType Leaf)){
      throw 'The installed Buzz plugin is incomplete. Restore it with the matching package.'
    }
    return 'already-installed'
  }
  $parent=$paths.plugins
  while(!(Test-FSPath -LiteralPath $parent)){ $parent=Split-Path $parent -Parent }
  Assert-DirectoryChain $parent
  New-FSDirectory $paths.plugins | Out-Null
  Assert-DirectoryChain $paths.plugins

  # Publish with a same-volume rename, even when the OpenCC installation was placed on another drive.
  $stage=Join-Path $paths.cache ('.opencc-stock-buzz-'+[Guid]::NewGuid().ToString('N'))
  New-FSDirectory $stage|Out-Null
  Assert-DirectoryChain $stage
  try{
    Copy-New $PluginPath (Join-Path $stage 'plugin.py')
    Write-NewBytes (Join-Path $stage 'opencc-install.json') $config
    $ownership=[ordered]@{schema='OpenCC.StockBuzzOwnership/1';installRoot=$root;pluginSha256=$PluginSha;configSha256=$configurationHash}
    Write-NewBytes (Join-Path $stage 'opencc-owner.json') ($utf8.GetBytes(($ownership|ConvertTo-Json -Compress)))
    if((Hash (Join-Path $stage 'plugin.py')) -cne $PluginSha -or (Hash (Join-Path $stage 'opencc-install.json')) -cne $configurationHash){
      throw 'The staged Buzz plugin changed.'
    }
    [IO.Directory]::Move((Io-Path $stage),(Io-Path $paths.directory))
    return 'installed'
  }finally{
    if(Test-FSPath -LiteralPath $stage){
      Assert-DirectoryChain $stage
      foreach($name in @('plugin.py','opencc-install.json','opencc-owner.json')){
        $file=Join-Path $stage $name
        if(Test-FSPath -LiteralPath $file -PathType Leaf){Remove-FSItem -LiteralPath $file -Force}
      }
      if(@(Get-FSChildren -LiteralPath $stage -Force).Count -eq 0){Remove-FSItem -LiteralPath $stage -Force}
    }
  }
}

function Remove-OpenCCStockBuzz([string]$CacheRoot,[string]$InstallRoot,[string]$PluginSha){
  $owned=Get-OpenCCStockBuzzOwned $CacheRoot $InstallRoot $PluginSha
  if(!$owned){return 'not-installed'}
  # Remove the loader entry first. Generated Python caches and all unrelated files are preserved.
  foreach($name in @('plugin.py','opencc-install.json','opencc-owner.json')){
    $file=Join-Path $owned.directory $name
    if(Test-FSPath -LiteralPath $file -PathType Leaf){Remove-FSItem -LiteralPath $file -Force}
  }
  $cache=Join-Path $owned.directory '__pycache__'
  $generated=Get-FSItem -LiteralPath $cache -Force -ErrorAction SilentlyContinue
  if($generated -and $generated.PSIsContainer -and !($generated.Attributes -band [IO.FileAttributes]::ReparsePoint)){
    $children=@(Get-FSChildren -LiteralPath $cache -Force)
    $unknown=@($children|Where-Object {$_.PSIsContainer -or ($_.Attributes -band [IO.FileAttributes]::ReparsePoint) -or $_.Name -cnotmatch '^plugin\.cpython-[0-9]+(?:\.opt-[0-9]+)?\.pyc$'})
    if(!$unknown.Count){
      foreach($child in $children){Remove-FSItem -LiteralPath $child.FullName -Force}
      Remove-FSItem -LiteralPath $cache -Force
    }
  }

  if(@(Get-FSChildren -LiteralPath $owned.directory -Force).Count -eq 0){
    Remove-FSItem -LiteralPath $owned.directory -Force
  }
  'restored'
}


