# Makes the folder to hand out, from the finished files in dist:
#   Windows\Asymptote-Setup.exe   the app again: named like this, it installs itself (for the current user, no password)
#   Windows\Asymptote.exe         the app on its own, with nothing to install
#   Web\index.html                the web version, with its folders app and music beside it
# -Cartesian does the same for the Further Maths app. -To chooses the folder. -Build builds everything first.
param([string]$To, [switch]$Cartesian = $true, [switch]$Build)
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot; $name = if ($Cartesian) { 'Cartesian' } else { 'Asymptote' }; $which = @{ Cartesian = $Cartesian }
if (-not $To) { $To = Join-Path $root $(if ($Cartesian) { 'release\Cartesian' } else { 'release' }) }
if ($Build) { & (Join-Path $root 'build.ps1') @which -Test; & (Join-Path $root 'build-web.ps1') @which }
$app = Join-Path $root "dist\$name.exe"; $page = Join-Path $root "dist\web\$($name.ToLower())"
foreach ($f in $app, (Join-Path $page 'index.html'), (Join-Path $page 'app\engine.wasm')) { if (-not (Test-Path $f)) { throw "Missing $f. Run release.ps1 -Build." } }
if (-not (Get-Item $app).VersionInfo.ProductVersion) { throw "$app is not finished. Wait for build.ps1 to end." }
$win = Join-Path $To 'Windows'; $web = Join-Path $To 'Web'; $songs = Join-Path $web 'music'
New-Item -ItemType Directory -Force $win, $songs | Out-Null
Copy-Item $app $win -Force; Copy-Item $app (Join-Path $win "$name-Setup.exe") -Force
$old = Join-Path $win "$name-Setup.msi"; if (Test-Path $old) { Remove-Item $old -Force } # what came before 1.6.0
# app\ is replaced whole, so that nothing from an older version stays behind
$old = Join-Path $web 'app'; if (Test-Path $old) { Remove-Item $old -Recurse -Force }
Copy-Item (Join-Path $page 'app') $web -Recurse -Force; foreach ($f in 'index.html', 'sw.js', 'manifest.webmanifest') { Copy-Item (Join-Path $page $f) $web -Force }
Copy-Item (Join-Path $root 'dist\music\*.webm') $songs -Force
$guide = [IO.File]::ReadAllText((Join-Path $root 'src\read-me.txt'))
if ($Cartesian) { $guide = $guide.Replace('ASYMPTOTE', 'CARTESIAN').Replace('Asymptote', 'Cartesian').Replace('A-level Maths', 'A-level Further Maths') }
[IO.File]::WriteAllText((Join-Path $To 'Read me.txt'), $guide, (New-Object Text.UTF8Encoding $true))
Get-ChildItem $win, $web -File | ForEach-Object { "$($_.Directory.Name)\$($_.Name)  $([math]::Round($_.Length / 1KB)) KB" }
"App files: $((Get-ChildItem (Join-Path $web 'app') -Recurse -File).Count). Music files: $((Get-ChildItem $songs -File).Count)"
