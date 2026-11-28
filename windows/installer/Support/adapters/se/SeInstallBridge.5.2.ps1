param(
    [Parameter(Mandatory)][ValidateSet('Probe','Prepare','PrepareRestore')][string]$Action,
    [Parameter(Mandatory)][string]$TargetPath,
    [string]$StagePath,
    [string]$BackupPath,
    [string]$RecordedTargetPath,
    [string]$RecordedPatchedSha256,
    [string]$RecordedOriginalSha256
)
$ErrorActionPreference='Stop'
$original='02a3b06e8c2e603bff8d5a2be4dc1f91faa3ea24b4ff49bc952892f9392256ab'
$patched='a66eb28572dc140d173f507cd4d8228a070cf404c61b061c9bac01d6c5bda1ba'
$bootstrap='50ba412fe0f94caa52db7741356ad1839db5153d6c813819be575eb8f7dfa5c4'
$patcher='bd5187a7fc5f148f515166254bde5bac1bbb154764085b8f3fd37cc40ab42d0b'
function Canonical([string]$Path){if(-not ($Path -match '^(?:[A-Za-z]:[\\/]|\\\\[^\\/]+[\\/][^\\/]+(?:[\\/]|$))')){throw 'An absolute path is required'};[IO.Path]::GetFullPath($Path)}
function OrdinaryFile([string]$Path){
    $item=Get-Item -LiteralPath $Path -Force
    if($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)){throw 'Target is not an ordinary file'}
    $parent=$item.Directory
    while($null -ne $parent){if($parent.Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Reparse-point ancestry is unsupported'};$parent=$parent.Parent}
    $item
}
function Sha([string]$Path){(Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()}
function FreshStage([string]$Path,[string[]]$Inputs){
    if([string]::IsNullOrWhiteSpace($Path)){throw 'Stage path required'};$path=Canonical $Path
    if(Test-Path -LiteralPath $path){throw 'Stage path already exists'}
    foreach($inputPath in $Inputs){if([string]::Equals($path,$inputPath,[StringComparison]::OrdinalIgnoreCase)){throw 'Stage must differ from every input'}}
    $parent=Get-Item -LiteralPath (Split-Path -Parent $path) -Force
    if(-not $parent.PSIsContainer -or ($parent.Attributes -band [IO.FileAttributes]::ReparsePoint)){throw 'Stage parent is not an ordinary directory'}
    while($null -ne $parent){if($parent.Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Reparse-point stage ancestry is unsupported'};$parent=$parent.Parent}
    $path
}
$target=Canonical $TargetPath;$targetItem=OrdinaryFile $target;$targetSha=Sha $target
if($Action -eq 'Probe'){
    $kind=if($targetSha -eq $original -and $targetItem.Length -eq 129350822){'supported-original'}elseif($targetSha -eq $patched){'known-patched-unowned-until-ledger-verified'}else{'unsupported-or-modified'}
    [pscustomobject]@{schema='OpenCC.SE.InstallProbe/1';path=$target;sha256=$targetSha;bytes=$targetItem.Length;classification=$kind;hostModified=$false}|ConvertTo-Json -Compress;return
}
if($Action -eq 'Prepare'){
    if($targetSha -ne $original -or $targetItem.Length -ne 129350822){throw 'Target identity is not verified SE 5.2 Windows x64'}
    $stage=FreshStage $StagePath @($target)
    $tool=Canonical (Join-Path $PSScriptRoot 'patcher/OpenCC.SE.Patcher.exe');$boot=Canonical (Join-Path $PSScriptRoot '../OpenCC.SE.Bootstrap.dll')
    $null=OrdinaryFile $tool;$null=OrdinaryFile $boot
    if((Sha $tool) -ne $patcher -or (Sha $boot) -ne $bootstrap){throw 'Patcher or bootstrap identity differs'}
    $lines=@(& $tool $target $boot $stage);if($LASTEXITCODE -ne 0){throw 'Patcher failed; inspect any isolated stage'}
    $result=$lines[-1]|ConvertFrom-Json
    if((Sha $stage) -ne $patched -or $result.sourceSha256 -ne $original -or $result.outputSha256 -ne $patched){throw 'Staged output identity differs; target remains untouched'}
    [pscustomobject]@{schema='OpenCC.SE.PatchStage/1';target=$target;originalSha256=$original;stagedPath=$stage;patchedSha256=$patched;bootstrapSha256=$bootstrap;hostModified=$false}|ConvertTo-Json -Compress;return
}
if([string]::IsNullOrWhiteSpace($RecordedTargetPath) -or -not [string]::Equals((Canonical $RecordedTargetPath),$target,[StringComparison]::OrdinalIgnoreCase) -or $RecordedOriginalSha256 -ne $original -or $RecordedPatchedSha256 -ne $patched){throw 'Recorded ownership does not bind this target and patch'}
if($targetSha -ne $patched){throw 'Installed target changed; do not restore an old backup over it'}
if([string]::IsNullOrWhiteSpace($BackupPath)){throw 'Owned original backup required'}
$backup=Canonical $BackupPath;$backupItem=OrdinaryFile $backup
if($backupItem.Length -ne 129350822 -or (Sha $backup) -ne $original){throw 'Backup is not the recorded official original'}
$stage=FreshStage $StagePath @($target,$backup)
$inputFile=[IO.File]::Open($backup,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
try{$outputFile=[IO.File]::Open($stage,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None);try{$inputFile.CopyTo($outputFile);$outputFile.Flush($true)}finally{$outputFile.Dispose()}}finally{$inputFile.Dispose()}
if((Sha $stage) -ne $original){throw 'Restoration stage differs; target remains untouched'}
[pscustomobject]@{schema='OpenCC.SE.RestoreStage/1';target=$target;currentPatchedSha256=$patched;backup=$backup;stagedPath=$stage;originalSha256=$original;hostModified=$false}|ConvertTo-Json -Compress
