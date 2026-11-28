$ErrorActionPreference='Stop'
function Hash([string]$Path) { (Get-FileHash -LiteralPath (Io-Path $Path) -Algorithm SHA256).Hash.ToLowerInvariant() }
function Get-SeIdentity([string]$Original) {
  $versions=@{
    '6fa4d069d1ff47e23fd7f922ff29f7607237dd439253a8227aeab3a29cb0d176'=@{version='5.5.0-beta14';patched='0aa393fd610c631fd1eb8468886ce7c862f84d809752de96246753627fa10a3c'}
    '2f739dbd0709ef2a575931d7b0231249b7a64125743f5882c67225969828d4f4'=@{version='5.5.0-beta14';patched='860a764c14ff3a7e5acc6a5b10221bcad32bfc398515cc970f83518d16d8b66f'}
    '995a851735697049e5f7bba5dc62476ca6041850352ce9d348f6047d878251b8'=@{version='5.1.0';patched='07219646656481fc10c1d29d96ded359748443c744fe112857305f5e7948d823'}
    '02a3b06e8c2e603bff8d5a2be4dc1f91faa3ea24b4ff49bc952892f9392256ab'=@{version='5.2.0';patched='a66eb28572dc140d173f507cd4d8228a070cf404c61b061c9bac01d6c5bda1ba'}
    '8ab5325de34cabcd2e1d451f22cfc60bcbf9c0cc494744f9a2c697c4ac08f21a'=@{version='5.3.0';patched='d14e7648ce5c0740d5e3d69791bbeda8ffce0da93be1915e5c8dfae37e03e34b'}
    'da0173668ad34201d003ee5b9c2423eea06c38e2c00b074ea1a77c479e44dd4e'=@{version='5.4.0';patched='6c59f098bf95837eadbe71eb2920bca112a51cf61988610ef609bf31ac5dce9e';legacyPatched='0fedcbf191bab0ac0070d82d17c8b8e709cac72383c2f8b426332ec8745f800b'}
    'e70697135b57c0a55cbd43b93cc5bbee746cd626ced80e1d969ca4a90567f82b'=@{version='5.4.0';patched='34d61f3c1088c72722e66a811b0f7dd78c8d493221cf2b0573056eec389a24f9'}
  }
  if(!$versions.ContainsKey($Original)){throw 'Unsupported SE original identity.'}
  return $versions[$Original]
}
function Test-SePatchIdentity($Identity,[string]$Patched) {
  return (![string]::IsNullOrEmpty($Patched) -and $Patched -cin @($Identity.patched,$Identity.legacyPatched))
}
function Write-Json([string]$Path,$Value) { $tmp=$Path+'.tmp';[IO.File]::WriteAllText((Io-Path $tmp),($Value|ConvertTo-Json -Depth 20),[Text.UTF8Encoding]::new($false));if([IO.File]::Exists((Io-Path $Path))){Replace-FSFile $tmp $Path $null}else{Move-FSFile $tmp $Path} }
function Write-NewBytes([string]$Path,[byte[]]$Bytes) { $f=[IO.File]::Open((Io-Path $Path),[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None);try{$f.Write($Bytes,0,$Bytes.Length);$f.Flush($true)}finally{$f.Dispose()} }
function Copy-New([string]$Source,[string]$Destination) {
  $i=[IO.File]::Open((Io-Path $Source),[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
  try { $o=[IO.File]::Open((Io-Path $Destination),[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None);try{$i.CopyTo($o);$o.Flush($true)}finally{$o.Dispose()} } finally {$i.Dispose()}
}
function Assert-DirectoryChain([string]$Path) {
  $item=Get-FSItem -LiteralPath $Path -Force
  if(!$item.PSIsContainer){throw "Not a directory: $Path"}
  while($null -ne $item){if($item.Attributes -band [IO.FileAttributes]::ReparsePoint){throw "Reparse-point ancestry is unsupported: $($item.FullName)"};$item=$item.Parent}
}
function Check-Stopped([string]$Target) {
  foreach($p in @(Get-Process -Name 'autosubs','SubtitleEdit' -ErrorAction SilentlyContinue)) {
    if(!$p.Path){throw 'Cannot inspect a running host; stop both applications before continuing.'}
    if([string]::Equals([IO.Path]::GetFullPath($p.Path),$Target,[StringComparison]::OrdinalIgnoreCase)){throw "Host is running: $Target"}
  }
}
function Detect-Host([string]$Path) {
  $p=[IO.Path]::GetFullPath($Path); if(!(Test-FSPath -LiteralPath $p -PathType Leaf)){throw "Host executable missing: $p"}
  $f=Get-FSItem -LiteralPath $p -Force;if($f.Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Host executable is a reparse point.'}
  $hash=Hash $p
  $autoVersions=@{
    '7836b94d14a68d50320c9d21f28cf87d85dd5c22e011f75bfb7ebcb08f4ef52d'='3.8.0';
    '96a29226af398a2af2afca46f2e4e8dcec0810bc6f9651e09fe39bd5f1c42f12'='3.9.0';
    'c48429d1e6ae37b02c195873dc4759cadff281a7c3d4086a720e2bed43244b80'='3.10.0';
    'c532fc2383e41a2305920fd9587d2a0fdb76c2a07ab4c447f6b58b5428b8114f'='3.10.1';
    '133ccfd2170b74c25f07877a3cc706c00600120c67dcacb79a469cf564622b4e'='3.11.0'
  }
  if([IO.Path]::GetFileName($p) -ieq 'autosubs.exe' -and $autoVersions.ContainsKey($hash)){return @{kind='AutoSubs';path=$p;hash=$hash;version=$autoVersions[$hash]}}
  if([IO.Path]::GetFileName($p) -ieq 'SubtitleEdit.exe'){
    try{$se=Get-SeIdentity $hash;return @{kind='SubtitleEdit';path=$p;hash=$hash;version=$se.version}}
    catch{throw "Unsupported SE version or modified executable: $p (sha256 $hash)"}
  }
  throw "Unsupported host/version or modified executable: $p (sha256 $hash)"
}
function Normalize-InstallLocation([object]$Value) {
  if($Value -isnot [string]){throw 'InstallLocation is not a directory string.'}
  $path=$Value.Trim();if(!$path){throw 'InstallLocation is empty.'}
  if($path.StartsWith('"') -and $path.EndsWith('"') -and $path.Length -ge 2){$path=$path.Substring(1,$path.Length-2).Trim()}
  $normalized=$path.Replace([char]47,[char]92);$parts=$normalized.Split([char]92)
  $drive=$normalized.Length -ge 3 -and [char]::IsLetter($normalized[0]) -and $normalized[1] -eq ':' -and $normalized[2] -eq [char]92
  $unc=$parts.Count -ge 4 -and !$parts[0] -and !$parts[1] -and $parts[2] -and $parts[3]
  if(!$path -or $path.Contains('"') -or !($drive -or $unc)){throw 'InstallLocation must be an absolute directory, optionally enclosed in one pair of quotes.'}
  return [IO.Path]::GetFullPath($path)
}
function Find-HostsFromEntries([object[]]$Entries,[scriptblock]$Probe=${function:Detect-Host}) {
  $found=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
  foreach($entry in $Entries) {
    if(!$entry.InstallLocation -or $entry.DisplayName -notmatch '(?i)autosubs|subtitle edit'){continue}
    try {
      $dir=Normalize-InstallLocation $entry.InstallLocation
      if(!(Test-FSPath -LiteralPath $dir -PathType Container -ErrorAction Stop)){throw 'InstallLocation directory does not exist.'}
      foreach($exe in @('autosubs.exe','SubtitleEdit.exe')) {
        $path=[IO.Path]::Combine($dir,$exe)
        if(Test-FSPath -LiteralPath $path -PathType Leaf -ErrorAction Stop){
          try{$hostInfo=& $Probe $path;[void]$found.Add($hostInfo.path)}
          catch{Write-Warning "Skipping unsupported host '$path': $($_.Exception.Message)"}
        }
      }
    } catch {Write-Warning "Skipping invalid install location for '$($entry.DisplayName)': $($_.Exception.Message)"}
  }
  return @($found)
}
function Discover-Hosts {
  $entries=@()
  foreach($key in @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*')) {
    $entries+=@(Get-ItemProperty $key -ErrorAction SilentlyContinue)
  }
  return @(Find-HostsFromEntries $entries)
}

function Hash-Bytes([byte[]]$Bytes){$algorithm=[Security.Cryptography.SHA256]::Create();try{[BitConverter]::ToString($algorithm.ComputeHash($Bytes)).Replace('-','').ToLowerInvariant()}finally{$algorithm.Dispose()}}

function Vc-Names { @('concrt140.dll','msvcp140.dll','msvcp140_1.dll','msvcp140_2.dll','msvcp140_atomic_wait.dll','msvcp140_codecvt_ids.dll','vccorlib140.dll','vcruntime140.dll','vcruntime140_1.dll','vcruntime140_threads.dll') }
function Vc-Companions { @(Vc-Names|Where-Object {$_ -ne 'msvcp140_1.dll'}) }
function Assert-MicrosoftRuntime([string]$Path){
  $item=Get-FSItem -LiteralPath $Path -Force
  if($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)){throw 'Runtime is not an ordinary file.'}
  $signature=Get-AuthenticodeSignature -LiteralPath $Path
  if($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notlike '*O=Microsoft Corporation*'){throw 'Runtime publisher identity differs.'}
}
function Package-Source([string]$Package,[string]$Relative){
  $parts=$Relative.Replace([char]92,[char]47).Split([char]47);if($parts.Count -eq 3 -and $parts[0] -eq 'adapters' -and $parts[1] -eq 'se' -and [IO.Path]::GetExtension($parts[2]) -eq '.ps1'){return Join-Path $Package (Join-Path 'Support' $Relative)}
  $name=[IO.Path]::GetFileName($Relative)
  if((Vc-Names) -contains $name -and $Relative -match '^(ui|runtime|worker|adapters[\\/]+se[\\/]+patcher)[\\/][^\\/]+$'){return Join-Path $Package ('Support/VC/'+$name)}
  return Join-Path $Package (Join-Path 'Core/payload' $Relative)
}

function Io-Path([string]$Value){
  if($Value.Length -lt 240){return $Value}
  $separator=([char]92).ToString();$prefix=$separator+$separator+'?'+$separator
  $value=$Value.Replace([char]47,[char]92)
  if($value.StartsWith($prefix,[StringComparison]::Ordinal)){return $value}
  if($value.StartsWith($separator+$separator,[StringComparison]::Ordinal)){return $prefix+'UNC'+$separator+$value.Substring(2)}
  if($value.Length -lt 3 -or $value[1] -ne ':' -or $value[2] -ne [char]92){throw 'Long filesystem paths must be absolute.'}
  return $prefix+$value
}
function Test-FSPath {
  [CmdletBinding()]param([Parameter(Position=0,Mandatory)][Alias('Path')][string]$LiteralPath,[ValidateSet('Any','Container','Leaf')][string]$PathType='Any')
  Microsoft.PowerShell.Management\Test-Path -LiteralPath (Io-Path $LiteralPath) -PathType $PathType
}
function Get-FSItem {
  [CmdletBinding()]param([Parameter(Position=0,Mandatory)][Alias('Path')][string]$LiteralPath,[switch]$Force)
  Microsoft.PowerShell.Management\Get-Item -LiteralPath (Io-Path $LiteralPath) -Force:$Force
}
function Get-FSChildren {
  [CmdletBinding()]param([Parameter(Position=0,Mandatory)][Alias('Path')][string]$LiteralPath,[switch]$Force,[switch]$File,[switch]$Directory,[string]$Filter)
  $parameters=@{};foreach($entry in $PSBoundParameters.GetEnumerator()){$parameters[$entry.Key]=$entry.Value};$parameters.LiteralPath=Io-Path $LiteralPath
  Microsoft.PowerShell.Management\Get-ChildItem @parameters
}
function Remove-FSItem {
  [CmdletBinding()]param([Parameter(Position=0,Mandatory)][Alias('Path')][string]$LiteralPath,[switch]$Force)
  Microsoft.PowerShell.Management\Remove-Item -LiteralPath (Io-Path $LiteralPath) -Force:$Force
}
function New-FSDirectory([string]$Value){[IO.Directory]::CreateDirectory((Io-Path $Value))}
function Move-FSFile([string]$From,[string]$To){[IO.File]::Move((Io-Path $From),(Io-Path $To))}
function Replace-FSFile([string]$From,[string]$To,[AllowNull()][string]$Backup){
  $backupValue=if([string]::IsNullOrEmpty($Backup)){[NullString]::Value}else{Io-Path $Backup}
  [IO.File]::Replace((Io-Path $From),(Io-Path $To),$backupValue)
}

# Optional normal-installer observer; no IO or errors enter the file transaction.
function Set-InstallerProgress([string]$Phase,[string]$Caption,[long]$Total=-1){try{if($null -ne $global:OpenCCInstallerObserver){$global:OpenCCInstallerObserver.Begin($Phase,$Caption,$Total)}}catch{}}
function Complete-InstallerProgressItem {try{if($null -ne $global:OpenCCInstallerObserver){$global:OpenCCInstallerObserver.CompleteItem()}}catch{}}

function Get-OpenCCOwnedFileIdentity([string]$Path) {
  if(-not ('OpenCC.Installer.FileIdentity' -as [type])){
    Add-Type -TypeDefinition @"
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
using Microsoft.Win32.SafeHandles;
namespace OpenCC.Installer {
    public static class FileIdentity {
        [StructLayout(LayoutKind.Sequential)]
        private struct FileIdInfo { public ulong Volume; public ulong Low; public ulong High; }
        [DllImport("kernel32.dll", SetLastError=true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool GetFileInformationByHandleEx(SafeFileHandle file, int infoClass, out FileIdInfo result, uint bytes);
        public static string Get(SafeFileHandle handle) {
            FileIdInfo info;
            if (!GetFileInformationByHandleEx(handle, 18, out info, (uint)Marshal.SizeOf(typeof(FileIdInfo)))) throw new Win32Exception(Marshal.GetLastWin32Error());
            return info.Volume.ToString("x16")+info.High.ToString("x16")+info.Low.ToString("x16");
        }
    }
}
"@
  }
  $handle=[IO.File]::Open((Io-Path $Path),[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
  try{[OpenCC.Installer.FileIdentity]::Get($handle.SafeFileHandle)}finally{$handle.Dispose()}
}
function Read-OpenCCFileIntents([string]$Root,[string]$Relative) {
  if($Relative -cnotmatch '^observations/installer-staging-[a-f0-9]{32}/file-intents\.jsonl$'){throw 'Installation file intent location is invalid.'}
  $path=Join-Path $Root $Relative
  Assert-DirectoryChain (Split-Path $path -Parent)
  $entry=Get-FSItem -LiteralPath $path -Force
  if($entry.PSIsContainer -or ($entry.Attributes -band [IO.FileAttributes]::ReparsePoint)){
    throw 'Installation file intent log is unsafe.'
  }
  $file=[IO.File]::Open((Io-Path $path),[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
  try{
    $length=$file.Length
    if($length -gt 160MB){throw 'Installation file intent log is too large.'}
    $reader=[IO.BinaryReader]::new($file)
    try{$raw=$reader.ReadBytes([int]$length)}finally{$reader.Dispose()}
    if($raw.Length -ne $length){throw 'Installation file intent log changed while being read.'}
  }finally{$file.Dispose()}
  $records=[Collections.Generic.List[object]]::new()
  # A torn final intent was never acknowledged and no file could be published for it.
  $last=[Array]::LastIndexOf($raw,[byte]10)
  if($last -ge 0){
    $decoder=[Text.UTF8Encoding]::new($false,$true)
    foreach($line in $decoder.GetString($raw,0,$last).Split([char]10)){
      if(!$line){throw 'Installation file intent log contains an empty entry.'}
      $row=$line|ConvertFrom-Json
      if($row.path -isnot [string] -or $row.sha256 -cnotmatch '^[a-f0-9]{64}$' -or $row.fileId -cnotmatch '^[a-f0-9]{48}$'){
        throw 'Installation file intent has invalid ownership metadata.'
      }
      $records.Add($row)
    }
  }
  [pscustomobject]@{records=$records.ToArray();sha256=(Hash-Bytes $raw)}
}
