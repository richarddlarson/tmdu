# Checks the Scoop and winget manifests of a release on this runner's architecture (spec 16 §4,
# D-070): each download's SHA-256, the folder and program inside the zip, and that the program runs
# and reports the release's version. Neither package manager is installed; the checks are what
# they would do. `winget validate` also runs when winget is present.
param(
    [Parameter(Mandatory)] [string] $Manifests,
    [Parameter(Mandatory)] [string] $Version
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$arch = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 'arm64' } else { 'x64' }
$work = Join-Path $env:RUNNER_TEMP 'manifest-check'
New-Item -ItemType Directory -Force $work | Out-Null

function Test-Download([string] $What, [string] $Url, [string] $Hash, [string] $Exe) {
    $zip = Join-Path $work ("$What.zip")
    Invoke-WebRequest -Uri $Url -OutFile $zip -UseBasicParsing
    $actual = (Get-FileHash -Algorithm SHA256 $zip).Hash
    if ($actual -ne $Hash.ToUpperInvariant()) { throw "${What}: SHA-256 of $Url is $actual, the manifest says $Hash" }
    $dir = Join-Path $work $What
    Expand-Archive -Path $zip -DestinationPath $dir -Force
    $program = Join-Path $dir $Exe
    if (-not (Test-Path -PathType Leaf $program)) { throw "${What}: $Exe is not in the zip" }
    $reported = & $program --version
    if ($LASTEXITCODE -ne 0 -or $reported -notmatch "^tmdu $([regex]::Escape($Version)) ") {
        throw "${What}: tmdu --version said '$reported'"
    }
    Write-Host "${What}: hash, contents, and version match ($reported)"
}

# Scoop: architecture 64bit or arm64; the program is <extract_dir>\<bin>.
$scoop = Get-Content -Raw (Join-Path $Manifests 'scoop/bucket/tmdu.json') | ConvertFrom-Json
if ($scoop.version -ne $Version) { throw "Scoop: version $($scoop.version), expected $Version" }
$entry = $scoop.architecture.$(if ($arch -eq 'arm64') { 'arm64' } else { '64bit' })
Test-Download 'scoop' $entry.url $entry.hash (Join-Path $entry.extract_dir $scoop.bin)

# winget: the installer entry for this architecture.
$dir = Join-Path $Manifests "winget/manifests/r/richarddlarson/tmdu/$Version"
$installer = Get-Content -Raw (Join-Path $dir 'richarddlarson.tmdu.installer.yaml')
$block = ($installer -split '(?m)^- Architecture: ') | Where-Object { $_ -match "^$arch\r?\n" }
if (-not $block) { throw "winget: no installer for $arch" }
$path = [regex]::Match($block, 'RelativeFilePath: (\S+)').Groups[1].Value
$url = [regex]::Match($block, 'InstallerUrl: (\S+)').Groups[1].Value
$hash = [regex]::Match($block, 'InstallerSha256: ([0-9A-F]{64})').Groups[1].Value
if (-not ($path -and $url -and $hash)) { throw "winget: incomplete installer entry for $arch" }
if ($url -ne $entry.url -or $hash -ne $entry.hash.ToUpperInvariant()) { throw 'winget and Scoop disagree' }
Test-Download 'winget' $url $hash $path

if (Get-Command winget -ErrorAction SilentlyContinue) {
    Write-Host "winget $(winget --version)"
    $output = winget validate --manifest $dir | Out-String
    $code = $LASTEXITCODE
    Write-Host $output
    # APPINSTALLER_CLI_ERROR_MANIFEST_VALIDATION_WARNING (0x8A150028): valid, with warnings. A winget
    # older than the manifests' schema warns that their schema link isn't the newest one it knows;
    # that warning alone is accepted. Any other warning or error fails the check.
    $warnings = @($output -split '\r?\n' | Where-Object { $_ -match '^Manifest Warning:' })
    $other = @($warnings | Where-Object { $_ -notmatch 'schema header URL does not match the expected pattern' })
    if ($code -eq -1978335192 -and $warnings.Count -gt 0 -and $other.Count -eq 0) {
        Write-Host 'winget validate: valid; only the schema-link warning of an older winget.'
    } elseif ($code -ne 0) {
        throw "winget validate failed ($code)"
    }
} else {
    Write-Host 'winget is not installed on this runner; wingetcreate validates when it submits.'
}
# Every check passed. Exit 0 explicitly: the step otherwise exits with the last native command's
# code, which is winget's warning code when that warning was accepted.
exit 0
