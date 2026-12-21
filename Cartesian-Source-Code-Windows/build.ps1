# Builds dist\Asymptote.exe from the Rust source, or dist\Cartesian.exe (Further Maths) with -Cartesian.
# Needs Rust (x86_64-pc-windows-gnu); nothing is downloaded.
param([switch]$Cartesian = $true, [switch]$Test)
$ErrorActionPreference = 'Stop'; Add-Type -AssemblyName System.Drawing
$root = $PSScriptRoot; $name = if ($Cartesian) { 'Cartesian' } else { 'Asymptote' }
$out = Join-Path $root "dist\$name.exe"
$more = if ($Cartesian) { '--features', 'fm', '--target-dir', 'target\fm' } else { @() }; $made = if ($Cartesian) { 'target\fm' } else { 'target' }
# tile, dashes, curve
$ink = if ($Cartesian) { (12, 74, 52), (143, 208, 174), (255, 209, 102) } else { (22, 50, 92), (150, 190, 225), (255, 214, 64) }
$ink = $ink | ForEach-Object { [System.Drawing.Color]::FromArgb($_[0], $_[1], $_[2]) }
$cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
if (-not (Test-Path $cargo)) { $cargo = (Get-Command cargo).Source }
$env:Path = "$(Split-Path $cargo);$env:Path"
New-Item -ItemType Directory -Force (Join-Path $root 'dist') | Out-Null
# Draw the app icon: a curve closing in on its asymptote, or for Cartesian a curve through a pair of axes.
$pngs = @()
foreach ($s in 16, 24, 32, 48, 64, 128, 256) {
    $bmp = New-Object System.Drawing.Bitmap $s, $s
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = 'AntiAlias'
    $g.Clear([System.Drawing.Color]::Transparent)
    $r = [float]($s * 0.2); $e = [float]($s - 1)
    $path = New-Object System.Drawing.Drawing2D.GraphicsPath
    $path.AddArc(0, 0, $r * 2, $r * 2, 180, 90); $path.AddArc($e - $r * 2, 0, $r * 2, $r * 2, 270, 90)
    $path.AddArc($e - $r * 2, $e - $r * 2, $r * 2, $r * 2, 0, 90); $path.AddArc(0, $e - $r * 2, $r * 2, $r * 2, 90, 90)
    $path.CloseFigure()
    $g.FillPath((New-Object System.Drawing.SolidBrush $ink[0]), $path)
    $dash = New-Object System.Drawing.Pen $ink[1], ([float][Math]::Max(1, $s * 0.035))
    if ($Cartesian) {
        # the same shapes as rust\ui\icon-fm.svg, which is drawn on a 64 by 64 grid
        $u = $s / 64; $g.DrawLine($dash, [float](8 * $u), [float](47 * $u), [float](56 * $u), [float](47 * $u)); $g.DrawLine($dash, [float](18 * $u), [float](8 * $u), [float](18 * $u), [float](56 * $u))
        $bend = New-Object System.Drawing.Drawing2D.GraphicsPath; $bend.AddBeziers([System.Drawing.PointF[]]((10, 53), (22, 53), (25, 14), (35, 14), (45, 14), (44, 37), (56, 30) | ForEach-Object { New-Object System.Drawing.PointF ([float]($_[0] * $u)), ([float]($_[1] * $u)) })); $bend.Flatten($null, 0.05); $pts = $bend.PathPoints
    } else {
        if ($s -ge 32) { $dash.DashStyle = 'Dash' }
        $g.DrawLine($dash, [float]($s * 0.12), [float]($s * 0.24), [float]($s * 0.88), [float]($s * 0.24))
        $pts = 0..24 | ForEach-Object { $t = $_ / 24; New-Object System.Drawing.PointF ([float]($s * (0.16 + 0.70 * $t))), ([float]($s * (0.30 + 0.56 * [Math]::Exp(-4.2 * $t)))) }
    }
    $pen = New-Object System.Drawing.Pen $ink[2], ([float][Math]::Max(1.6, $s * 0.085))
    $pen.StartCap = 'Round'; $pen.EndCap = 'Round'; $pen.LineJoin = 'Round'
    $g.DrawLines($pen, [System.Drawing.PointF[]]$pts)
    $g.Dispose()
    $ms = New-Object IO.MemoryStream; $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png); $pngs += , @($s, $ms.ToArray())
}
$ico = Join-Path $root "src\native\$(if ($Cartesian) { 'app-fm' } else { 'app' }).ico"
$fs = New-Object IO.BinaryWriter ([IO.File]::Create($ico))
$fs.Write([uint16]0); $fs.Write([uint16]1); $fs.Write([uint16]$pngs.Count)
$off = 6 + 16 * $pngs.Count
foreach ($p in $pngs) {
    $d = if ($p[0] -eq 256) { 0 } else { $p[0] }
    $fs.Write([byte]$d); $fs.Write([byte]$d); $fs.Write([byte]0); $fs.Write([byte]0); $fs.Write([uint16]1); $fs.Write([uint16]32)
    $fs.Write([uint32]$p[1].Length); $fs.Write([uint32]$off); $off += $p[1].Length
}
foreach ($p in $pngs) { $fs.Write([byte[]]$p[1]) }
$fs.Close()

Push-Location (Join-Path $root 'rust')
try {
    if ($Test) { & $cargo test --offline --profile quick @more; if ($LASTEXITCODE -ne 0) { throw 'A test failed' } }
    & $cargo build --release --offline @more; if ($LASTEXITCODE -ne 0) { throw 'Build failed' }
    Copy-Item "$made\release\asymptote.exe" $out -Force
} finally { Pop-Location }

