<#
.SYNOPSIS
    Builds Better Ambience and puts the setup file and the portable version next to this script.
.DESCRIPTION
    Missing build tools are installed with winget, after asking you.
.PARAMETER Version
    The version number of the build, such as 1.2.3.
#>
[CmdletBinding()]
param([ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version = '0.1.0')

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$root = $PSScriptRoot
$settings = Join-Path $root 'apps\settings'
$tauri = Join-Path $settings 'src-tauri'
$setup = Join-Path $root 'Better-Ambience-setup.exe'
$zip = Join-Path $root 'Better-Ambience-portable.zip'

function Invoke-Native([string]$Program, [string[]]$Arguments) {
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Program failed with exit code $LASTEXITCODE." }
}

function Update-Path {
    $folders = @(
        [Environment]::GetEnvironmentVariable('Path', 'Machine')
        [Environment]::GetEnvironmentVariable('Path', 'User')
        "$env:USERPROFILE\.cargo\bin"
        "$env:LOCALAPPDATA\Microsoft\WinGet\Links"
    )
    $env:Path = "$env:Path;$($folders -join ';')"
}

function Test-Tool([string]$Name) { [bool](Get-Command $Name -ErrorAction SilentlyContinue) }

function Test-BuildTools {
    $vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
    if (-not (Test-Path $vswhere)) { return $false }
    [bool](& $vswhere -latest -products * -property installationPath `
            -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64)
}

function Install-MissingTools {
    Update-Path
    $missing = @()
    if (-not (Test-Tool 'cargo')) { $missing += @{ Name = 'Rust'; Id = 'Rustlang.Rustup' } }
    if (-not (Test-Tool 'npm')) { $missing += @{ Name = 'Node.js'; Id = 'OpenJS.NodeJS.LTS' } }
    if (-not (Test-Tool 'protoc')) {
        $missing += @{ Name = 'Protocol Buffers compiler'; Id = 'Google.Protobuf' }
    }
    if (-not (Test-BuildTools)) {
        $missing += @{
            Name     = 'Visual Studio Build Tools (several GB)'
            Id       = 'Microsoft.VisualStudio.2022.BuildTools'
            Override = '--passive --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended'
        }
    }
    if (-not $missing) { return }

    Write-Host 'These free tools are needed for the build and are missing:'
    $missing | ForEach-Object { Write-Host "  - $($_.Name)" }
    if ((Read-Host 'Install them now? [y/N]') -notmatch '^[yj]') { throw 'The build tools are missing.' }
    foreach ($tool in $missing) {
        $arguments = @('install', '--id', $tool.Id, '--exact', '--source', 'winget')
        if ($tool.Override) { $arguments += @('--override', $tool.Override) }
        Invoke-Native 'winget' $arguments
    }
    Update-Path
}

function Save-JavaScriptLicenses {
    $packages = 'svelte', '@tauri-apps/api', '@tauri-apps/plugin-dialog'
    $texts = foreach ($package in $packages) {
        $folder = Join-Path $settings "node_modules\$package"
        "==== $package ===="
        Get-ChildItem $folder -File | Where-Object Name -Match '^LICENSE' | Sort-Object Name |
            ForEach-Object { Get-Content $_.FullName -Raw -Encoding UTF8 }
    }
    $texts | Set-Content (Join-Path $root 'licenses\THIRD_PARTY_JAVASCRIPT.txt') -Encoding UTF8
}

Install-MissingTools

# Build files take several gigabytes, so they stay out of folders that are synchronised or backed up.
if (-not $env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = Join-Path $env:TEMP 'better-ambience-build' }
$target = Join-Path $env:CARGO_TARGET_DIR 'release'
$env:BETTER_AMBIENCE_VERSION = $Version
# Keeps the name of your Windows account out of the programs.
$env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=~"

Push-Location $root
try {
    Write-Host 'Building the background player ...'
    Invoke-Native 'cargo' @('build', '--release', '--locked', '--package', 'ambience-service')
    $service = Join-Path $target 'better-ambience-service.exe'
    New-Item -ItemType Directory -Force (Join-Path $tauri 'binaries') | Out-Null
    # Tauri expects the target name in the file name and removes it in the installer.
    Copy-Item $service (Join-Path $tauri 'binaries\better-ambience-service-x86_64-pc-windows-msvc.exe')

    Write-Host 'Building the settings app and the installer ...'
    Set-Location $settings
    Invoke-Native 'npm' @('ci', '--no-fund', '--no-audit')
    Save-JavaScriptLicenses
    $override = Join-Path $env:CARGO_TARGET_DIR 'version.json'
    [IO.File]::WriteAllText($override, "{ `"version`": `"$Version`" }")
    Invoke-Native 'npm' @('run', 'tauri', '--', 'build', '--config', $override)
}
finally { Pop-Location }

$portable = Join-Path $env:CARGO_TARGET_DIR 'portable\Better Ambience'
if (Test-Path $portable) { Remove-Item $portable -Recurse -Force }
New-Item -ItemType Directory -Force $portable | Out-Null
Copy-Item $service, (Join-Path $target 'better-ambience.exe') $portable
Copy-Item (Join-Path $root 'licenses') $portable -Recurse
Copy-Item (Join-Path $root 'LICENSE') (Join-Path $portable 'licenses\BETTER_AMBIENCE_LICENSE.txt')
Compress-Archive $portable $zip -Force
Copy-Item (Join-Path $target "bundle\nsis\Better Ambience_${Version}_x64-setup.exe") $setup -Force

Write-Host ''
Write-Host 'Done. These files are ready:'
Write-Host "  $setup"
Write-Host "  $zip"
