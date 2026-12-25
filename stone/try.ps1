# Tries what stone\build.ps1 made, as a player would get it, with nothing on GitHub: a
# release served on this computer alone, and the launcher told to look there. The game is
# put in target\try, not where players have it. Its settings are your own.
$repo = Split-Path -Parent $PSScriptRoot
$files = Join-Path $repo 'target\release-files'
if (-not (Test-Path "$files\stone.txt")) { Write-Host 'Nothing built yet: run stone\build.ps1 first.'; Read-Host 'Enter closes this'; exit 1 }
$at = New-Object System.Net.Sockets.TcpListener ([Net.IPAddress]::Loopback, 0)
$at.Start(); $port = $at.LocalEndpoint.Port; $at.Stop()
$serve = Start-Process python -ArgumentList '-m', 'http.server', $port, '--bind', '127.0.0.1', '--directory', "`"$files`"" -WindowStyle Hidden -PassThru
try {
    Start-Sleep -Milliseconds 800
    $env:STONE_LAUNCHER_FEED = "http://127.0.0.1:$port/"
    $env:STONE_LAUNCHER_HOME = Join-Path $repo 'target\try'
    Start-Process "$files\EQOA-Stone-UI-Launcher.exe" -Wait:$false -PassThru | ForEach-Object { $_.WaitForExit() }
} finally { Stop-Process -Id $serve.Id -ErrorAction SilentlyContinue }
