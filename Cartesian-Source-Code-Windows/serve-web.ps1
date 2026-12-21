# Serves dist\web on this computer only, to try the web version as a website: http://localhost:47830/asymptote/
param([int]$Port = 47830)
$root = Join-Path $PSScriptRoot 'dist\web'
$kind = @{ '.html' = 'text/html; charset=utf-8'; '.js' = 'text/javascript; charset=utf-8'; '.css' = 'text/css; charset=utf-8'; '.wasm' = 'application/wasm'; '.svg' = 'image/svg+xml'; '.webmanifest' = 'application/manifest+json'; '.webm' = 'audio/webm' }
$l = New-Object Net.HttpListener; $l.Prefixes.Add("http://localhost:$Port/"); $l.Start(); "Serving $root at http://localhost:$Port/"
while ($l.IsListening) {
    $c = $l.GetContext(); $p = [Uri]::UnescapeDataString($c.Request.Url.AbsolutePath); if ($p.EndsWith('/')) { $p += 'index.html' }
    $f = [IO.Path]::GetFullPath((Join-Path $root $p.TrimStart('/')))
    try {
        if ($f.StartsWith($root, 'OrdinalIgnoreCase') -and (Test-Path -LiteralPath $f -PathType Leaf)) { $b = [IO.File]::ReadAllBytes($f); $t = $kind[[IO.Path]::GetExtension($f)]; if ($t) { $c.Response.ContentType = $t }; $c.Response.Headers['Cache-Control'] = 'no-cache'; $c.Response.OutputStream.Write($b, 0, $b.Length) } else { $c.Response.StatusCode = 404 }
        $c.Response.Close()
    } catch { }
}
