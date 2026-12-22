# Builds the web version as a folder: index.html, with app\ (styles, scripts, the engine) and music\ beside it.
# It opens straight from the folder, or from any website. -Cartesian builds the Further Maths app.
#   dist\web\asymptote\index.html   or   dist\web\cartesian\index.html
# Needs Rust with its web target: rustup target add wasm32-unknown-unknown
# -Quick keeps the engine from the last build and only brings the screens up to date.
param([switch]$Cartesian = $true, [switch]$Quick)
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot; $ui = Join-Path $root 'rust\ui'; $utf = New-Object Text.UTF8Encoding $false
$id = if ($Cartesian) { 'cartesian' } else { 'asymptote' }; $name = if ($Cartesian) { 'Cartesian' } else { 'Asymptote' }
$cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
if (-not (Test-Path $cargo)) { $cargo = (Get-Command cargo).Source }
$env:Path = "$(Split-Path $cargo);$env:Path"
$more = if ($Cartesian) { '--features', 'fm', '--target-dir', 'target\fm' } else { @() }
Push-Location (Join-Path $root 'rust')
try { if (-not $Quick) { & $cargo build -p web --target wasm32-unknown-unknown --release --offline @more; if ($LASTEXITCODE -ne 0) { throw 'Build failed' } } } finally { Pop-Location }

$out = Join-Path $root "dist\web\$id"; $app = Join-Path $out 'app'
if (Test-Path $app) { Remove-Item $app -Recurse -Force }
New-Item -ItemType Directory -Force (Join-Path $app 'js'), (Join-Path $app 'css') | Out-Null
function Read-Text($f) { [IO.File]::ReadAllText((Join-Path $ui $f)) }
function Save-Text($f, $t) { [IO.File]::WriteAllText((Join-Path $app $f), $t, $utf) }

# The engine, twice: as it is for websites, and packed inside a script for opening from a folder.
$target = if ($Cartesian) { 'target\fm' } else { 'target' }
$wasm = [IO.File]::ReadAllBytes((Join-Path $root "rust\$target\wasm32-unknown-unknown\release\web.wasm"))
[IO.File]::WriteAllBytes((Join-Path $app 'engine.wasm'), $wasm)
$packed = New-Object IO.MemoryStream
$zip = New-Object IO.Compression.GZipStream($packed, [IO.Compression.CompressionLevel]::Optimal); $zip.Write($wasm, 0, $wasm.Length); $zip.Dispose()
Save-Text 'engine.js' ("window.PACKED='" + [Convert]::ToBase64String($packed.ToArray()) + "';")

