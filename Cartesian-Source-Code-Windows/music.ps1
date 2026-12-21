# Takes the sound out of a folder of videos and puts it in dist\music, ready for build.ps1 and build-web.ps1.
# The videos are only read. Nothing is re-encoded and nothing is downloaded.
param([string]$From = (Join-Path ([Environment]::GetFolderPath('MyVideos')) 'music'))
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot; $out = Join-Path $root 'dist\music'; $tool = Join-Path $root 'dist\soundtrack.exe'
if (-not (Test-Path $From)) { throw "There is no folder called $From" }
New-Item -ItemType Directory -Force (Join-Path $root 'dist') | Out-Null
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
rustc --edition 2021 -O -C strip=symbols -o $tool (Join-Path $root 'src\music\soundtrack.rs'); if ($LASTEXITCODE -ne 0) { throw 'The converter did not build' }
if (Test-Path $out) { Get-ChildItem $out -File | Where-Object { $_.Name -match '^\d+\.webm$|^soundtrack\.pack$' } | Remove-Item }
& $tool $From $out; if ($LASTEXITCODE -ne 0) { throw 'The converter stopped' }
Remove-Item $tool
