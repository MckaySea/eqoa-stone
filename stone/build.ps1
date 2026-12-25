# Builds the Stone UI as it goes out: the game's zip, the launcher, the source, the
# checksums and stone.txt, all in target\release-files. GitHub runs this very file.
#
#   powershell -ExecutionPolicy Bypass -File stone\build.ps1 [-Version 2026.12.25] [-SkipTests]
#
# Nothing leaves this computer. It stops if a test fails, if the game could update itself
# from the official client, or if this computer's user name is anywhere in what it made.
param([string]$Version = "", [switch]$SkipTests)
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
Set-Location $repo
if (-not $Version) { $Version = (Get-Date).ToUniversalTime().ToString('yyyy.MM.dd') }
if ($Version -notmatch '^[0-9A-Za-z.\-]{1,30}$') { throw "a version is letters, digits, dots and dashes: $Version" }
$out = Join-Path $repo 'target\release-files'

# a program from here never follows the official release
foreach ($v in 'EQOA_UPDATE_CHANNEL', 'EQOA_BUILD_COMMIT') { Remove-Item "Env:$v" -ErrorAction SilentlyContinue }
# where it was built is not said in it, and nothing has to be installed beside it
# (Microsoft's C runtime is in the programs)
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
$rustupHome = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path $env:USERPROFILE '.rustup' }
$flags = @("--remap-path-prefix=$repo=stone-ui", "--remap-path-prefix=$cargoHome=cargo", "--remap-path-prefix=$rustupHome=rustup", '-C', 'target-feature=+crt-static')
$sep = [string][char]0x1f
$env:CARGO_TERM_COLOR = 'never'

function Run([string]$what, [string[]]$with) {
    Write-Host "== $what"
    $old = $ErrorActionPreference; $ErrorActionPreference = 'Continue'
    & cargo @with 2>&1 | ForEach-Object { "$_" }
    $code = $LASTEXITCODE; $ErrorActionPreference = $old
    if ($code -ne 0) { throw "$what failed" }
}

$env:CARGO_ENCODED_RUSTFLAGS = $flags -join $sep
Run 'the game' @('build', '--locked', '--release', '-p', 'eqoa')
if (-not $SkipTests) { Run "the game's tests" @('test', '--locked', '--release', '-p', 'eqoa', '--bin', 'eqoa') }

$launcher = @('--locked', '--release', '--manifest-path', 'stone/launcher/Cargo.toml', '--target-dir', 'target/launcher')
Run 'the launcher' (@('build') + $launcher)
if (-not $SkipTests) { Run "the launcher's tests" (@('test') + $launcher) }
Remove-Item Env:CARGO_ENCODED_RUSTFLAGS

if (Test-Path $out) { Remove-Item -Recurse -Force $out }
$box = Join-Path $out 'box'
New-Item -ItemType Directory -Force "$box\licenses" | Out-Null
Copy-Item 'target\release\eqoa.exe' $box
Copy-Item 'target\launcher\release\EQOA-Stone-UI-Launcher.exe' $out
$commit = (git rev-parse HEAD).Trim()
$text = @{ 'README.txt' = 'stone\README.txt'; 'LICENSE.txt' = 'LICENSE'; 'NOTICE.txt' = 'NOTICE' }
foreach ($k in $text.Keys) {
    $s = [IO.File]::ReadAllText((Join-Path $repo $text[$k])).Replace("`r`n", "`n").Replace('{version}', $Version).Replace('{commit}', $commit).Replace("`n", "`r`n")
    [IO.File]::WriteAllText("$box\$k", $s)
}
Copy-Item 'crates\eqoa\src\skin\*-OFL.txt' "$box\licenses"
Copy-Item 'stone\licenses\*' "$box\licenses"

# ---- what must not be in it
foreach ($f in "$box\eqoa.exe", "$out\EQOA-Stone-UI-Launcher.exe") {
    $bytes = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes($f))
    foreach ($bad in @($env:USERNAME, $env:COMPUTERNAME) | Where-Object { $_ -and $_.Length -gt 3 }) {
        if ($bytes.IndexOf($bad, [StringComparison]::OrdinalIgnoreCase) -ge 0) { throw "$(Split-Path -Leaf $f) has the name '$bad' in it" }
    }
    if ($bytes -match '[A-Za-z]:\\Users\\') { throw "$(Split-Path -Leaf $f) says where it was built" }
}
$game = Get-ChildItem -Recurse -File $box | Where-Object { $_.Extension -match '^\.(iso|bin|esf|csf|opt)$' }
if ($game) { throw "game data or settings in the zip: $($game.Name)" }

Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = "$out\EQOA-Stone-UI-Game.zip"
$z = [IO.Compression.ZipFile]::Open($zip, 'Create')
foreach ($f in Get-ChildItem -Recurse -File $box) {
    $name = $f.FullName.Substring($box.Length + 1).Replace('\', '/')
    [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($z, $f.FullName, $name, 'Optimal')
}
$z.Dispose()
Remove-Item -Recurse -Force $box
# the source this very build is from (the licence asks for it)
git archive --format=zip --prefix=eqoa-stone-ui/ -o "$out\EQOA-Stone-UI-Source.zip" HEAD
if ($LASTEXITCODE -ne 0) { throw 'the source could not be packed' }

$sum = { param($f) (Get-FileHash -Algorithm SHA256 "$out\$f").Hash.ToLower() }
$size = { param($f) (Get-Item "$out\$f").Length }
$own = ([regex]'(?m)^version = "([^"]+)"').Match([IO.File]::ReadAllText("$repo\stone\launcher\Cargo.toml")).Groups[1].Value
$lines = @("version $Version", "game EQOA-Stone-UI-Game.zip $(& $sum 'EQOA-Stone-UI-Game.zip') $(& $size 'EQOA-Stone-UI-Game.zip')", "launcher $own EQOA-Stone-UI-Launcher.exe $(& $sum 'EQOA-Stone-UI-Launcher.exe') $(& $size 'EQOA-Stone-UI-Launcher.exe')")
[IO.File]::WriteAllText("$out\stone.txt", ($lines -join "`n") + "`n")
$sums = foreach ($f in 'EQOA-Stone-UI-Launcher.exe', 'EQOA-Stone-UI-Game.zip', 'EQOA-Stone-UI-Source.zip') { "$(& $sum $f)  $f" }
[IO.File]::WriteAllText("$out\SHA256SUMS.txt", ($sums -join "`n") + "`n")
Get-ChildItem $out | Select-Object Name, Length | Format-Table -AutoSize | Out-String | Write-Host
Write-Host "Stone UI $Version is in $out"
