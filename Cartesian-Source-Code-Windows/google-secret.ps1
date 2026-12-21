# Puts the Google client secret on the clipboard into rust\ui\accounts.js, without showing it, then clears the clipboard.
$ErrorActionPreference = 'Stop'
$file = Join-Path $PSScriptRoot 'rust\ui\accounts.js'
$secret = ([string](Get-Clipboard -Raw)).Trim()
if ($secret -notmatch '^GOCSPX-[A-Za-z0-9_-]{20,60}$') { Write-Host 'The clipboard does not hold the client secret. In the Google window, press the copy button beside "Client secret", then run this again.'; exit 1 }
$text = [IO.File]::ReadAllText($file)
$spot = [regex]"googleSecret: '[^']*'"
if ($spot.Matches($text).Count -ne 1) { Write-Host 'accounts.js does not look as expected, so nothing was changed.'; exit 1 }
[IO.File]::WriteAllText($file, $spot.Replace($text, "googleSecret: '$secret'"), (New-Object Text.UTF8Encoding $false))
Set-Clipboard -Value ' '
Write-Host 'Done. The secret is in place and the clipboard is cleared.'