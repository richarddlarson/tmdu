# What tmdu reports for compressed files on Windows (spec 09 §3 [measure], D-066): the same files
# stored plain, with NTFS compression (LZNT1), and with each Windows Overlay Filter algorithm (the
# CompactOS compression), as the Windows backend lists them and as the portable backend (the
# oracle) reads them. Writes a Markdown table to standard output and to the job summary. Fails
# only if tmdu fails; differences are the measurement.
param(
    [Parameter(Mandatory)] [string] $Tmdu,
    [string] $Dir = (Join-Path $env:RUNNER_TEMP 'wof')
)
$ErrorActionPreference = 'Stop'

if (Test-Path $Dir) { Remove-Item -Recurse -Force $Dir }
$null = New-Item -ItemType Directory $Dir

# Compressible text, incompressible random bytes, and a file small enough to live in the MFT record.
$line = [Text.Encoding]::ASCII.GetBytes("tmdu measures compressed files on Windows; this line repeats.`n")
$text = [byte[]]::new(1MB)
for ($i = 0; $i -lt $text.Length; $i++) { $text[$i] = $line[$i % $line.Length] }
$random = [byte[]]::new(1MB)
[Security.Cryptography.RandomNumberGenerator]::Fill($random)
$small = [Text.Encoding]::ASCII.GetBytes("small`n")

$methods = 'plain', 'lznt1', 'xpress4k', 'xpress8k', 'xpress16k', 'lzx'
foreach ($method in $methods) {
    $folder = Join-Path $Dir $method
    $null = New-Item -ItemType Directory $folder
    [IO.File]::WriteAllBytes((Join-Path $folder 'text-1m.txt'), $text)
    [IO.File]::WriteAllBytes((Join-Path $folder 'random-1m.bin'), $random)
    [IO.File]::WriteAllBytes((Join-Path $folder 'small.txt'), $small)
    $files = Join-Path $folder '*'
    switch ($method) {
        'plain' {}
        'lznt1' { compact.exe /c /q $files | Out-Null }
        default { compact.exe /c /q /exe:$method $files | Out-Null }
    }
    if ($method -ne 'plain' -and $LASTEXITCODE -ne 0) {
        Write-Warning "compact.exe exited with $LASTEXITCODE for $method (some files may be left uncompressed)"
    }
}

# Every file's sizes from one scan, keyed by method/name.
function Read-Scan([string[]] $Arguments) {
    $json = & $Tmdu --json @Arguments $Dir
    if ($LASTEXITCODE -ne 0) { throw "tmdu $Arguments failed" }
    $scan = $json | ConvertFrom-Json -Depth 64
    $sizes = @{}
    foreach ($folder in $scan.tree.children) {
        foreach ($file in $folder.children) {
            $sizes["$($folder.name)/$($file.name)"] = $file
        }
    }
    return $sizes
}

# The attributes a directory listing shows (FindFirstFile) and the file's own (GetFileAttributes):
# the filter may hide its reparse point from one or both.
$listed = @{}
foreach ($method in $methods) {
    foreach ($entry in [IO.DirectoryInfo]::new((Join-Path $Dir $method)).EnumerateFiles()) {
        $listed["$method/$($entry.Name)"] = $entry.Attributes
    }
}

$listing = Read-Scan @()
$oracle = Read-Scan @('--backend', 'portable')
# Directory entries are updated lazily (spec 09 §3): list again after a pause to see whether the
# listing catches up.
Start-Sleep -Seconds 10
$later = Read-Scan @()

$out = [Text.StringBuilder]::new()
$arch = $env:PROCESSOR_ARCHITECTURE
$drive = [IO.Path]::GetPathRoot((Resolve-Path $Dir).Path)
$filesystem = (New-Object IO.DriveInfo $drive).DriveFormat
$null = $out.AppendLine("## Compressed files on Windows ($arch, $drive, $filesystem)`n")
$null = $out.AppendLine('Bytes. "Listing" is the Windows backend (the directory listing); "oracle" is the portable backend (each file''s own record).')
$null = $out.AppendLine('')
$null = $out.AppendLine('| Method | File | Apparent | Disk, listing | Disk, oracle | Disk, listing 10 s later | Same? | Attributes, listed / own |')
$null = $out.AppendLine('|---|---|---:|---:|---:|---:|---|---|')
foreach ($method in $methods) {
    foreach ($name in 'text-1m.txt', 'random-1m.bin', 'small.txt') {
        $key = "$method/$name"
        $a = $listing[$key]; $o = $oracle[$key]; $l = $later[$key]
        $same = if ($a.disk -eq $o.disk -and $a.apparent -eq $o.apparent) { 'yes' } else { '**no**' }
        $own = [IO.File]::GetAttributes((Join-Path (Join-Path $Dir $method) $name))
        $null = $out.AppendLine("| $method | $name | $($a.apparent) | $($a.disk) | $($o.disk) | $($l.disk) | $same | $($listed[$key]) / $own |")
    }
}
$report = $out.ToString()
Write-Output $report
if ($env:GITHUB_STEP_SUMMARY) { Add-Content -Path $env:GITHUB_STEP_SUMMARY -Value $report -Encoding utf8 }
