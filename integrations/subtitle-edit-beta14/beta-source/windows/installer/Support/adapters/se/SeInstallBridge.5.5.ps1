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
$pairs=@(
    @{original='6fa4d069d1ff47e23fd7f922ff29f7607237dd439253a8227aeab3a29cb0d176';originalBytes=142233762;patched='0aa393fd610c631fd1eb8468886ce7c862f84d809752de96246753627fa10a3c';patchedBytes=174434008},
    @{original='2f739dbd0709ef2a575931d7b0231249b7a64125743f5882c67225969828d4f4';originalBytes=69363366;patched='860a764c14ff3a7e5acc6a5b10221bcad32bfc398515cc970f83518d16d8b66f';patchedBytes=101552737}
)
$bootstrap='50ba412fe0f94caa52db7741356ad1839db5153d6c813819be575eb8f7dfa5c4'
$patcher='36c8b777b04afae538871a6689a20f20928bee5ffed47454c1860928a7b98ff3'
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
$matchingPairs=@($pairs | Where-Object {
    ($targetSha -eq $_.original -and $targetItem.Length -eq $_.originalBytes) -or
    ($targetSha -in @($_.patched,$_.legacyPatched) -and $targetItem.Length -eq $_.patchedBytes)
})
if($matchingPairs.Count -gt 1){throw 'Ambiguous SE 5.5.0-beta14 Windows x64 identity'}
$pair=if($matchingPairs.Count -eq 1){$matchingPairs[0]}
if($Action -eq 'Probe'){
    $kind=if(!$pair){'unsupported-or-modified'}elseif($targetSha -eq $pair.original){'supported-original'}else{'known-patched-unowned-until-ledger-verified'}
    [pscustomobject]@{schema='OpenCC.SE.InstallProbe/1';path=$target;sha256=$targetSha;bytes=$targetItem.Length;classification=$kind;hostModified=$false}|ConvertTo-Json -Compress;return
}
if($Action -eq 'Prepare'){
    if(!$pair -or $targetSha -ne $pair.original){throw 'Target identity is not verified SE 5.5.0-beta14 Windows x64'}
    $stage=FreshStage $StagePath @($target)
    $tool=Canonical (Join-Path $PSScriptRoot '../../runtime/OpenCC.SE.Patcher.5.5.exe');$boot=Canonical (Join-Path $PSScriptRoot '../OpenCC.SE.Bootstrap.dll')
    $null=OrdinaryFile $tool;$null=OrdinaryFile $boot
    if((Sha $tool) -ne $patcher -or (Sha $boot) -ne $bootstrap){throw 'Patcher or bootstrap identity differs'}
    $runtime=Split-Path -Parent $tool
    $companions=@{
        'OpenCC.SE.Patcher.5.5.deps.json'='823544aeac6daa6c59540de1ddf2b1dd1679e3441cae0a219ff251180bf74c06'
        'OpenCC.SE.Patcher.5.5.dll'='30d3583841dbc371fb8e3a45ddc86d635411005e7c6305b0572027c2ea0a844c'
        'OpenCC.SE.Patcher.5.5.runtimeconfig.json'='089a03f26e7e7601a28dc9278a2c8f742e35e1312640b2cd6ef2fe9c58429dab'
        'Mono.Cecil.dll'='54a25d5a95b505cf572bcfd6e38e60aa9310bb1157aa80906d9bb29d84a09f80'
        'Mono.Cecil.Rocks.dll'='99a11ed6cca1a8ad4f7a29c83206d7fb05cdfa05eca2726d286dae37a172fda2'
    }
    foreach($name in $companions.Keys){
        $path=Join-Path $runtime $name;$null=OrdinaryFile $path
        if((Sha $path) -cne $companions[$name]){throw 'SE 5.5 patcher companion identity differs'}
    }
    $lines=@(& $tool $target $boot $stage);if($LASTEXITCODE -ne 0){throw 'Patcher failed; inspect any isolated stage'}
    $result=$lines[-1]|ConvertFrom-Json
    if((OrdinaryFile $stage).Length -ne $pair.patchedBytes -or (Sha $stage) -ne $pair.patched -or $result.sourceSha256 -ne $pair.original -or $result.outputSha256 -ne $pair.patched){throw 'Staged output identity differs; target remains untouched'}
    [pscustomobject]@{schema='OpenCC.SE.PatchStage/1';target=$target;originalSha256=$pair.original;stagedPath=$stage;patchedSha256=$pair.patched;bootstrapSha256=$bootstrap;hostModified=$false}|ConvertTo-Json -Compress;return
}
if(!$pair -or $targetSha -ne $RecordedPatchedSha256 -or $targetSha -eq $pair.original){throw 'Installed target changed; do not restore an old backup over it'}
if([string]::IsNullOrWhiteSpace($RecordedTargetPath) -or -not [string]::Equals((Canonical $RecordedTargetPath),$target,[StringComparison]::OrdinalIgnoreCase) -or $RecordedOriginalSha256 -ne $pair.original){throw 'Recorded ownership does not bind this target and patch'}
if([string]::IsNullOrWhiteSpace($BackupPath)){throw 'Owned original backup required'}
$backup=Canonical $BackupPath;$backupItem=OrdinaryFile $backup
if($backupItem.Length -ne $pair.originalBytes -or (Sha $backup) -ne $pair.original){throw 'Backup is not the recorded official original'}
$stage=FreshStage $StagePath @($target,$backup)
$inputFile=[IO.File]::Open($backup,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
try{$outputFile=[IO.File]::Open($stage,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None);try{$inputFile.CopyTo($outputFile);$outputFile.Flush($true)}finally{$outputFile.Dispose()}}finally{$inputFile.Dispose()}
if((Sha $stage) -ne $pair.original){throw 'Restoration stage differs; target remains untouched'}
[pscustomobject]@{schema='OpenCC.SE.RestoreStage/1';target=$target;currentPatchedSha256=$RecordedPatchedSha256;backup=$backup;stagedPath=$stage;originalSha256=$pair.original;hostModified=$false}|ConvertTo-Json -Compress
