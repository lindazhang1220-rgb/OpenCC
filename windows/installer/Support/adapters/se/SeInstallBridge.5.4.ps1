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
    @{
        original='da0173668ad34201d003ee5b9c2423eea06c38e2c00b074ea1a77c479e44dd4e'
        originalBytes=140730005
        patched='6c59f098bf95837eadbe71eb2920bca112a51cf61988610ef609bf31ac5dce9e'
        patchedBytes=172169431
        legacyPatched='0fedcbf191bab0ac0070d82d17c8b8e709cac72383c2f8b426332ec8745f800b'
    },
    @{
        original='e70697135b57c0a55cbd43b93cc5bbee746cd626ced80e1d969ca4a90567f82b'
        originalBytes=67859609
        patched='34d61f3c1088c72722e66a811b0f7dd78c8d493221cf2b0573056eec389a24f9'
        patchedBytes=99292256
    }
)
$bootstrap='50ba412fe0f94caa52db7741356ad1839db5153d6c813819be575eb8f7dfa5c4'
$patcher='1ca95f37c01bc2178c0a8184a402d2bc3038f646bfb06e657779517aa9ea4136'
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
if($matchingPairs.Count -gt 1){throw 'Ambiguous SE 5.4 Windows x64 identity'}
$pair=if($matchingPairs.Count -eq 1){$matchingPairs[0]}
if($Action -eq 'Probe'){
    $kind=if(!$pair){'unsupported-or-modified'}elseif($targetSha -eq $pair.original){'supported-original'}else{'known-patched-unowned-until-ledger-verified'}
    [pscustomobject]@{schema='OpenCC.SE.InstallProbe/1';path=$target;sha256=$targetSha;bytes=$targetItem.Length;classification=$kind;hostModified=$false}|ConvertTo-Json -Compress;return
}
if($Action -eq 'Prepare'){
    if(!$pair -or $targetSha -ne $pair.original){throw 'Target identity is not verified SE 5.4 Windows x64'}
    $stage=FreshStage $StagePath @($target)
    $tool=Canonical (Join-Path $PSScriptRoot '../../runtime/OpenCC.SE.Patcher.5.4.exe');$boot=Canonical (Join-Path $PSScriptRoot '../OpenCC.SE.Bootstrap.dll')
    $null=OrdinaryFile $tool;$null=OrdinaryFile $boot
    if((Sha $tool) -ne $patcher -or (Sha $boot) -ne $bootstrap){throw 'Patcher or bootstrap identity differs'}
    $runtime=Split-Path -Parent $tool
    $companions=@{
        'OpenCC.SE.Patcher.5.4.deps.json'='b978bc7ec3ca2240d3daef8e81c703dd3c91623d15588dbb36190c212a640434'
        'OpenCC.SE.Patcher.5.4.dll'='2cd16fa5a7871cb096777b79618d18dd9c40bac8c6921669ec1a5f07c08130b8'
        'OpenCC.SE.Patcher.5.4.runtimeconfig.json'='089a03f26e7e7601a28dc9278a2c8f742e35e1312640b2cd6ef2fe9c58429dab'
    }
    foreach($name in $companions.Keys){
        $path=Join-Path $runtime $name;$null=OrdinaryFile $path
        if((Sha $path) -cne $companions[$name]){throw 'SE 5.4 patcher companion identity differs'}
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
