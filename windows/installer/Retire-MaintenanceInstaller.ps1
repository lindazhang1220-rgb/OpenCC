param(
  [Parameter(Mandatory)][int]$SetupPid,
  [Parameter(Mandatory)][string]$SetupPath,
  [Parameter(Mandatory)][ValidateSet(0,1)][int]$WasRegistered
)
$ErrorActionPreference='Stop'
. "$PSScriptRoot/Initialize-WindowsPowerShell.ps1"
. "$PSScriptRoot/Common.ps1"

$cached=[IO.Path]::GetFullPath((Join-Path $env:LOCALAPPDATA 'OpenCC/Installer/OpenCCPluginSetup.exe'))
if(!(Test-FSPath -LiteralPath $cached -PathType Leaf)){return}
$folder=Split-Path $cached -Parent
Assert-DirectoryChain $folder
$file=Get-FSItem -LiteralPath $cached -Force
if($file.Attributes -band [IO.FileAttributes]::ReparsePoint){return}
$setup=[Diagnostics.Process]::GetProcessById($SetupPid)
try {
  if($setup.MainModule.FileName -ine $SetupPath){return}
  $cachedHash=Hash $cached
  $releasedR29='88bfe4a19d7f7f7e6a44b0ec60713b621ff1af241ce63e2e7289f6e5e3a25da0'
  if($cachedHash -ne (Hash $SetupPath) -and (!$WasRegistered -or $cachedHash -ne $releasedR29)){return}
  $binding=[ordered]@{cache=$cached;sha=$cachedHash;creation=$file.CreationTimeUtc.Ticks;modified=$file.LastWriteTimeUtc.Ticks;
    parent=$SetupPid;parentStart=$setup.StartTime.ToUniversalTime().Ticks}
}finally{$setup.Dispose()}

# Ordinary release media can remove the verified cached copy now. The same
# worker waits for the wizard's PID only when that copy supplied the current UI.
$binding.wait=[string]::Equals($cached,$SetupPath,[StringComparison]::OrdinalIgnoreCase)
$data=[Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes(($binding|ConvertTo-Json -Compress)))
$worker=@'
$ErrorActionPreference='Stop'
$data=ConvertFrom-Json ([Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('__BINDING__')))
if($data.wait){
  try {
    $wizard=[Diagnostics.Process]::GetProcessById($data.parent)
    try{if($wizard.StartTime.ToUniversalTime().Ticks -eq $data.parentStart){$wizard.WaitForExit()}}
    finally{$wizard.Dispose()}
  }catch [ArgumentException]{}
}
for($attempt=0;$attempt -lt 40;$attempt++){
  if(Test-Path -LiteralPath 'HKCU:\Software\OpenCC\Plugin'){break}
  if(!(Test-Path -LiteralPath $data.cache -PathType Leaf)){break}
  $item=Get-Item -LiteralPath $data.cache -Force
  if($item.Attributes -band [IO.FileAttributes]::ReparsePoint){break}
  if($item.CreationTimeUtc.Ticks -ne $data.creation -or $item.LastWriteTimeUtc.Ticks -ne $data.modified){break}
  $ancestor=$item.Directory
  while($ancestor -and !($ancestor.Attributes -band [IO.FileAttributes]::ReparsePoint)){$ancestor=$ancestor.Parent}
  if($ancestor -or (Get-FileHash -LiteralPath $data.cache).Hash -ine $data.sha){break}
  try{
    [IO.File]::Delete($data.cache)
    if(![IO.Directory]::EnumerateFileSystemEntries([IO.Path]::GetDirectoryName($data.cache)).GetEnumerator().MoveNext()){
      try{[IO.Directory]::Delete([IO.Path]::GetDirectoryName($data.cache),$false)}catch{}
    }
    break
  }catch [IO.IOException]{Start-Sleep -Milliseconds 100}
}
'@
$code=$worker.Replace('__BINDING__',$data)
if(!$binding.wait){
  & ([scriptblock]::Create($code))
  return
}
$start=[Diagnostics.ProcessStartInfo]::new()
$start.FileName=Join-Path $PSHOME 'powershell.exe'
$start.UseShellExecute=$false
$start.CreateNoWindow=$true
$start.RedirectStandardInput=$true
$start.RedirectStandardOutput=$true
$start.RedirectStandardError=$true
$start.Arguments='-NoProfile -NonInteractive -EncodedCommand '+[Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($code))
$cleanup=[Diagnostics.Process]::Start($start)
if($cleanup){$cleanup.Dispose()}
