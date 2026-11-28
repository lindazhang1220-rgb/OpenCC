$ErrorActionPreference='Stop'
. "$PSScriptRoot/Common.ps1"
Assert-DirectoryChain $PSScriptRoot
Set-InstallerProgress 'verify-archive' '验证安装包完整性'
$binding=Get-Content -Encoding UTF8 -LiteralPath (Join-Path $PSScriptRoot 'CORE-ARCHIVE.json') -Raw|ConvertFrom-Json
$manifestFile=Join-Path $PSScriptRoot 'CORE-MANIFEST.json';$archiveFile=Join-Path $PSScriptRoot 'Core.store.zip'
if($binding.schema -ne 'OpenCC.InstallerCoreArchive/1' -or (Hash $manifestFile) -ne $binding.manifestSha256 -or (Hash $archiveFile) -ne $binding.archiveSha256){throw 'Installer core archive identity differs.'}
$manifest=Get-Content -Encoding UTF8 -LiteralPath $manifestFile -Raw|ConvertFrom-Json
if(!$manifest.files -or $manifest.files.Count -gt 10000){throw 'Invalid installer core file list.'}
$expected=[Collections.Generic.Dictionary[string,object]]::new([StringComparer]::OrdinalIgnoreCase)
foreach($file in $manifest.files){
  $parts=$file.path.Split([char]47)
  if(!$file.path -or $file.path.Contains(':') -or $file.path.Contains([char]92) -or @($parts|Where-Object {$_ -in @('','.', '..')}).Count -or $file.sha256 -notmatch '^[0-9a-f]{64}$' -or $file.size -lt 0 -or $expected.ContainsKey($file.path)){throw 'Invalid or duplicate installer member.'}
  $expected.Add($file.path,$file)
}
Add-Type -AssemblyName System.IO.Compression.FileSystem
$archive=[IO.Compression.ZipFile]::OpenRead($archiveFile)
try{
  $entries=@($archive.Entries)
  if($entries.Count -ne $expected.Count){throw 'Installer archive member count differs.'}
  $seen=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
  foreach($entry in $entries){if(!$expected.ContainsKey($entry.FullName) -or !$seen.Add($entry.FullName) -or $entry.Length -ne $expected[$entry.FullName].size){throw 'Unexpected installer archive member.'}}
  $core=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot 'Core'))
  if(Test-FSPath -LiteralPath $core){throw 'Preserve existing partially extracted installer core.'}
  New-FSDirectory $core|Out-Null
  Set-InstallerProgress 'extract' '解包并验证安装文件' $entries.Count
  foreach($entry in $entries){
    $destination=[IO.Path]::GetFullPath((Join-Path $core $entry.FullName))
    if(!$destination.StartsWith($core+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Installer archive member outside core.'}
    $parent=Split-Path $destination -Parent
    # Every ancestor that already exists is checked before directory creation.
    $existing=$parent;while(!(Test-FSPath -LiteralPath $existing -PathType Container)){$existing=Split-Path $existing -Parent}
    Assert-DirectoryChain $existing;New-FSDirectory $parent|Out-Null;Assert-DirectoryChain $parent
    $input=$entry.Open()
    try{$output=[IO.File]::Open((Io-Path $destination),[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None);try{$input.CopyTo($output);$output.Flush($true)}finally{$output.Dispose()}}finally{$input.Dispose()}
    if((Hash $destination) -ne $expected[$entry.FullName].sha256){throw 'Extracted installer member identity differs.'}
    Complete-InstallerProgressItem
  }
}finally{$archive.Dispose()}
'Verified core extracted with scoped long-path support.'
