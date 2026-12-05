param(
  [Parameter(Mandatory)][string]$Root,
  [Parameter(Mandatory)][string]$AudacitySha256,
  [Parameter(Mandatory)][string]$ModuleSha256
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
  if(((Get-Item -LiteralPath $exe -Force).Attributes -band $link) -or
      (Get-ReceiverFileSha256 $exe) -ne $AudacitySha256){exit 14}
  if((Test-Path -LiteralPath $module) -and
      (((Get-Item -LiteralPath $module -Force).Attributes -band $link) -or
       (Get-ReceiverFileSha256 $module) -ne $ModuleSha256)){exit 15}
  exit 0
} catch {
  [Console]::Error.WriteLine($_.Exception.Message)
  exit 13
}
