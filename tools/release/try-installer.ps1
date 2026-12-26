# Installs the built setup file, checks that the player runs, and removes everything again.
# Made for the build server. It ends a running player and removes an installed Better Ambience.
$ErrorActionPreference = 'Stop'

function Assert([bool]$Condition, [string]$What) {
    if (-not $Condition) { throw "Failed: $What" }
    Write-Host "ok: $What"
}

$setup = Get-Item (Join-Path $PSScriptRoot '..\..\Better-Ambience-setup.exe')
$folder = Join-Path $env:LOCALAPPDATA 'Better Ambience'

$process = Start-Process $setup -ArgumentList '/S' -PassThru -Wait
Assert ($process.ExitCode -eq 0) 'the setup finishes'
foreach ($file in 'better-ambience.exe', 'better-ambience-service.exe', 'licenses\BETTER_AMBIENCE_LICENSE.txt',
    'licenses\STAR_CITIZEN_SDK_LICENSE.txt',
    'licenses\THIRD_PARTY_RUST_player.html', 'licenses\THIRD_PARTY_RUST_settings.html',
    'licenses\THIRD_PARTY_JAVASCRIPT.txt') {
    Assert (Test-Path (Join-Path $folder $file)) "$file is installed"
}

$player = Start-Process (Join-Path $folder 'better-ambience-service.exe') -PassThru
Start-Sleep -Seconds 3
Assert (-not $player.HasExited) 'the player keeps running'
Assert ($player.MainWindowHandle -eq 0) 'the player has no window'
$pipes = [IO.Directory]::GetFiles('\\.\pipe\') | Where-Object { $_ -like '*better-ambience-*' }
Assert ([bool]$pipes) 'the player can be reached'

# An update ends the player, replaces the files and starts the player again. Waiting with -Wait
# would include that player.
$update = Start-Process $setup -ArgumentList '/S', '/UPDATE' -PassThru
$null = $update.Handle
Assert ($update.WaitForExit(60000) -and $update.ExitCode -eq 0) 'the update finishes'
Assert ($player.WaitForExit(5000)) 'the update ends the player'
$player = Get-Process 'better-ambience-service' -ErrorAction SilentlyContinue
Assert ([bool]$player) 'the player runs again'

$process = Start-Process (Join-Path $folder 'uninstall.exe') -ArgumentList '/S' -PassThru -Wait
# The uninstaller continues as a copy of itself, so its files disappear a moment later.
foreach ($attempt in 1..30) {
    if (-not (Test-Path (Join-Path $folder 'better-ambience.exe'))) { break }
    Start-Sleep -Seconds 1
}
Assert (-not (Test-Path (Join-Path $folder 'better-ambience.exe'))) 'the uninstaller removes the app'
Assert ($player.WaitForExit(5000)) 'the uninstaller ends the player'
