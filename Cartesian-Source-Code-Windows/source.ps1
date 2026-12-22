# Copies one app's source code to a folder of its own: the Rust program, its screens, the build scripts and the guide.
# Asymptote's, or Cartesian's with -Cartesian. The folder builds that app without the other's.
# Left out: music, saves, finished programs, build files, and the Google client secret.
param([Parameter(Mandatory)][string]$To, [switch]$Cartesian = $true)
$ErrorActionPreference = 'Stop'; $root = $PSScriptRoot
if (Test-Path -LiteralPath $To) { if (@(Get-ChildItem -LiteralPath $To -Force).Count -and -not (Test-Path -LiteralPath (Join-Path $To 'rust\src\main.rs'))) { throw "$To already holds something else" } }
New-Item -ItemType Directory -Force $To | Out-Null
# what only the other app uses
$other = if ($Cartesian) { '^rust\\(src\\bank\\(?!fm_|mod\.rs)|lessons\\kinds\d\.txt|src\\course\\maths\.rs|src\\tests\\(engine|gauss|turing)\.rs|lessons\\maths\.txt|ui\\icon\.svg)|^src\\(native\\app\.ico$|rpc\\asymptote\\)' } else { '^rust\\(src\\bank\\fm_|src\\course\\further\.rs|src\\tests\\further\.rs|lessons\\(further|fkinds)|ui\\icon-fm\.svg)|^src\\(native\\app-fm\.ico$|rpc\\cartesian\\)' }
$skip = '\\(target[\w-]*|obj|bin)\\|\.(exe|dll|msi|wasm|webm|log)$'; $n = 0
foreach ($d in 'rust', 'src') { foreach ($f in Get-ChildItem (Join-Path $root $d) -Force | Where-Object { $_.Name -notlike 'target*' } | ForEach-Object { if ($_.PSIsContainer) { Get-ChildItem $_.FullName -Recurse -File -Force } else { $_ } }) { $rel = $f.FullName.Substring($root.Length + 1); if ($rel -match $other -or (('\' + $rel) -match $skip -and $f.Name -ne 'WebView2Loader.dll')) { continue }; $out = Join-Path $To $rel; New-Item -ItemType Directory -Force (Split-Path $out) | Out-Null; Copy-Item -LiteralPath $f.FullName $out -Force; $n++ } }
foreach ($f in Get-ChildItem $root -File | Where-Object { $_.Extension -in '.ps1', '.md', '.rules' }) { Copy-Item -LiteralPath $f.FullName $To -Force; $n++ }
$u = New-Object Text.UTF8Encoding $false
function Edit-Text($f, $from, $with) { $p = Join-Path $To $f; $t = [IO.File]::ReadAllText($p); if (-not $t.Contains($from)) { throw "$f no longer has: $from" }; [IO.File]::WriteAllText($p, $t.Replace($from, $with), $u) }
if ($Cartesian) { # its own folder builds Cartesian without being told to
    foreach ($f in 'build.ps1', 'build-web.ps1', 'release.ps1', 'source.ps1') { Edit-Text $f '[switch]$Cartesian = $true' '[switch]$Cartesian = $true = $true' }
    foreach ($f in 'rust\Cargo.toml', 'rust\web\Cargo.toml') { Edit-Text $f 'fm = []' "default = [""fm""]`nfm = []" }
}
$name, $not = if ($Cartesian) { 'Cartesian', 'Asymptote' } else { 'Asymptote', 'Cartesian' }
Edit-Text 'README.md' 'Both come from this one source.' "**This folder is $name's source and builds only $name.** The two apps share most of their code; the parts only $not uses are in its own folder, so skip the steps below that are for $not.$(if ($Cartesian) { ' The build scripts make Cartesian here without `-Cartesian`.' })`n`nBoth come from one source."
$a = Join-Path $To 'rust\ui\js\accounts.js'; [IO.File]::WriteAllText($a, ([IO.File]::ReadAllText($a) -replace "googleSecret: '[^']*'", "googleSecret: ''"), $u)
foreach ($f in Get-ChildItem -LiteralPath $To -Recurse -File | Where-Object { $_.Length -lt 5MB }) { if ([IO.File]::ReadAllText($f.FullName) -match 'GOCSPX-[A-Za-z0-9_-]{20}') { throw "A secret is still in $($f.Name)" } }
"$n source files in $To"