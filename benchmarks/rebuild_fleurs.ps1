[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateSet('ar_eg', 'ru_ru', 'en_us')][string] $Config,
    [Parameter(Mandatory)][string] $Source,
    [Parameter(Mandatory)][string] $Output,
    [string] $Catalogue = (Join-Path $PSScriptRoot 'fixtures/FLEURS.json')
)

$ErrorActionPreference = 'Stop'
$manifest = Get-Content -LiteralPath $Catalogue -Raw -Encoding utf8 | ConvertFrom-Json
$record = @($manifest.recordings | Where-Object config -eq $Config)
if ($record.Count -ne 1) { throw "Expected one recording for $Config" }
$record = $record[0]
$sourcePath = (Resolve-Path -LiteralPath $Source).ProviderPath
$targetPath = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Output)
$original = [IO.File]::ReadAllBytes($sourcePath)
$sourceHash = (Get-FileHash -LiteralPath $sourcePath -Algorithm SHA256).Hash.ToLowerInvariant()
if ($sourceHash -ne $record.sourceSha256) { throw "Source SHA-256 mismatch for $Config" }

# The three pinned recordings use mono float32 with a fact chunk before the samples.
$text = [Text.Encoding]::ASCII
$sampleOffset = 58
$samples = [int]$record.samples
if ($original.Length -ne $sampleOffset + $samples * 4 -or $text.GetString($original, 50, 4) -cne 'data') {
    throw "Unexpected source WAV layout for $Config"
}
$truncate = $Config -ne 'en_us'
$info = if ($truncate) { $text.GetBytes("INFOISFT$([char]13)$([char]0)$([char]0)$([char]0)Lavf63.1.102$([char]0)$([char]0)") }
$memory = [IO.MemoryStream]::new([int]$record.bytes)
$writer = [IO.BinaryWriter]::new($memory)
try {
    $writer.Write($text.GetBytes('RIFF'))
    $writer.Write([uint32]($record.bytes - 8))
    $writer.Write($text.GetBytes('WAVEfmt '))
    $writer.Write([uint32]16)
    $writer.Write([uint16]1)
    $writer.Write([uint16]1)
    $writer.Write([uint32]16000)
    $writer.Write([uint32]32000)
    $writer.Write([uint16]2)
    $writer.Write([uint16]16)
    if ($truncate) {
        $writer.Write($text.GetBytes('LIST'))
        $writer.Write([uint32]$info.Length)
        $writer.Write([byte[]]$info)
    }
    $writer.Write($text.GetBytes('data'))
    $writer.Write([uint32]($samples * 2))
    $pcmOffset = [int]$memory.Position
    for ($offset = $sampleOffset; $offset -lt $original.Length; $offset += 4) {
        $value = [BitConverter]::ToSingle($original, $offset)
        # Match the archived float32 scaling and each recording's PCM rounding.
        if ($truncate) { $sample = [Math]::Truncate([single]($value * 32767.0)) }
        else { $sample = [Math]::Round($value * 32768.0, [MidpointRounding]::ToEven) }
        $writer.Write([int16][Math]::Clamp($sample, -32768.0, 32767.0))
    }
    $wav = $memory.ToArray()
} finally {
    $writer.Dispose()
}

$hasher = [Security.Cryptography.SHA256]::Create()
try {
    $wavHash = [BitConverter]::ToString($hasher.ComputeHash($wav)).Replace('-', '').ToLowerInvariant()
    $pcmHash = [BitConverter]::ToString($hasher.ComputeHash($wav, $pcmOffset, $samples * 2)).Replace('-', '').ToLowerInvariant()
} finally { $hasher.Dispose() }
if ($wav.Length -ne $record.bytes -or $wavHash -ne $record.wavSha256 -or $pcmHash -ne $record.pcmSha256) {
    throw "Rebuilt WAV or PCM SHA-256 mismatch for $Config"
}
$stream = [IO.File]::Open($targetPath, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write)
try { $stream.Write($wav, 0, $wav.Length) } finally { $stream.Dispose() }
[pscustomobject]@{ config = $Config; source_sha256 = $sourceHash; wav_sha256 = $wavHash; pcm_sha256 = $pcmHash; samples = $samples }
