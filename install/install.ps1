<#
.SYNOPSIS
Installs tmdu on Windows (spec 16 §3).

.DESCRIPTION
Downloads the release zip and SHA256SUMS over HTTPS, checks the zip's checksum, extracts tmdu.exe
to %LOCALAPPDATA%\Programs\tmdu (or -InstallDir), and adds that folder to your user PATH if it
isn't there. Never needs administrator rights. Works in Windows PowerShell 5.1 and PowerShell 7.

  powershell -ExecutionPolicy Bypass -c "irm https://github.com/richarddlarson/tmdu/releases/latest/download/install.ps1 | iex"
  .\install.ps1 [-Version X.Y.Z] [-InstallDir DIR]
#>
param(
    [string]$Version = "",
    [string]$InstallDir = ""
)

# Everything runs in a script block, so that when the script is piped to `iex` its settings don't
# stay in the caller's session, and an error stops the install without closing the window.
& {
    param([string]$Version, [string]$InstallDir)
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    Set-StrictMode -Version 3.0
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

    $repo = 'richarddlarson/tmdu'
    if (-not $InstallDir) { $InstallDir = Join-Path $env:LOCALAPPDATA 'Programs\tmdu' }

    # The machine's own architecture, also when PowerShell runs as x64 under emulation on ARM64.
    $native = (Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Environment').PROCESSOR_ARCHITECTURE
    switch ($native) {
        'ARM64' { $arch = 'aarch64' }
        'AMD64' { $arch = 'x86_64' }
        default { throw "install.ps1: no tmdu build for $native Windows; see https://github.com/$repo#install" }
    }

    # TMDU_INSTALL_FROM (a folder holding the release files) is for testing the script against a
    # release that isn't published yet.
    $from = $env:TMDU_INSTALL_FROM
    function Get-ReleaseFile([string]$Url, [string]$Path) {
        if ($from) {
            Copy-Item (Join-Path $from ($Url -split '/')[-1]) $Path
        } else {
            Invoke-WebRequest -UseBasicParsing -Uri $Url -OutFile $Path
        }
    }

    $Version = $Version -replace '^v', ''
    if (-not $Version) {
        if ($from) { throw 'install.ps1: TMDU_INSTALL_FROM needs -Version' }
        $tag = (Invoke-RestMethod -UseBasicParsing "https://api.github.com/repos/$repo/releases/latest").tag_name
        $Version = $tag -replace '^v', ''
    }

    $zip = "tmdu-$Version-$arch-windows.zip"
    $base = "https://github.com/$repo/releases/download/v$Version"
    $tmp = Join-Path ([IO.Path]::GetTempPath()) ("tmdu-install-" + [guid]::NewGuid())
    New-Item -ItemType Directory $tmp | Out-Null
    try {
        Write-Host "Downloading tmdu $Version for $arch Windows..."
        Get-ReleaseFile "$base/$zip" (Join-Path $tmp $zip)
        Get-ReleaseFile "$base/SHA256SUMS" (Join-Path $tmp 'SHA256SUMS')

        $expected = $null
        foreach ($line in Get-Content (Join-Path $tmp 'SHA256SUMS')) {
            $fields = $line -split '\s+', 2
            if ($fields.Count -eq 2 -and $fields[1].TrimStart('*') -eq $zip) { $expected = $fields[0] }
        }
        if (-not $expected) { throw "install.ps1: SHA256SUMS has no entry for $zip" }
        $actual = (Get-FileHash -Algorithm SHA256 (Join-Path $tmp $zip)).Hash
        if ($actual -ne $expected) {
            throw "install.ps1: checksum mismatch for ${zip}: expected $expected, got $actual"
        }

        Expand-Archive (Join-Path $tmp $zip) -DestinationPath $tmp
        New-Item -ItemType Directory -Force $InstallDir | Out-Null
        Copy-Item -Force (Join-Path $tmp "tmdu-$Version-$arch-windows\tmdu.exe") (Join-Path $InstallDir 'tmdu.exe')
    } finally {
        Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
    }

    Write-Host "Installed tmdu $Version to $InstallDir\tmdu.exe (checksum verified)."
    $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    $entries = @($userPath -split ';' | Where-Object { $_ })
    if ($entries -notcontains $InstallDir) {
        [Environment]::SetEnvironmentVariable('Path', (($entries + $InstallDir) -join ';'), 'User')
        $env:Path = "$env:Path;$InstallDir"
        Write-Host "Added $InstallDir to your user PATH. Terminals opened from now on will find tmdu."
    }
    Write-Host ""
    Write-Host "To uninstall: delete $InstallDir and remove it from your user PATH"
    Write-Host "(Settings > System > About > Advanced system settings > Environment Variables)."
} $Version $InstallDir
