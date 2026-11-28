param(
    [Parameter(Mandatory)][ValidateSet('Identify','Probe','Prepare','PrepareRestore')][string]$Action,
    [Parameter(Mandatory)][string]$TargetPath,
    [string]$StagePath,
    [string]$BackupPath,
    [string]$RecordedTargetPath,
    [string]$RecordedPatchedSha256,
    [string]$RecordedOriginalSha256
)
$ErrorActionPreference='Stop'
# These exact source/patch pairs are the previously generated, aligned SE
# artifacts. Dispatch is identity-bound; version strings are never guessed.
$pairs=@(
    @{version='5.5';original='6fa4d069d1ff47e23fd7f922ff29f7607237dd439253a8227aeab3a29cb0d176';originalBytes=142233762;patched='0aa393fd610c631fd1eb8468886ce7c862f84d809752de96246753627fa10a3c';patchedBytes=174434008;bridge='046f7ed2575aba9636b8be5e1ba5bae3eb7348f542e382294400530231c1b680'},
    @{version='5.5';original='2f739dbd0709ef2a575931d7b0231249b7a64125743f5882c67225969828d4f4';originalBytes=69363366;patched='860a764c14ff3a7e5acc6a5b10221bcad32bfc398515cc970f83518d16d8b66f';patchedBytes=101552737;bridge='046f7ed2575aba9636b8be5e1ba5bae3eb7348f542e382294400530231c1b680'},
    @{version='5.1';original='995a851735697049e5f7bba5dc62476ca6041850352ce9d348f6047d878251b8';originalBytes=138591850;patched='07219646656481fc10c1d29d96ded359748443c744fe112857305f5e7948d823';patchedBytes=165222063;bridge='7b938ceb681256d059eee7c7e07868b3de450f16fca85e716b5041ce7d5f37fc'},
    @{version='5.2';original='02a3b06e8c2e603bff8d5a2be4dc1f91faa3ea24b4ff49bc952892f9392256ab';originalBytes=129350822;patched='a66eb28572dc140d173f507cd4d8228a070cf404c61b061c9bac01d6c5bda1ba';patchedBytes=154211673;bridge='d3c728081bf04e1952912e8586b7ce5b3afd7df9187a4aa8f1d8b2c7217ffd2b'},
    @{version='5.3';original='8ab5325de34cabcd2e1d451f22cfc60bcbf9c0cc494744f9a2c697c4ac08f21a';originalBytes=134617908;patched='d14e7648ce5c0740d5e3d69791bbeda8ffce0da93be1915e5c8dfae37e03e34b';patchedBytes=163750277;bridge='44d49d25300a0f8a404c4e8b5b5b7a1b70b7ad32501b88c18bd6f468fd6690d2'},
    @{version='5.4';original='da0173668ad34201d003ee5b9c2423eea06c38e2c00b074ea1a77c479e44dd4e';originalBytes=140730005;patched='6c59f098bf95837eadbe71eb2920bca112a51cf61988610ef609bf31ac5dce9e';legacyPatched='0fedcbf191bab0ac0070d82d17c8b8e709cac72383c2f8b426332ec8745f800b';patchedBytes=172169431;bridge='820ce2205bf5e51e2131ad9b36766f697e5fb176bf93cc5c65c86280711ba59d'},
    @{version='5.4';original='e70697135b57c0a55cbd43b93cc5bbee746cd626ced80e1d969ca4a90567f82b';originalBytes=67859609;patched='34d61f3c1088c72722e66a811b0f7dd78c8d493221cf2b0573056eec389a24f9';patchedBytes=99292256;bridge='820ce2205bf5e51e2131ad9b36766f697e5fb176bf93cc5c65c86280711ba59d'}
)
if(-not ($TargetPath -match '^(?:[A-Za-z]:[\\/]|\\\\[^\\/]+[\\/][^\\/]+(?:[\\/]|$))')){throw 'An absolute target path is required'}
$target=[IO.Path]::GetFullPath($TargetPath);$item=Get-Item -LiteralPath $target -Force
if($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)){throw 'Target is not an ordinary file'}
$parent=$item.Directory;while($null -ne $parent){if($parent.Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Reparse-point ancestry is unsupported'};$parent=$parent.Parent}
$sha=(Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash.ToLowerInvariant()
$candidates=@($pairs|Where-Object {($_.original -eq $sha -and $_.originalBytes -eq $item.Length) -or ($sha -in @($_.patched,$_.legacyPatched) -and $_.patchedBytes -eq $item.Length)})
if($candidates.Count -gt 1){throw 'Ambiguous SE host identity'}
if($candidates.Count -eq 0){
    if($Action -notin @('Identify','Probe')){throw 'Unsupported or modified SE target'}
    [pscustomobject]@{schema='OpenCC.SE.InstallProbe/1';path=$target;sha256=$sha;bytes=$item.Length;classification='unsupported-or-modified';version=$null;hostModified=$false}|ConvertTo-Json -Compress
    return
}
$entry=$candidates[0]
$script=Join-Path $PSScriptRoot "SeInstallBridge.$($entry.version).ps1"
$scriptItem=Get-Item -LiteralPath $script -Force
if($scriptItem.PSIsContainer -or ($scriptItem.Attributes -band [IO.FileAttributes]::ReparsePoint) -or (Get-FileHash -LiteralPath $script -Algorithm SHA256).Hash.ToLowerInvariant() -ne $entry.bridge){throw 'Version bridge identity differs'}
if($Action -in @('Identify','Probe')){
    $result=(& $script -Action Probe -TargetPath $target | ConvertFrom-Json)
}elseif($Action -eq 'Prepare'){
    if($sha -ne $entry.original){throw 'Prepare requires the official original'}
    $result=(& $script -Action Prepare -TargetPath $target -StagePath $StagePath | ConvertFrom-Json)
}else{
    if($sha -notin @($entry.patched,$entry.legacyPatched) -or $RecordedOriginalSha256 -ne $entry.original -or $RecordedPatchedSha256 -ne $sha){throw 'Restoration identity does not match the version ledger'}
    $result=(& $script -Action PrepareRestore -TargetPath $target -StagePath $StagePath -BackupPath $BackupPath -RecordedTargetPath $RecordedTargetPath -RecordedOriginalSha256 $RecordedOriginalSha256 -RecordedPatchedSha256 $RecordedPatchedSha256 | ConvertFrom-Json)
}
if($null -eq $result){throw 'Version bridge returned no result'}
$result | Add-Member -NotePropertyName version -NotePropertyValue $entry.version
$result | ConvertTo-Json -Compress -Depth 8
