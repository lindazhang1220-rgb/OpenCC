# Transaction glue for the stock Buzz 1.4.5 toolbar. The portable bridge remains
# the existing route for the earlier supported versions.
$stockModule=Join-Path $PSScriptRoot 'Support/BuzzNative/StockBuzzPlugin.ps1'
if((Hash $stockModule) -cne '140b6b72f7bc7224532c1e743901e7d578d6349babaa430eb943ab779f51bf73'){throw 'The packaged Buzz transaction module failed verification.'}
. $stockModule

$script:OpenCCStockBuzzPluginSha='e333f77d0b0499c1d03e0683b83e109e47590a5609886c0c7ac325ce2fdb7068'
$script:OpenCCStockBuzzUiSha='28fe542e079e888ebf5f632f51fe5785ac2ba7be7da17b6135f758b514e34dee'

function Assert-OpenCCStockBuzzIdle([string]$Root){
  foreach($process in @(Get-Process -Name 'Buzz','OpenCC' -ErrorAction SilentlyContinue)){
    if($script:OpenCCConnectingFromSettings -and $process.Path -ieq (Join-Path $Root 'ui/OpenCC.exe')){continue}
    if(!$process.Path -or $process.ProcessName -ieq 'Buzz' -or
       $process.Path.StartsWith($Root.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase)){
      throw 'Save your work and close Buzz and OpenCC before changing this connection.'
    }
  }
}

function Get-OpenCCStockBuzzAsset([string]$PackageRoot){
  $source=Join-Path $PackageRoot 'Support/BuzzNative/plugin.py'
  if((Hash $source) -cne $script:OpenCCStockBuzzPluginSha){throw 'The packaged Buzz plugin failed verification.'}
  $source
}

function New-OpenCCStockBuzzEntry($Selection,[string]$Root,[string]$PackageRoot){
  if($Selection.version -cne '1.4.5' -or (Get-OpenCCFileIdentity $Selection.path) -cne $Selection.identity){
    throw 'The installed Buzz executable changed. Click Rescan.'
  }
  Assert-OpenCCStockBuzzIdle $Root
  [void](Get-OpenCCStockBuzzAsset $PackageRoot)
  $cache=Get-OpenCCStockBuzzRoot
  $pluginPath=(Get-OpenCCStockBuzzPaths $cache).directory
  $prefix=$Root.TrimEnd('\')+'\'
  if($pluginPath.StartsWith($prefix,[StringComparison]::OrdinalIgnoreCase) -or
     $prefix.StartsWith($pluginPath.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase)){
    throw 'Choose an OpenCC location separate from the Buzz plugin cache.'
  }
  [void](Get-OpenCCStockBuzzOwned $cache $Root $script:OpenCCStockBuzzPluginSha)
  [pscustomobject]@{schema='OpenCC.StockBuzzActivation/1';version='1.4.5';status='pending';
    path=$Selection.path;identity=$Selection.identity;cache=$cache;pluginSha256=$script:OpenCCStockBuzzPluginSha;
    uiSha256=$script:OpenCCStockBuzzUiSha}
}

function Confirm-OpenCCStockBuzzEntry($State){
  $entry=$State.stockBuzz
  if(!$entry){return}
  if($entry.schema -cne 'OpenCC.StockBuzzActivation/1' -or $entry.version -cne '1.4.5' -or
     $entry.status -notin @('pending','committed') -or
     $entry.cache -ine (Get-OpenCCStockBuzzRoot) -or
     $entry.pluginSha256 -cnotin @($script:OpenCCStockBuzzPluginSha,'f8a20a23dfe96c10835306e8e5ea0594c34db5cfa94f5d777c390590c801e86a','376bee4e2222354e7f83dcb68efb21e64549d77828861efedda03e66cf2adc5e','14144a843197f32c81c454c250305b797700ceaead6fedd21b5f04d37517394f') -or
     $entry.uiSha256 -cnotin @($script:OpenCCStockBuzzUiSha,'4f911d334d4e8b8fbec39e112f23f5636ba74ccb492872a6e2006f65528a64e4','4405f55b782d2665dc0e25cad62f3a89fe0f2c98001f37993a4443dce95663b5','4cc9d55a368c0a315d99fb55d87ed541c91ba36868041868a4adda0d98335442','dae87c0a074d2944a62c08a78aff2e51b809eec3ca565cef8e4bcc0def890cc5','caf457923f607508d52a69bb7828f5f0d9d70865f286c736eb3a44271bace2ae','6beadca28477d1d7dd1ed920fb90e78a8bf1eb1d6b476ad95c4ea3fffe7e08d6')){
    throw 'The OpenCC Buzz record does not belong to this user and release.'
  }
  Assert-OpenCCStockBuzzIdle $State.installRoot
  [void](Get-OpenCCStockBuzzOwned $entry.cache $State.installRoot $entry.pluginSha256)
}

function Complete-OpenCCStockBuzzEntry($State,[string]$PackageRoot,[switch]$Repair){
  if(!$State.stockBuzz -or (!$Repair -and $State.stockBuzz.status -eq 'committed')){return}
  Confirm-OpenCCStockBuzzEntry $State
  $entry=$State.stockBuzz
  if((Get-OpenCCFileIdentity $entry.path) -cne $entry.identity){
    throw 'The original Buzz application changed. Restore this connection before installing it again.'
  }
  $installed=Get-OpenCCSharedHostSource $State 'ui/OpenCC.exe'
  if($installed.sha256 -cne $entry.uiSha256){throw 'Use this OpenCC release to add the Buzz toolbar.'}
  $source=Get-OpenCCStockBuzzAsset $PackageRoot
  try {
    [void](Install-OpenCCStockBuzz $entry.cache $State.installRoot $source $entry.pluginSha256 $entry.uiSha256)
  } catch {
    throw "Buzz toolbar setup needs attention. Use Repair or Uninstall. $($_.Exception.Message)"
  }
  if($entry.status -ne 'committed'){
    $entry.status='committed'
    Save-OpenCCHostTransactions $State
  }
}

function Restore-OpenCCStockBuzzEntry($State){
  if(!$State.stockBuzz){return}
  Confirm-OpenCCStockBuzzEntry $State
  [void](Remove-OpenCCStockBuzz $State.stockBuzz.cache $State.installRoot $State.stockBuzz.pluginSha256)
}

