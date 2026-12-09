param(
  [Parameter(Mandatory)][string]$Root,
  [Parameter(Mandatory)][string]$AudacitySha256,
  [Parameter(Mandatory)][string]$ModuleSha256,
  [Parameter(Mandatory)][string]$NewModule
)
$ErrorActionPreference='Stop'
function Get-ReceiverFileSha256([string]$Path) {
  $hasher=[Security.Cryptography.SHA256]::Create()
  try {
    $stream=[IO.File]::OpenRead($Path)
    try {return ([BitConverter]::ToString($hasher.ComputeHash($stream))).Replace('-','')}
    finally {$stream.Dispose()}
  } finally {$hasher.Dispose()}
}
try {
  if(Get-Process -Name Audacity -ErrorAction SilentlyContinue){exit 73}
  $exe=Join-Path $Root 'Audacity.exe'
  $module=Join-Path $Root 'modules/mod-opencc-stems.dll'
  $link=[IO.FileAttributes]::ReparsePoint
  $approvedHosts=@($AudacitySha256,'300a173a11ebed0d5786e5d5ed984bd812e6e9b944c58c9ae97233e52dbed33f')
  if(((Get-Item -LiteralPath $exe -Force).Attributes -band $link) -or
      (Get-ReceiverFileSha256 $exe) -notin $approvedHosts){exit 14}
  $present=Test-Path -LiteralPath $module
  if($present){
    $current=Get-ReceiverFileSha256 $module
    if(((Get-Item -LiteralPath $module -Force).Attributes -band $link) -or
        $current -notin @($ModuleSha256,'20a4fdac7c07762d94089ba97934774859c9d8223aebdb1e28492fa2f5fc3994')){exit 15}
  }
  if((Get-ReceiverFileSha256 $NewModule) -ne $ModuleSha256){exit 16}
  if($current -eq $ModuleSha256){exit 0}
  $folder=Split-Path $module -Parent
  $stage=Join-Path $folder ('.opencc-stems-'+[Guid]::NewGuid().ToString('N')+'.tmp')
  try{
    [IO.File]::Copy($NewModule,$stage)
    if((Get-ReceiverFileSha256 $stage) -ne $ModuleSha256){exit 16}
    if(Get-Process -Name Audacity -ErrorAction SilentlyContinue){exit 73}
    if($present){
      if((Get-ReceiverFileSha256 $module) -ne $current){exit 15}
      [IO.File]::Replace($stage,$module,[NullString]::Value)
    }else{
      [IO.File]::Move($stage,$module)
    }
    if((Get-ReceiverFileSha256 $module) -ne $ModuleSha256){exit 16}
  }finally{
    [IO.File]::Delete($stage)
  }
  exit 0
} catch {
  [Console]::Error.WriteLine($_.Exception.Message)
  exit 13
}
