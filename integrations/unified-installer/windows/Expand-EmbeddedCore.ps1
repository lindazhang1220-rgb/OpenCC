param([Parameter(Mandatory)][string]$Installer, [Parameter(Mandatory)][string]$Package)
$ErrorActionPreference = 'Stop'
$archive = Join-Path $Package 'Core.store.zip'
$temp = Join-Path $Package ([IO.Path]::GetRandomFileName())
$inputStream = [IO.File]::OpenRead($Installer)
$reader = New-Object IO.BinaryReader($inputStream)
try {
    # An Authenticode certificate table, when present, follows the embedded payload.
    $inputStream.Position = 60
    $pe = $reader.ReadUInt32()
    $optional = $pe + 24
    $inputStream.Position = $optional
    $type = $reader.ReadUInt16()
    $directories = switch ($type) { 267 { 96 } 523 { 112 } default { throw 'Invalid installer executable.' } }
    $inputStream.Position = $optional + $directories + 32
    $certificate = $reader.ReadUInt32()
    $end = if ($certificate) { [long]$certificate } else { $inputStream.Length }
    $found = $false
    for ($padding = 0; $padding -le 7; $padding++) {
        $inputStream.Position = $end - $padding - 16
        if ([Text.Encoding]::ASCII.GetString($reader.ReadBytes(16)) -eq 'OpenCC.CoreGzip1') {
            $found = $true
            break
        }
    }
    if (!$found) { throw 'The installer payload is incomplete.' }
    $inputStream.Position -= 32
    $start = $reader.ReadInt64()
    $length = $reader.ReadInt64()
    if ($start -lt 1 -or $start -ge $inputStream.Position - 16 -or $length -lt 1) { throw 'Invalid installer payload.' }
    $inputStream.Position = $start
    $gzip = New-Object IO.Compression.GZipStream($inputStream, [IO.Compression.CompressionMode]::Decompress, $true)
    try {
        $output = [IO.File]::Open($temp, 'CreateNew', 'Write', 'None')
        try {
            $buffer = New-Object byte[] (1024 * 1024)
            [long]$remaining = $length
            while ($remaining -gt 0) {
                $count = $gzip.Read($buffer, 0, [int][math]::Min([long]$buffer.Length, $remaining))
                if ($count -eq 0) { throw 'Incomplete installer payload.' }
                $output.Write($buffer, 0, $count)
                $remaining -= $count
            }
        } finally { $output.Dispose() }
    } finally { $gzip.Dispose() }
    $pin = Get-Content -LiteralPath (Join-Path $Package 'CORE-ARCHIVE.json') -Raw | ConvertFrom-Json
    $sha = [Security.Cryptography.SHA256]::Create()
    $stream = [IO.File]::OpenRead($temp)
    try { $actual = [BitConverter]::ToString($sha.ComputeHash($stream)).Replace('-', '') }
    finally { $stream.Dispose(); $sha.Dispose() }
    if ($actual -ne $pin.archiveSha256) { throw 'The installer files failed verification.' }
    [IO.File]::Move($temp, $archive)
} finally {
    $reader.Dispose()
    if ([IO.File]::Exists($temp)) { [IO.File]::Delete($temp) }
}