# Add the icon, version details and manifest to the finished program.
Add-Type @"
using System; using System.ComponentModel; using System.Runtime.InteropServices;
public static class Res {
    [DllImport("kernel32", CharSet = CharSet.Unicode, SetLastError = true)] static extern IntPtr BeginUpdateResource(string f, bool del);
    [DllImport("kernel32", SetLastError = true)] static extern bool UpdateResource(IntPtr h, IntPtr type, IntPtr name, ushort lang, byte[] d, int n);
    [DllImport("kernel32", SetLastError = true)] static extern bool EndUpdateResource(IntPtr h, bool discard);
    public static IntPtr Open(string f) { var h = BeginUpdateResource(f, false); if (h == IntPtr.Zero) throw new Win32Exception(); return h; }
    public static void Put(IntPtr h, int type, int name, byte[] d) { if (!UpdateResource(h, (IntPtr)type, (IntPtr)name, 0x809, d, d.Length)) throw new Win32Exception(); }
    public static void Close(IntPtr h) { if (!EndUpdateResource(h, false)) throw new Win32Exception(); }
}
"@
function Get-Block([string]$Key, [byte[]]$Value, [int]$Type, [int]$Units, [byte[][]]$Children) {
    $s = New-Object IO.MemoryStream; $w = New-Object IO.BinaryWriter $s
    $w.Write([uint16]0); $w.Write([uint16]$Units); $w.Write([uint16]$Type); $w.Write([Text.Encoding]::Unicode.GetBytes($Key + "`0"))
    while ($s.Length % 4) { $w.Write([byte]0) }
    if ($Value) { $w.Write($Value) }
    foreach ($c in $Children) { while ($s.Length % 4) { $w.Write([byte]0) }; $w.Write($c) }
    $b = $s.ToArray(); [BitConverter]::GetBytes([uint16]$b.Length).CopyTo($b, 0); , $b
}
function Get-Text([string]$k, [string]$v) { , (Get-Block $k ([Text.Encoding]::Unicode.GetBytes($v + "`0")) 1 ($v.Length + 1) @()) }
$version = ([regex]'(?m)^version\s*=\s*"([\d.]+)"').Match([IO.File]::ReadAllText((Join-Path $root 'rust\Cargo.toml'))).Groups[1].Value
$n = [int[]]($version.Split('.') + 0); $hi = [uint32]($n[0] * 65536 + $n[1]); $lo = [uint32]($n[2] * 65536)
$fixed = New-Object IO.MemoryStream; $w = New-Object IO.BinaryWriter $fixed
foreach ($v in [uint32]4277077181, 65536, $hi, $lo, $hi, $lo, 63, 0, 262148, 1, 0, 0, 0) { $w.Write([uint32]$v) }
$strings = Get-Block '080904B0' $null 1 0 @((Get-Text 'FileDescription' $name), (Get-Text 'ProductName' $name), (Get-Text 'FileVersion' $version), (Get-Text 'ProductVersion' $version), (Get-Text 'OriginalFilename' "$name.exe"))
$info = Get-Block 'VS_VERSION_INFO' $fixed.ToArray() 0 52 @((Get-Block 'StringFileInfo' $null 1 0 @(, $strings)), (Get-Block 'VarFileInfo' $null 1 0 @(, (Get-Block 'Translation' ([byte[]](9, 8, 0xB0, 4)) 0 4 @()))))
$manifest = [Text.Encoding]::UTF8.GetBytes('<?xml version="1.0" encoding="UTF-8" standalone="yes"?><assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0"><assemblyIdentity type="win32" name="' + $name + '" version="' + $version + '.0" processorArchitecture="amd64"/><trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges><requestedExecutionLevel level="asInvoker" uiAccess="false"/></requestedPrivileges></security></trustInfo><compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application><supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/></application></compatibility><application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings><dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness></windowsSettings></application><dependency><dependentAssembly><assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="amd64" publicKeyToken="6595b64144ccf1df" language="*"/></dependentAssembly></dependency></assembly>')
$dir = New-Object IO.MemoryStream; $w = New-Object IO.BinaryWriter $dir
$w.Write([uint16]0); $w.Write([uint16]1); $w.Write([uint16]$pngs.Count)
$h = [Res]::Open($out); $id = 0
foreach ($p in $pngs) {
    $id++; [Res]::Put($h, 3, $id, [byte[]]$p[1]); $d = if ($p[0] -eq 256) { 0 } else { $p[0] }
    $w.Write([byte]$d); $w.Write([byte]$d); $w.Write([uint16]0); $w.Write([uint16]1); $w.Write([uint16]32); $w.Write([uint32]$p[1].Length); $w.Write([uint16]$id)
}
[Res]::Put($h, 14, 1, $dir.ToArray()); [Res]::Put($h, 16, 1, $info); [Res]::Put($h, 24, 1, $manifest); [Res]::Close($h)
# The soundtrack goes at the very end, where server.rs looks for it. music.ps1 makes it.
$pack = Join-Path $root 'dist\music\soundtrack.pack'
if (Test-Path $pack) { $to = [IO.File]::Open($out, 'Append'); $from = [IO.File]::OpenRead($pack); try { $from.CopyTo($to) } finally { $from.Close(); $to.Close() } } else { 'No soundtrack: run music.ps1 first to add it.' }
"Built $out ($([math]::Round((Get-Item $out).Length / 1KB)) KB), version $((Get-Item $out).VersionInfo.FileVersion)"