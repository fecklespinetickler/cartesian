# Draws the app's own maths font from src\font\glyphs.txt and writes rust\ui\math.ttf. Run it after changing a letter.
$ErrorActionPreference = 'Stop'
$rustc = Join-Path $env:USERPROFILE '.cargo\bin\rustc.exe'; if (-not (Test-Path $rustc)) { $rustc = (Get-Command rustc).Source }
$work = Join-Path $PSScriptRoot 'rust\target\font'; New-Item -ItemType Directory -Force $work | Out-Null
& $rustc --edition 2021 -O -A warnings -o (Join-Path $work 'font.exe') (Join-Path $PSScriptRoot 'src\font\font.rs'); if ($LASTEXITCODE -ne 0) { throw 'The font program did not build' }
& (Join-Path $work 'font.exe') (Join-Path $PSScriptRoot 'rust\ui\math.ttf'); if ($LASTEXITCODE -ne 0) { throw 'The font was not written' }
