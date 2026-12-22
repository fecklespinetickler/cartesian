# Draws the pictures Discord shows beside what you are doing, from the app's own icons: src\rpc\asymptote and src\rpc\cartesian.
# build-web.ps1 puts them on the website, which is where Discord fetches them. Run this again only to change how they look.
$ErrorActionPreference = 'Stop'; Add-Type -AssemblyName PresentationCore, WindowsBase
$core = [IO.File]::ReadAllText((Join-Path $PSScriptRoot 'rust\ui\js\core.js'))
function Get-Icon($k) { $m = [regex]::Match($core, "[{ ]$k`: '(M[^']+)'"); if (-not $m.Success) { throw "No icon called $k" }; $m.Groups[1].Value }
$pics = [ordered]@{ home = 'home'; learn = 'learn'; map = 'course'; quiz = 'pen'; mock = 'mocks'; death = 'skull'; hades = 'flame'; test = 'quest'; past = 'folder'; game = 'play'; graph = 'wave'; stats = 'progress'; prize = 'rewards'; rest = 'moon'; friends = '' }
$people = 'M7.500 4a3 3 0 1 0 0 6 3 3 0 0 0 0-6M2 16.500c0-3 2.200-5 5.500-5s5.500 2 5.500 5M13 4.300a2.800 2.800 0 0 1 0 5.400M15 12c1.900.7 3 2.300 3 4.500'
function Get-Colour($h, $a = 255) { $c = [Windows.Media.ColorConverter]::ConvertFromString($h); [Windows.Media.Color]::FromArgb($a, $c.R, $c.G, $c.B) }
function New-Pen($h, $w, $a = 255, $dash) { $p = New-Object Windows.Media.Pen((New-Object Windows.Media.SolidColorBrush (Get-Colour $h $a)), $w); $p.StartLineCap = $p.EndLineCap = $p.DashCap = 'Round'; $p.LineJoin = 'Round'; if ($dash) { $p.DashStyle = New-Object Windows.Media.DashStyle([double[]]$dash, 0) }; $p }
function Save-Picture($file, $draw) {
    $v = New-Object Windows.Media.DrawingVisual; $d = $v.RenderOpen(); & $draw $d; $d.Close()
    $b = New-Object Windows.Media.Imaging.RenderTargetBitmap(512, 512, 96, 96, [Windows.Media.PixelFormats]::Pbgra32); $b.Render($v)
    $e = New-Object Windows.Media.Imaging.PngBitmapEncoder; $e.Frames.Add([Windows.Media.Imaging.BitmapFrame]::Create($b)); $s = [IO.File]::Create($file); $e.Save($s); $s.Dispose()
}
$all = New-Object Windows.Rect(0, 0, 512, 512)
foreach ($app in 'asymptote', 'cartesian') {
    $fm = $app -eq 'cartesian'; $to = Join-Path $PSScriptRoot "src\rpc\$app"; New-Item -ItemType Directory -Force $to | Out-Null
    # the lines of the app's own mark, on a 48 or 64 unit square
    $lines, $curve, $unit = if ($fm) { 'M-8 47H72M18 -8V72', 'M-8 53C22 53 25 14 35 14S44 37 72 22', 8 } else { 'M-4 11.5H52', 'M2 60C10 24 22 16 52 14', 10.667 }
    foreach ($k in $pics.Keys) {
        $c = if ($k -eq 'hades') { @{ a = '#4a070d'; b = '#0a0102'; line = '#8c1620'; curve = '#8c1620'; ink = '#ff4450' } } elseif ($k -eq 'death') { @{ a = '#2b2f39'; b = '#090a0d'; line = '#5a6070'; curve = '#5a6070'; ink = '#f1f3f8' } } elseif ($fm) { @{ a = '#12664a'; b = '#06281c'; line = '#8fd0ae'; curve = '#ffd166'; ink = '#ffffff' } } else { @{ a = '#24508c'; b = '#0c1d38'; line = '#96bee1'; curve = '#ffd640'; ink = '#ffffff' } }
        $icon = [Windows.Media.Geometry]::Parse($(if ($k -eq 'friends') { $people } else { Get-Icon $pics[$k] }))
        Save-Picture (Join-Path $to "$k.png") {
            param($d)
            $d.DrawRectangle((New-Object Windows.Media.LinearGradientBrush((Get-Colour $c.a), (Get-Colour $c.b), 60)), $null, $all)
            for ($i = 64; $i -lt 512; $i += 64) { $g = New-Pen $c.line 1.5 26; $d.DrawLine($g, (New-Object Windows.Point($i, 0)), (New-Object Windows.Point($i, 512))); $d.DrawLine($g, (New-Object Windows.Point(0, $i)), (New-Object Windows.Point(512, $i))) }
            $d.PushTransform((New-Object Windows.Media.ScaleTransform($unit, $unit)))
            $d.DrawGeometry($null, (New-Pen $c.line (12 / $unit) 90 $(if (-not $fm) { 3, 2.4 })), [Windows.Media.Geometry]::Parse($lines)); $d.DrawGeometry($null, (New-Pen $c.curve (20 / $unit) 105), [Windows.Media.Geometry]::Parse($curve)); $d.Pop()
            # the icon, on a soft shadow of itself so that it stands clear of the curve
            $d.PushTransform((New-Object Windows.Media.MatrixTransform(15.5, 0, 0, 15.5, 101, 105)))
            $d.DrawGeometry($null, (New-Pen $c.b 3.6 150), $icon); $d.DrawGeometry($null, (New-Pen $c.ink 1.55), $icon); $d.Pop()
        }
    }
    # the app's own mark, for the small round picture
    Save-Picture (Join-Path $to 'app.png') {
        param($d)
        $d.DrawRectangle((New-Object Windows.Media.SolidColorBrush (Get-Colour $(if ($fm) { '#0c4a34' } else { '#16325c' }))), $null, $all)
        if ($fm) { $d.PushTransform((New-Object Windows.Media.ScaleTransform(8, 8))); $d.DrawGeometry($null, (New-Pen '#8fd0ae' 2.8), [Windows.Media.Geometry]::Parse('M8 47H56M18 8V56')); $d.DrawGeometry($null, (New-Pen '#ffd166' 6), [Windows.Media.Geometry]::Parse('M10 53C22 53 25 14 35 14S44 37 56 30')) }
        else { $d.PushTransform((New-Object Windows.Media.MatrixTransform(9.4, 0, 0, 9.4, 30, 30))); $d.DrawGeometry($null, (New-Pen '#96bee1' 2.4 255 @(2.2, 2)), [Windows.Media.Geometry]::Parse('M6 11.5H42')); $d.DrawGeometry($null, (New-Pen '#ffd640' 4.6), [Windows.Media.Geometry]::Parse('M8 40C13 22 22 16 41 14.5')) }
        $d.Pop()
    }
    "src\rpc\${app}: $((Get-ChildItem $to).Count) pictures, $([math]::Round((Get-ChildItem $to | Measure-Object Length -Sum).Sum / 1KB)) KB"
}
