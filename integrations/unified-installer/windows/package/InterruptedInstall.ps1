param(
    [Parameter(Mandatory)][string]$InstallRoot,
    [Parameter(Mandatory)][string]$ExpectedJournalSha256,
    [switch]$PlanOnly
)
. "$PSScriptRoot/Common.ps1"

# Only the pre-host transaction can be recovered without the installed maintenance files.
$root = [IO.Path]::GetFullPath($InstallRoot).TrimEnd('\')
Assert-DirectoryChain $root
$journalPath = Join-Path $root 'install-state.json'
function Get-RecoveryFile([string]$Path) {
    if (!(Test-FSPath -LiteralPath $Path)) { return }
    Assert-DirectoryChain (Split-Path $Path -Parent)
    $item = Get-FSItem -LiteralPath $Path -Force
    if ($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw "Preserve unexpected recovery path: $Path"
    }
    $item
}
if (!(Get-RecoveryFile $journalPath)) { throw 'Interrupted installation journal unavailable.' }
$journalHash = Hash $journalPath
if ($journalHash -cne $ExpectedJournalSha256) { throw 'Interrupted journal changed during preflight; preserve it.' }
$Journal = Get-Content -LiteralPath $journalPath -Raw -Encoding UTF8 | ConvertFrom-Json
if ($Journal.schema -ne 'OpenCC.UnifiedPrototypeInstall/1' -or
    $Journal.status -notin @('installing','recovery-required') -or
    ([IO.Path]::GetFullPath($Journal.installRoot).TrimEnd('\') -ine $root) -or
    $Journal.se.Count -or $Journal.hostDirectories.Count -or
    (!$Journal.hosts.Count -and $Journal.standaloneOnly -ne $true -and !($Journal.stockBuzz.schema -ceq 'OpenCC.StockBuzzActivation/1' -and
      $Journal.stockBuzz.status -ceq 'pending' -and $Journal.buzzConnection))) {
    throw 'This journal is outside pre-host recovery. Its files were preserved.'
}
foreach ($hostEntry in $Journal.hosts) {
    Assert-DirectoryChain (Split-Path $hostEntry.path -Parent)
    Check-Stopped $hostEntry.path
    $actual = Detect-Host $hostEntry.path
    if ($actual.hash -ne $hostEntry.hash -or $actual.kind -ne $hostEntry.kind -or $actual.version -ne $hostEntry.version) {
        throw 'The original host identity changed. Its files and the installation journal were preserved.'
    }
}

$manifestPath = Join-Path $PSScriptRoot 'CORE-MANIFEST.json'
$binding = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'CORE-ARCHIVE.json') -Raw -Encoding UTF8 | ConvertFrom-Json
if ($binding.schema -ne 'OpenCC.InstallerCoreArchive/1' -or (Hash $manifestPath) -cne $binding.manifestSha256) {
    throw 'Recovery package manifest identity differs.'
}
$manifest = Get-Content -LiteralPath $manifestPath -Raw -Encoding UTF8 | ConvertFrom-Json
$allowed = [Collections.Generic.Dictionary[string,string]]::new([StringComparer]::OrdinalIgnoreCase)
$rootPrefix = $root + '\'
foreach ($row in $manifest.files) {
    if ($row.path -cnotlike 'payload/*') { continue }
    $relative = $row.path.Substring(8)
    $target = [IO.Path]::GetFullPath((Join-Path $root $relative))
    if (!$target.StartsWith($rootPrefix,[StringComparison]::OrdinalIgnoreCase) -or $row.sha256 -cnotmatch '^[0-9a-f]{64}$') {
        throw 'Invalid package payload member for recovery.'
    }
    $from = Package-Source $PSScriptRoot $relative
    $allowed.Add($target, $(if ($from.StartsWith((Join-Path $PSScriptRoot 'Support'),[StringComparison]::OrdinalIgnoreCase)) { Hash $from } else { $row.sha256 }))
}
foreach ($name in @('Common.ps1','Recover.ps1','Repair.ps1','Uninstall.ps1','Initialize-WindowsPowerShell.ps1','InstallerDiscovery.ps1','AegisubIntegration.ps1','VlcIntegration.ps1','PotPlayerIntegration.ps1','BuzzConnection.ps1','ScanInstalledHosts.ps1')) {
    $allowed[(Join-Path $root $name)] = Hash (Join-Path $PSScriptRoot $name)
}
foreach ($name in (Vc-Names)) {
    $sha = Hash (Join-Path $PSScriptRoot ('Support/VC/' + $name))
    foreach ($subdir in @('ui','worker','runtime','adapters/se/patcher')) {
        $allowed[[IO.Path]::GetFullPath((Join-Path $root "$subdir/$name"))] = $sha
    }
}
# These paths contain per-install configuration rather than static package data.
foreach ($name in @('ui/validation-config.json','runtime/validation-config.backup.json','adapters/OpenCC.SE.Adapter.json')) {
    $allowed[[IO.Path]::GetFullPath((Join-Path $root $name))] = ''
}

$seen = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
$usingIntents = $null -ne $Journal.fileIntentLog
if($usingIntents){
    $intentFile=Join-Path $root $Journal.fileIntentLog
    $intents=Read-OpenCCFileIntents $root $Journal.fileIntentLog
    $records=$intents.records
    $intentHash=$intents.sha256
}else{$records=$Journal.files}
$plan = @(foreach ($row in $records) {
    $target = [IO.Path]::GetFullPath($row.path)
    if (!$allowed.ContainsKey($target) -or !$seen.Add($target) -or $row.sha256 -cnotmatch '^[0-9a-f]{64}$' -or
        ($allowed[$target] -and $allowed[$target] -cne $row.sha256)) {
        throw "Unverified recovery journal entry; preserve all files: $($row.path)"
    }
    if (Get-RecoveryFile $target) {
        if($usingIntents -and (Get-OpenCCOwnedFileIdentity $target) -cne $row.fileId){
            throw "An unrelated file occupies this installation destination and was preserved: $target"
        }
        [pscustomobject]@{path=$target;sha256=if($usingIntents){$row.sha256}else{$allowed[$target]};fileId=$row.fileId}
    }
})
$oldDraft = $journalPath + '.tmp'
if (Get-RecoveryFile $oldDraft) { $plan += [pscustomobject]@{path=$oldDraft;sha256=$null} }
if ($PlanOnly) {
    [pscustomobject]@{action='recover-pre-host';files=$plan.Count;installRoot=$root}
    return
}

$preserved = 0
$holding = $null
if ($plan.Count) {
    $observations = Join-Path $root 'observations'
    if (!(Test-FSPath -LiteralPath $observations)) { New-FSDirectory $observations | Out-Null }
    Assert-DirectoryChain $observations
    $holding = Join-Path $observations ('installer-recovery-' + [Guid]::NewGuid().ToString('N'))
    New-FSDirectory $holding | Out-Null
    Assert-DirectoryChain $holding
    Set-InstallerProgress 'recover-interrupted' 'Recovering the interrupted installation' $plan.Count
    foreach ($row in $plan) {
        if (Get-RecoveryFile $row.path) {
            $saved = Join-Path $holding $row.path.Substring($rootPrefix.Length)
            $parent = Split-Path $saved -Parent
            New-FSDirectory $parent | Out-Null
            Assert-DirectoryChain $parent
            # Move first on the same volume. A changed file is retained even if it changed after preflight.
            if($row.fileId -and (Get-OpenCCOwnedFileIdentity $row.path) -cne $row.fileId){
                throw "An unrelated file appeared before interrupted recovery and was preserved: $($row.path)"
            }
            Move-FSFile $row.path $saved
            if($row.fileId -and (Get-OpenCCOwnedFileIdentity $saved) -cne $row.fileId){
                if(!(Test-FSPath -LiteralPath $row.path)){Move-FSFile $saved $row.path}
                throw "A destination changed during recovery and was preserved: $($row.path)"
            }
            if ($row.sha256 -and (Hash $saved) -ceq $row.sha256 -and
                (!$row.fileId -or (Get-OpenCCOwnedFileIdentity $saved) -ceq $row.fileId)) {
                Remove-FSItem -LiteralPath $saved -Force
                while ($parent -ine $holding -and @(Get-FSChildren -LiteralPath $parent -Force).Count -eq 0) {
                    Remove-FSItem -LiteralPath $parent -Force
                    $parent = Split-Path $parent -Parent
                }
            } else { $preserved++ }
        }
        Complete-InstallerProgressItem
    }
    if (@(Get-FSChildren -LiteralPath $holding -Force).Count -eq 0) { Remove-FSItem -LiteralPath $holding -Force }
}
$dirs = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
foreach ($file in $allowed.Keys) {
    $parent = Split-Path $file -Parent
    while ($parent.StartsWith($rootPrefix,[StringComparison]::OrdinalIgnoreCase)) {
        [void]$dirs.Add($parent)
        $parent = Split-Path $parent -Parent
    }
}
foreach ($directory in @($dirs | Sort-Object Length -Descending)) {
    if (Test-FSPath -LiteralPath $directory -PathType Container) {
        Assert-DirectoryChain $directory
        if (@(Get-FSChildren -LiteralPath $directory -Force).Count -eq 0) { Remove-FSItem -LiteralPath $directory -Force }
    }
}
if (!(Get-RecoveryFile $journalPath) -or (Hash $journalPath) -cne $journalHash) {
    throw 'Interrupted journal changed during recovery; preserve it.'
}
if($usingIntents){
    if(!(Get-RecoveryFile $intentFile) -or (Hash $intentFile) -cne $intentHash){
        throw 'Installation file intent log changed during recovery; preserve it.'
    }
    $confirmedIntentFile=$intentFile
}
Remove-FSItem -LiteralPath $journalPath -Force
if($confirmedIntentFile){Remove-FSItem -LiteralPath $confirmedIntentFile -Force}
[pscustomobject]@{action='recovered-pre-host';installRoot=$root;preservedCount=$preserved;preservedDirectory=$(if ($preserved) { $holding })}