# index.html is the one list of styles and scripts. Each is copied as it is; only whole-line comments are taken out.
$page = Read-Text 'index.html'; $names = [regex]::Matches($page, '(?:href|src)="/((?:css|js)/[\w-]+\.(?:css|js))"') | ForEach-Object { $_.Groups[1].Value }
foreach ($f in @($names) + 'js/web.js') {
    $t = Read-Text $f
    if ($f -eq 'css/font.css') { $t = $t.Replace('url("/math.ttf")', 'url(data:font/ttf;base64,' + [Convert]::ToBase64String([IO.File]::ReadAllBytes((Join-Path $ui 'math.ttf'))) + ')') } # a page opened from a folder may not load a font file
    if ($f -eq 'js/accounts.js') { $t = $t -replace "(googleId|googleSecret): '[^']*'", "`$1: ''" } # only the Windows version uses these
    if ($t.Contains('"/math.ttf"') -or $t.Contains("'/icon.svg'")) { throw "$f uses an address that only the Windows version has" }
    if ($f.EndsWith('.js')) { $t = ($t -split "`n" | Where-Object { $_ -notmatch '^\s*//' }) -join "`n" }
    Save-Text $f.Replace('/', '\') $t
}
$icon = Read-Text $(if ($Cartesian) { 'icon-fm.svg' } else { 'icon.svg' }); Save-Text 'icon.svg' $icon
Copy-Item (Join-Path $root "src\rpc\$id") (Join-Path $app 'rpc') -Recurse # what Discord shows beside the Windows app's status
$dark = if ($Cartesian) { '#0b1a14' } else { '#111723' }; $theme = if ($Cartesian) { 'cartesian' } else { 'paper' }
Save-Text 'early.js' "if(location.protocol!=='file:')window.EARLY=fetch('app/engine.wasm?MARK');try{var l=localStorage.getItem('$id-look')||'system';document.documentElement.dataset.mode=l==='dark'||(l==='system'&&matchMedia('(prefers-color-scheme: dark)').matches)?'dark':'light'}catch(e){}"

# A mark that changes whenever any file does, so a browser never mixes two versions.
$sha = [Security.Cryptography.SHA256]::Create(); $all = New-Object IO.MemoryStream
foreach ($f in Get-ChildItem $app -Recurse -File | Sort-Object FullName) { $b = [IO.File]::ReadAllBytes($f.FullName); $all.Write($b, 0, $b.Length) }
$mark = (-join ($sha.ComputeHash($all.ToArray()) | ForEach-Object { $_.ToString('x2') })).Substring(0, 10)

# The policy lets the page run the code beside it and nothing else: it can contact only Google's sign-in, save and Gemini addresses.
$policy = "default-src 'none'; script-src 'self' file: 'wasm-unsafe-eval'; style-src 'self' file: 'unsafe-inline'; img-src 'self' file: data: blob:; frame-src blob:; font-src data:; connect-src 'self' https://identitytoolkit.googleapis.com https://securetoken.googleapis.com https://firestore.googleapis.com https://generativelanguage.googleapis.com; media-src 'self' file:; manifest-src 'self'; worker-src 'self'; base-uri 'none'; form-action 'none'"
function Set-Part($from, $to) { if (-not $script:page.Contains($from)) { throw "index.html no longer contains: $from" }; $script:page = $script:page.Replace($from, $to) }
$tracks = @(Get-ChildItem (Join-Path $root 'dist\music') -Filter '*.webm' -ErrorAction SilentlyContinue).Count
Set-Part '<html lang="en-GB" data-ed="asymptote">' "<html lang=`"en-GB`" class=`"web`" data-ed=`"$id`" data-theme=`"$theme`" data-ost=`"$tracks`" data-packed=`"app/engine.js?$mark`">"
Set-Part 'Asymptote' $name; Set-Part '#111723' $dark
Set-Part 'initial-scale=1">' "initial-scale=1`">`n<meta http-equiv=`"Content-Security-Policy`" content=`"$policy`">`n<script src=`"app/early.js?$mark`"></script>"
Set-Part '<script defer src="/js/sound.js">' "<script defer src=`"/js/web.js`"></script>`n<script defer src=`"/js/sound.js`">"
$page = [regex]::Replace($page, '(href|src)="/((?:css|js)/[\w-]+\.(?:css|js)|icon\.svg)"', { param($m) "$($m.Groups[1].Value)=`"app/$($m.Groups[2].Value)?$mark`"" })
Save-Text 'early.js' ((Get-Content (Join-Path $app 'early.js') -Raw).TrimEnd().Replace('MARK', $mark)) # the engine starts downloading before anything else
[IO.File]::WriteAllText((Join-Path $out 'index.html'), $page, $utf)

# For websites: the app stays in the browser after one visit, and can be put on a home screen.
$list = @('./', "app/engine.wasm?$mark") + @([regex]::Matches($page, '(?:href|src)="(app/[^"]+)"') | ForEach-Object { $_.Groups[1].Value } | Select-Object -Unique)
[IO.File]::WriteAllText((Join-Path $out 'sw.js'), @"
// Keeps $name in the browser after the first visit. The page itself is always asked for first, so a new version is picked up at once.
const NOW = '$id-$mark', LIST = $(ConvertTo-Json $list -Compress);
addEventListener('install', e => e.waitUntil(caches.open(NOW).then(c => c.addAll(LIST)).then(() => skipWaiting())));
addEventListener('activate', e => e.waitUntil(caches.keys().then(k => Promise.all(k.filter(x => x.startsWith('$id-') && x !== NOW).map(x => caches.delete(x)))).then(() => clients.claim())));
addEventListener('fetch', e => {
  const u = new URL(e.request.url); if (e.request.method !== 'GET' || u.origin !== location.origin || u.pathname.includes('/music/')) return;
  if (e.request.mode === 'navigate') e.respondWith(fetch(e.request).then(r => { if (r.ok) { const c = r.clone(); caches.open(NOW).then(x => x.put('./', c)); } return r; }).catch(() => caches.match('./')));
  else if (u.pathname.includes('/app/')) e.respondWith(caches.match(e.request).then(r => r || fetch(e.request)));
});
"@.Replace("`r`n", "`n"), $utf)
[IO.File]::WriteAllText((Join-Path $out 'manifest.webmanifest'), (ConvertTo-Json ([ordered]@{ name = $name; short_name = $name; start_url = './'; display = 'standalone'; background_color = $dark; theme_color = $dark; icons = @(@{ src = "app/icon.svg?$mark"; sizes = 'any'; type = 'image/svg+xml' }) }) -Depth 4), $utf)
foreach ($f in Get-ChildItem $out -Recurse -File -Include *.js, *.html, *.css) { if ([IO.File]::ReadAllText($f.FullName) -match 'GOCSPX-[A-Za-z0-9_-]{20}') { throw 'The web version must not hold the Google client secret' } }
$music = Join-Path $out 'music'; if (-not (Test-Path $music) -and (Test-Path (Join-Path $root 'dist\music'))) { New-Item -ItemType Junction -Path $music -Target (Join-Path $root 'dist\music') | Out-Null } # so the built page can be tried here with its music
"Built dist\web\$id ({0} files in app, engine {1:N0} KB, {2:N0} KB packed, {3:N0} KB of styles and scripts)" -f (Get-ChildItem $app -Recurse -File).Count, ($wasm.Length / 1KB), ($packed.ToArray().Length / 1KB), ((Get-ChildItem (Join-Path $app 'js'), (Join-Path $app 'css') -File | Measure-Object Length -Sum).Sum / 1KB)