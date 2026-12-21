# Makes a setup wizard for the current user, with no administrator rights: release\Windows\Asymptote-Setup.msi from
# dist\Asymptote.exe, or Cartesian-Setup.msi from dist\Cartesian.exe with -Cartesian. It uses only what Windows already
# has (its installer library and makecab).
# -Trial makes a separate product with its own name and codes, for testing beside a real installation; -OldIn then says
# where it looks for the uninstaller of an earlier release.
param([string]$Out, [switch]$Cartesian = $true, [switch]$Trial, [string]$App, [string]$OldIn)
$ErrorActionPreference = 'Stop'
$brand = if ($Cartesian) { 'Cartesian' } else { 'Asymptote' }; $subject = if ($Cartesian) { 'Further Maths' } else { 'Maths' }
$root = $PSScriptRoot; if (-not $App) { $App = Join-Path $root "dist\$brand.exe" }
$name = if ($Trial) { "$brand Trial" } else { $brand }
$short = $brand.Substring(0, 6).ToUpper() + $(if ($Trial) { '~2' } else { '~1' })
if (-not $Out) { $Out = Join-Path $root "release\Windows\$brand-Setup.msi" }
$version = (Get-Item $App).VersionInfo.FileVersion
$upgrade = if ($Trial) { if ($Cartesian) { '{5D0C7B7E-3C5E-4F0B-9B1B-6A2C5F3E9A11}' } else { '{5D0C7B7E-3C5E-4F0B-9B1B-6A2C5F3E9A10}' } } elseif ($Cartesian) { '{E2B64A90-1D7C-4C35-A6F4-9C0D52B7A318}' } else { '{A51D3F0C-7B57-4E56-8E0F-3B6B1D0C9E27}' }
$ids = if ($Trial) { if ($Cartesian) { '{6B1E0A52-' } else { '{6B1E0A51-' } } elseif ($Cartesian) { '{D4B7F3A6-' } else { '{C3A9D2E4-' }; $ids = $ids, '-4000-8000-00A5F0000001}'
$work = Join-Path $root ('rust\target\msi' + $(if ($Cartesian) { '-fm' }) + $(if ($Trial) { '-trial' })); New-Item -ItemType Directory -Force $work, (Split-Path $Out) | Out-Null

# ---------------------------------------------------------------- pictures, drawn with the app's own typeface
# One quiet band across the top of each step, on the same grey as the rest of the window. The curve goes a little further each time.
Add-Type -AssemblyName System.Drawing
$fonts = New-Object Drawing.Text.PrivateFontCollection; $fonts.AddFontFile((Join-Path $root 'rust\ui\math.ttf')); $face = $fonts.Families[0]
function New-Color($hex) { [Drawing.ColorTranslator]::FromHtml($hex) }
function New-Pen($hex, $w, $dash) { $p = New-Object Drawing.Pen (New-Color $hex), ([float]$w); $p.StartCap = $p.EndCap = 'Round'; if ($dash) { $p.DashPattern = [float[]]$dash }; $p }
function New-Picture($file, $w, $h, [scriptblock]$draw) { $b = New-Object Drawing.Bitmap $w, $h; $g = [Drawing.Graphics]::FromImage($b); $g.SmoothingMode = 'AntiAlias'; $g.TextRenderingHint = 'AntiAlias'; $g.Clear([Drawing.SystemColors]::Control); & $draw $g; $g.Dispose(); $b.Save((Join-Path $work $file), [Drawing.Imaging.ImageFormat]::Bmp); $b.Dispose() }
$W = $wide = 400; $H = 270; $K = 3; $main = if ($Cartesian) { '#0c5138' } else { '#16325c' }; $quiet = if ($Cartesian) { '#9cc4b1' } else { '#a9bbd6' }; $spark = if ($Cartesian) { '#d9a520' } else { '#e0a800' }
function Get-Curve($y0, $y1, $to) {
    [Drawing.PointF[]](0..80 | ForEach-Object { $t = $to * $_ / 80; $y = if ($Cartesian) { $u = 2.5 * $t - 1.25; $y0 + ($y1 - $y0) * (0.5 + 0.62 * ($u * $u * $u - $u)) } else { $y1 + ($y0 - $y1) * [Math]::Exp(-4.6 * $t) }; New-Object Drawing.PointF ([float]($wide * $t)), ([float]$y) })
}
function Show-Band($g, $h, $low, $high, $to) {
    $g.ScaleTransform($K, $K); if ($Cartesian) { $g.DrawLine((New-Pen $quiet 0.7), 0, [float](($low + $high) / 2), $wide, [float](($low + $high) / 2)) } else { $g.DrawLine((New-Pen $quiet 0.8 @(5, 5)), 0, [float]($high - 4), $wide, [float]($high - 4)) }
    $pts = Get-Curve $low $high $to; $g.DrawLines((New-Pen $main 2), $pts); $e = $pts[80]; if ($to -lt 1) { $g.FillEllipse((New-Object Drawing.SolidBrush (New-Color $spark)), [float]($e.X - 4), [float]($e.Y - 4), 8, 8) }
}
New-Picture 'hero.bmp' ($W * $K) (150 * $K) { param($g) Show-Band $g 150 146 84 0.62; $f = New-Object Drawing.Font $face, 34, ([Drawing.FontStyle]::Regular), ([Drawing.GraphicsUnit]::Pixel); $g.DrawString($brand, $f, (New-Object Drawing.SolidBrush (New-Color $main)), 29, -14) }
foreach ($s in @('band1', 0.2), @('band2', 0.4), @('band3', 0.6), @('band4', 0.8), @('band5', 1.0)) { New-Picture "$($s[0]).bmp" ($W * $K) (44 * $K) { param($g) Show-Band $g 44 38 14 $s[1] } }

# ---------------------------------------------------------------- the program, as a cabinet
$ddf = Join-Path $work 'app.ddf'
".OPTION EXPLICIT`r`n.Set Cabinet=ON`r`n.Set Compress=OFF`r`n.Set MaxDiskSize=0`r`n.Set CabinetNameTemplate=app.cab`r`n.Set DiskDirectoryTemplate=`"$work`"`r`n.Set RptFileName=`"$work\app.rpt`"`r`n.Set InfFileName=`"$work\app.inf`"`r`n`"$App`" app.exe`r`n" | Out-File $ddf -Encoding ascii
& "$env:SystemRoot\System32\makecab.exe" /F $ddf | Out-Null; if ($LASTEXITCODE -ne 0) { throw 'makecab failed' }

Add-Type @"
using System; using System.Runtime.InteropServices; using System.Text;
public sealed class Pkg : IDisposable {
    const CharSet U = CharSet.Unicode;
    [DllImport("msi", CharSet = U)] static extern int MsiOpenDatabaseW(string p, IntPtr mode, out int h); [DllImport("msi", CharSet = U)] static extern int MsiDatabaseOpenViewW(int d, string q, out int v); [DllImport("msi")] static extern int MsiViewExecute(int v, int r); [DllImport("msi")] static extern int MsiCloseHandle(int h); [DllImport("msi")] static extern int MsiDatabaseCommit(int d);
    [DllImport("msi")] static extern int MsiCreateRecord(int n); [DllImport("msi", CharSet = U)] static extern int MsiRecordSetStringW(int r, int f, string s); [DllImport("msi")] static extern int MsiRecordSetInteger(int r, int f, int v); [DllImport("msi", CharSet = U)] static extern int MsiRecordSetStreamW(int r, int f, string p);
    [DllImport("msi", CharSet = U)] static extern int MsiGetSummaryInformationW(int d, string p, int n, out int h); [DllImport("msi", CharSet = U)] static extern int MsiSummaryInfoSetPropertyW(int h, int id, int t, int i, IntPtr ft, string s); [DllImport("msi")] static extern int MsiSummaryInfoPersist(int h);
    [DllImport("msi")] static extern int MsiGetLastErrorRecord(); [DllImport("msi", CharSet = U)] static extern int MsiFormatRecordW(int i, int r, StringBuilder b, ref int n);
    int db; static void Ok(int r, string what) { if (r == 0) return; var b = new StringBuilder(500); int n = 500, e = MsiGetLastErrorRecord(); if (e != 0) MsiFormatRecordW(0, e, b, ref n); throw new Exception("msi error " + r + " in " + what + ": " + b); }
    public Pkg(string path) { Ok(MsiOpenDatabaseW(path, (IntPtr)4, out db), path); } // 4: a new file, written only on commit
    public void Run(string q, params object[] a) { int v, r = 0; Ok(MsiDatabaseOpenViewW(db, q, out v), q); if (a.Length > 0) { r = MsiCreateRecord(a.Length); for (int i = 0; i < a.Length; i++) { if (a[i] == null) continue; if (a[i] is int) MsiRecordSetInteger(r, i + 1, (int)a[i]); else { var s = a[i].ToString(); if (s.StartsWith("stream:")) Ok(MsiRecordSetStreamW(r, i + 1, s.Substring(7)), s); else MsiRecordSetStringW(r, i + 1, s); } } } Ok(MsiViewExecute(v, r), q + " <" + string.Join("|", a) + ">"); MsiCloseHandle(v); if (r != 0) MsiCloseHandle(r); }
    public void Info(string[] text, int pages, int words) { int h; Ok(MsiGetSummaryInformationW(db, null, 20, out h), "summary"); for (int i = 0; i + 1 < text.Length; i += 2) Ok(MsiSummaryInfoSetPropertyW(h, int.Parse(text[i]), 30, 0, IntPtr.Zero, text[i + 1]), text[i]); Ok(MsiSummaryInfoSetPropertyW(h, 1, 2, 1252, IntPtr.Zero, null), "codepage"); Ok(MsiSummaryInfoSetPropertyW(h, 14, 3, pages, IntPtr.Zero, null), "pages"); Ok(MsiSummaryInfoSetPropertyW(h, 15, 3, words, IntPtr.Zero, null), "words"); Ok(MsiSummaryInfoPersist(h), "summary"); MsiCloseHandle(h); }
    public void Save() { Ok(MsiDatabaseCommit(db), "commit"); } public void Dispose() { if (db != 0) MsiCloseHandle(db); db = 0; }
}
"@
$p = New-Object Pkg $Out; $cols = @{}
# a table: how many columns form its key, then name:type. s text, i short, j long, v file; a capital means it may be empty
function New-Table($t, $keys, $spec) {
    $c = $spec -split ' '; $script:cols[$t] = $c | ForEach-Object { ($_ -split ':')[0] }
    $sql = ($c | ForEach-Object { $n, $k = $_ -split ':'; $null = $k -match '^(\w)(\d*)(L?)$'; $ty = switch ($Matches[1]) { 's' { if ($Matches[2] -eq '0') { 'LONGCHAR' } else { "CHAR($($Matches[2]))" } } 'i' { 'SHORT' } 'j' { 'LONG' } 'v' { 'OBJECT' } }; "``$n`` $ty" + $(if ($Matches[1] -ceq $Matches[1].ToLower()) { ' NOT NULL' }) + $(if ($Matches[3]) { ' LOCALIZABLE' }) }) -join ', '
    $p.Run("CREATE TABLE ``$t`` ($sql PRIMARY KEY " + (($script:cols[$t][0..($keys - 1)] | ForEach-Object { "``$_``" }) -join ', ') + ')', @())
}
function Add-Row($t) { $c = $script:cols[$t]; $v = New-Object object[] $c.Count; for ($i = 0; $i -lt $args.Count; $i++) { $v[$i] = if ($args[$i] -is [string] -and $args[$i] -eq '') { $null } else { $args[$i] } }; $p.Run("INSERT INTO ``$t`` (" + (($c | ForEach-Object { "``$_``" }) -join ',') + ') VALUES (' + (($c | ForEach-Object { '?' }) -join ',') + ')', $v) }
New-Table Property 1 'Property:s72 Value:s0L'
New-Table Directory 1 'Directory:s72 Directory_Parent:S72 DefaultDir:s255L'
New-Table Component 1 'Component:s72 ComponentId:S38 Directory_:s72 Attributes:i Condition:S255 KeyPath:S72'
New-Table Feature 1 'Feature:s38 Feature_Parent:S38 Title:S64L Description:S255L Display:I Level:i Directory_:S72 Attributes:i'
New-Table FeatureComponents 2 'Feature_:s38 Component_:s72'
New-Table File 1 'File:s72 Component_:s72 FileName:s255L FileSize:j Version:S72 Language:S20 Attributes:I Sequence:i'
New-Table Media 1 'DiskId:i LastSequence:i DiskPrompt:S64L Cabinet:S255 VolumeLabel:S32 Source:S72'
New-Table Registry 1 'Registry:s72 Root:i Key:s255L Name:S255L Value:S0L Component_:s72'
New-Table RemoveRegistry 1 'RemoveRegistry:s72 Root:i Key:s255L Name:S255L Component_:s72'
New-Table RemoveFile 1 'FileKey:s72 Component_:s72 FileName:S255L DirProperty:s72 InstallMode:i'
New-Table Shortcut 1 'Shortcut:s72 Directory_:s72 Name:s128L Component_:s72 Target:s72 Arguments:S255 Description:S255L Hotkey:I Icon_:S72 IconIndex:I ShowCmd:I WkDir:S72'
New-Table Icon 1 'Name:s72 Data:v'
New-Table IniFile 1 'IniFile:s72 FileName:s255L DirProperty:S72 Section:s96L Key:s128L Value:s255L Action:i Component_:s72'
New-Table Upgrade 5 'UpgradeCode:s38 VersionMin:S20 VersionMax:S20 Language:S255 Attributes:j Remove:S255 ActionProperty:s72'
New-Table AppSearch 2 'Property:s72 Signature_:s72'
New-Table Signature 1 'Signature:s72 FileName:s255 MinVersion:S20 MaxVersion:S20 MinSize:J MaxSize:J MinDate:J MaxDate:J Languages:S255'
New-Table DrLocator 3 'Signature_:s72 Parent:S72 Path:S255 Depth:I'
New-Table CustomAction 1 'Action:s72 Type:i Source:S72 Target:S255'
New-Table LaunchCondition 1 'Condition:s255 Description:s255L'
New-Table Binary 1 'Name:s72 Data:v'
foreach ($t in 'InstallUISequence', 'InstallExecuteSequence', 'AdminExecuteSequence', 'AdminUISequence', 'AdvtExecuteSequence') { New-Table $t 1 'Action:s72 Condition:S255 Sequence:I' }
New-Table Dialog 1 'Dialog:s72 HCentering:i VCentering:i Width:i Height:i Attributes:J Title:S128L Control_First:s50 Control_Default:S50 Control_Cancel:S50'
New-Table Control 2 'Dialog_:s72 Control:s50 Type:s20 X:i Y:i Width:i Height:i Attributes:J Property:S50 Text:S0L Control_Next:S50 Help:S50L'
New-Table ControlEvent 5 'Dialog_:s72 Control_:s50 Event:s50 Argument:s255 Condition:S255 Ordering:I'
New-Table ControlCondition 4 'Dialog_:s72 Control_:s50 Action:s50 Condition:s255'
New-Table EventMapping 3 'Dialog_:s72 Control_:s50 Event:s50 Attribute:s50'
New-Table RadioButton 2 'Property:s72 Order:i Value:s64 X:i Y:i Width:i Height:i Text:S64L Help:S50L'
New-Table CheckBox 1 'Property:s72 Value:S64'
New-Table ListBox 2 'Property:s72 Order:i Value:s64 Text:S64L'
New-Table TextStyle 1 'TextStyle:s72 FaceName:s32 Size:i Color:J StyleBits:I'
New-Table UIText 1 'Key:s72 Text:S255L'
New-Table ActionText 1 'Action:s72 Description:S64L Template:S128L'

# ---------------------------------------------------------------- what gets installed
$props = [ordered]@{ ProductCode = [Guid]::NewGuid().ToString('B').ToUpper(); ProductName = $name; ProductVersion = $version; Manufacturer = 'Asymptote'; ProductLanguage = '1033'; UpgradeCode = $upgrade; ARPNOMODIFY = '1'; ARPPRODUCTICON = 'app.ico'; ARPCOMMENTS = "A-level $subject trainer"; REINSTALLMODE = 'amus'; MSIRESTARTMANAGERCONTROL = 'Disable'; MSIFASTINSTALL = '1'; SecureCustomProperties = 'OLDER;NEWER;LOOK;COURSE;MUSIC;DESKTOP;YOURNAME;AIKEY'; MsiHiddenProperties = 'AIKEY'; DefaultUIFont = 'Body'; ErrorDialog = 'ErrorDlg'; LOOK = 'system'; COURSE = 'A2'; MUSIC = '1'; DESKTOP = '1'; LAUNCH = '1'; _Browse = 'INSTALLDIR' }
foreach ($k in $props.Keys) { Add-Row Property $k $props[$k] }
Add-Row Directory TARGETDIR '' 'SourceDir'; Add-Row Directory LocalAppDataFolder TARGETDIR '.'; Add-Row Directory ProgramsDir LocalAppDataFolder 'Programs'; Add-Row Directory INSTALLDIR ProgramsDir "$short|$name"; Add-Row Directory ProgramMenuFolder TARGETDIR '.'; Add-Row Directory DesktopFolder TARGETDIR '.'
$key = "Software\$name"; function Get-Id($n) { ([Guid]($ids[0] + $n + $ids[1])).ToString('B').ToUpper() } # stops here if one is malformed: Windows would install it but never remove it
Add-Row Component App (Get-Id '0001') INSTALLDIR 256 '' 'app.exe'; Add-Row Component Menu (Get-Id '0002') ProgramMenuFolder 260 '' 'regMenu'; Add-Row Component Desk (Get-Id '0003') DesktopFolder 260 'DESKTOP = "1"' 'regDesk'; Add-Row Component Choices (Get-Id '0004') INSTALLDIR 388 'UILevel = 5' 'regChoices'
Add-Row Feature Main '' $brand '' 1 1 INSTALLDIR 0; foreach ($c in 'App', 'Menu', 'Desk', 'Choices') { Add-Row FeatureComponents Main $c }
Add-Row File 'app.exe' App "$($brand.Substring(0, 6).ToUpper())~1.EXE|$brand.exe" ([int](Get-Item $App).Length) "$version.0" '2057' 512 1; Add-Row Media 1 1 '' '#app.cab' '' ''
foreach ($c in 'Menu', 'Desk', 'Choices') { Add-Row Registry "reg$c" 1 $key $c '1' $c }
Add-Row Icon 'app.ico' "stream:$(Join-Path $root "src\native\$(if ($Cartesian) { 'app-fm' } else { 'app' }).ico")"
Add-Row Shortcut scMenu ProgramMenuFolder "$short|$name" Menu '[#app.exe]' '' "A-level $subject trainer" $null 'app.ico' 0 1 INSTALLDIR
Add-Row Shortcut scDesk DesktopFolder "$short|$name" Desk '[#app.exe]' '' "A-level $subject trainer" $null 'app.ico' 0 1 INSTALLDIR
# what was chosen in the wizard; the app reads it the next time it opens
$i = 0; foreach ($c in @('look', '[LOOK]'), @('course', '[COURSE]'), @('music', '[MUSIC]'), @('name', '[YOURNAME]'), @('gemini', '[AIKEY]')) { $i++; Add-Row IniFile "ini$i" 'first.ini' INSTALLDIR 'first' $c[0] $c[1] 0 Choices }
Add-Row RemoveFile rmIni App 'first.ini' INSTALLDIR 2; Add-Row RemoveFile rmDir App '' INSTALLDIR 2
Add-Row Upgrade $upgrade '0.0.1' $version '' 768 '' OLDER; Add-Row Upgrade $upgrade $version '' '' 2 '' NEWER
Add-Row LaunchCondition 'NOT NEWER' "A newer version of $brand is already installed."; Add-Row LaunchCondition 'VersionNT64 >= 603' "$brand needs 64-bit Windows 10 or later."
if (-not $Cartesian -and (-not $Trial -or $OldIn)) { # releases before Gauss had their own installer and version numbers. It leaves progress alone
    Add-Row AppSearch OLDSETUP oldSetup; Add-Row Signature oldSetup 'Uninstall.exe'; Add-Row DrLocator oldSetup '' $(if ($OldIn) { $OldIn } else { '[LocalAppDataFolder]Programs\Asymptote' }) 0; Add-Row CustomAction RemoveOld 114 OLDSETUP '/S'
    if (-not $Trial) { Add-Row RemoveRegistry oldKey 1 'Software\Microsoft\Windows\CurrentVersion\Uninstall\Asymptote' '-' App }
}
Add-Row CustomAction LaunchApp 210 'app.exe' ''

# ---------------------------------------------------------------- order of events
foreach ($a in @('FindRelatedProducts', '', 25), @('AppSearch', '', 50), @('LaunchConditions', '', 100), @('CostInitialize', '', 800), @('FileCost', '', 900), @('CostFinalize', '', 1000), @('WelcomeDlg', 'NOT Installed', 1230), @('CareDlg', 'Installed AND NOT RESUME', 1250), @('ProgressDlg', '', 1280), @('ExecuteAction', '', 1300), @('DoneDlg', '', -1), @('StoppedDlg', '', -2), @('FailedDlg', '', -3)) { Add-Row InstallUISequence $a[0] $a[1] $a[2] }
$run = @(@('FindRelatedProducts', '', 25), @('AppSearch', '', 50), @('LaunchConditions', '', 100), @('CostInitialize', '', 800), @('FileCost', '', 900), @('CostFinalize', '', 1000), @('InstallValidate', '', 1400), @('RemoveExistingProducts', '', 1450), @('InstallInitialize', '', 1500), @('ProcessComponents', '', 1600), @('UnpublishFeatures', '', 1800), @('RemoveRegistryValues', '', 2600), @('RemoveIniValues', '', 3100), @('RemoveShortcuts', '', 3200), @('RemoveFiles', '', 3500), @('RemoveFolders', '', 3600), @('CreateFolders', '', 3700), @('InstallFiles', '', 4000), @('CreateShortcuts', '', 4500), @('WriteRegistryValues', '', 5000), @('WriteIniValues', '', 5100), @('RegisterUser', '', 6000), @('RegisterProduct', '', 6100), @('PublishFeatures', '', 6300), @('PublishProduct', '', 6400), @('InstallFinalize', '', 6600))
if (-not $Cartesian -and (-not $Trial -or $OldIn)) { $run += , @('RemoveOld', 'OLDSETUP AND NOT Installed', 750) }
foreach ($a in $run) { Add-Row InstallExecuteSequence $a[0] $a[1] $a[2] }
foreach ($a in @('CostInitialize', 800), @('FileCost', 900), @('CostFinalize', 1000), @('InstallValidate', 1400), @('InstallInitialize', 1500), @('InstallAdminPackage', 3900), @('InstallFiles', 4000), @('InstallFinalize', 6600)) { Add-Row AdminExecuteSequence $a[0] '' $a[1] }
foreach ($a in @('CostInitialize', 800), @('FileCost', 900), @('CostFinalize', 1000), @('ExecuteAction', 1300)) { Add-Row AdminUISequence $a[0] '' $a[1] }
foreach ($a in @('CostInitialize', 800), @('CostFinalize', 1000), @('InstallValidate', 1400), @('InstallInitialize', 1500), @('CreateShortcuts', 4500), @('PublishFeatures', 6300), @('PublishProduct', 6400), @('InstallFinalize', 6600)) { Add-Row AdvtExecuteSequence $a[0] '' $a[1] }
foreach ($a in @('InstallFiles', "Copying $brand and its music"), @('CreateShortcuts', 'Adding shortcuts'), @('RemoveFiles', 'Removing files'), @('RemoveExistingProducts', 'Replacing the earlier version'), @('InstallValidate', 'Checking for space'), @('CostFinalize', 'Working out what is needed'), @('WriteIniValues', 'Remembering your choices'), @('RegisterProduct', "Telling Windows about $brand"), @('RemoveOld', 'Removing the earlier release')) { Add-Row ActionText $a[0] $a[1] '' }

# ---------------------------------------------------------------- the wizard: install straight away, or look at three short pages first
foreach ($s in 'hero', 'band1', 'band2', 'band3', 'band4', 'band5') { Add-Row Binary $s "stream:$(Join-Path $work "$s.bmp")" }
$ink = if ($Cartesian) { 0x38510c } else { 0x5c3216 }
Add-Row TextStyle Body 'Segoe UI' 9 $null 0; Add-Row TextStyle Title 'Segoe UI Light' 18 $ink 0; Add-Row TextStyle Head 'Segoe UI Semibold' 9 $null 0; Add-Row TextStyle Quiet 'Segoe UI' 9 0x6b6b6b 0
foreach ($u in @('bytes', 'bytes'), @('KB', 'KB'), @('MB', 'MB'), @('GB', 'GB'), @('NewFolder', 'New folder|New folder'), @('AbsentPath', '')) { Add-Row UIText $u[0] $u[1] }
$X = 32; $CW = $W - 2 * $X; $foot = $H - 34
function New-Dialog($d, $art, $title, $attr = 3, $first = 'Next', $default = 'Next', $cancel = 'Cancel') { Add-Row Dialog $d 50 50 $W $H $attr '[ProductName] setup' $first $default $cancel; Add-Row Control $d Art Bitmap 0 0 $W $(if ($art -eq 'hero') { 150 } else { 44 }) 1 '' $art; if ($title) { Add-Row Control $d Heading Text $X 56 $CW 28 196611 '' "{\Title}$title" } }
function Add-Text($d, $n, $y, $h, $text, $attr = 3) { Add-Row Control $d $n Text $X $y $CW $h $attr '' $text }
function Add-Button($d, $n, $x, $text, $next, $w = 64, $y = $foot) { Add-Row Control $d $n PushButton $x $y $w 20 3 '' $text $next }
function Add-Event($d, $c, $e, $a, $if = '1', $o = 1) { Add-Row ControlEvent $d $c $e $a $if $o }
function Add-Nav($d, $back, $next, $loop, $label = '&Next') { Add-Button $d Back $X '&Back' Next; Add-Event $d Back NewDialog $back; Add-Button $d Next ($W - $X - 134) $label Cancel; Add-Button $d Cancel ($W - $X - 64) 'Cancel' $loop; Add-Event $d Cancel SpawnDialog CancelDlg; if ($next) { Add-Event $d Next NewDialog $next } }
function Add-Radio($d, $n, $prop, $y, $next, $opts, $across) { Add-Row Control $d $n RadioButtonGroup $X $y $CW 16 3 $prop '' $next; $k = 0; foreach ($o in $opts) { $k++; Add-Row RadioButton $prop $k $o[0] (($k - 1) * $across) 0 ($across - 2) 15 $o[1] } }
function Add-Install($d, $o = 1) { Add-Event $d Next EndDialog Return 'OutOfDiskSpace <> 1' $o; Add-Event $d Next SpawnDialog SpaceDlg 'OutOfDiskSpace = 1' ($o + 1) }

New-Dialog WelcomeDlg hero ''
Add-Text WelcomeDlg T1 162 16 "A-level $subject, one level at a time."; Add-Text WelcomeDlg T2 180 28 "{\Quiet}Version $version. $([math]::Ceiling((Get-Item $App).Length / 1MB)) MB, most of it music. No administrator password needed."
Add-Text WelcomeDlg T3 180 28 "{\Quiet}Brings your copy up to version $version. Your progress stays as it is." 2
$had = if (-not $Cartesian -and (-not $Trial -or $OldIn)) { 'OLDSETUP OR OLDER' } else { 'OLDER' }; Add-Row ControlCondition WelcomeDlg T3 Show $had; Add-Row ControlCondition WelcomeDlg T2 Hide $had
Add-Button WelcomeDlg Next ($W - $X - 204) '&Install' Options; Add-Button WelcomeDlg Options ($W - $X - 134) '&Options' Cancel; Add-Button WelcomeDlg Cancel ($W - $X - 64) 'Cancel' Next; Add-Event WelcomeDlg Options NewDialog YouDlg; Add-Event WelcomeDlg Cancel SpawnDialog CancelDlg; Add-Install WelcomeDlg

New-Dialog YouDlg band1 'About you' 3 Name
Add-Text YouDlg H1 92 14 '{\Head}Name or nickname'; Add-Row Control YouDlg Name Edit $X 107 180 18 3 YOURNAME '{24}' Course
Add-Text YouDlg H2 136 14 '{\Head}Course'; Add-Radio YouDlg Course COURSE 151 Look $(if ($Cartesian) { , @('A2', 'Full A-level (9FM0)') + , @('AS', 'AS only (8FM0)') } else { , @('A2', 'Full A-level (9MA0)') + , @('AS', 'AS only (8MA0)') }) 130
Add-Text YouDlg H3 176 14 '{\Head}Colours'; Add-Radio YouDlg Look LOOK 191 Music @(@('system', 'Match Windows'), @('light', 'Light'), @('dark', 'Dark')) 96
Add-Row Control YouDlg Music CheckBox $X 213 $CW 15 3 MUSIC 'Play lo-fi music while I study' Back; Add-Nav YouDlg WelcomeDlg AiDlg Name

New-Dialog AiDlg band2 'AI marking' 3 Key
Add-Text AiDlg T1 92 42 'Google Gemini can mark written explanations and proofs. It is optional, you can change any mark it gives, and you can add a key later in Settings.'
Add-Text AiDlg H1 138 14 '{\Head}Your Gemini key, if you have one'; Add-Row Control AiDlg Key Edit $X 153 $CW 18 2097155 AIKEY '{200}' Link
Add-Row Control AiDlg Link Hyperlink $X 176 $CW 15 3 '' '<a href="https://aistudio.google.com/apikey">Get one free from Google AI Studio</a>' Back
Add-Text AiDlg T2 196 32 '{\Quiet}It is locked to your Windows account. Questions and answers it marks are sent to Google, so leave out anything personal.'; Add-Nav AiDlg YouDlg WhereDlg Key

New-Dialog WhereDlg band3 'Where it goes' 3 Folder
Add-Text WhereDlg H1 92 14 '{\Head}Folder'; Add-Row Control WhereDlg Folder PathEdit $X 107 ($CW - 74) 18 11 _Browse '' Change; Add-Button WhereDlg Change ($W - $X - 64) '&Change' Desktop 64 106; Add-Event WhereDlg Change SpawnDialog BrowseDlg
Add-Row Control WhereDlg Desktop CheckBox $X 138 $CW 16 3 DESKTOP "Put $brand on my desktop" Back; Add-Text WhereDlg Menu 158 16 '{\Quiet}It is always added to the Start menu.'
Add-Nav WhereDlg AiDlg '' Folder '&Install'; Add-Event WhereDlg Next SetTargetPath '[_Browse]' '1' 1; Add-Install WhereDlg 2

New-Dialog ProgressDlg band4 'Installing' 5 Cancel Cancel
Add-Row Control ProgressDlg Bar ProgressBar $X 100 $CW 8 65537 '' 'Progress'; Add-Row Control ProgressDlg Doing Text $X 116 $CW 16 3 '' ''
Add-Button ProgressDlg Cancel ($W - $X - 64) 'Cancel' Cancel; Add-Event ProgressDlg Cancel SpawnDialog CancelDlg; Add-Row EventMapping ProgressDlg Bar SetProgress Progress; Add-Row EventMapping ProgressDlg Doing ActionText Text

New-Dialog DoneDlg band5 '' 3 Next Next Next
foreach ($t in @('H1', '{\Title}Ready', 'REMOVE <> "ALL" AND NOT YOURNAME'), @('H3', '{\Title}Ready, [YOURNAME]', 'REMOVE <> "ALL" AND YOURNAME'), @('H2', "{\Title}$brand is removed", 'REMOVE = "ALL"')) { Add-Row Control DoneDlg $t[0] Text $X 56 $CW 28 2 '' $t[1]; Add-Row ControlCondition DoneDlg $t[0] Show $t[2] }
foreach ($t in @('T1', "$brand is in your Start menu.", 'REMOVE <> "ALL"'), @('T2', 'Your progress is still on this computer, in case you come back.', 'REMOVE = "ALL"')) { Add-Text DoneDlg $t[0] 92 30 $t[1] 2; Add-Row ControlCondition DoneDlg $t[0] Show $t[2] }
Add-Row Control DoneDlg Open CheckBox $X 124 $CW 16 2 LAUNCH "Open $brand now" Next; Add-Row ControlCondition DoneDlg Open Show 'NOT Installed'; Add-Button DoneDlg Next ($W - $X - 64) '&Finish' Open
Add-Event DoneDlg Next DoAction LaunchApp 'LAUNCH = "1" AND NOT Installed' 1; Add-Event DoneDlg Next EndDialog Return '1' 2
foreach ($b in @('StoppedDlg', 'Setup was stopped', 'Nothing on this computer was changed.'), @('FailedDlg', 'Setup did not finish', "The changes were undone. If $brand is open, close it and run setup again.")) { New-Dialog $b[0] band3 $b[1] 3 Next Next Next; Add-Text $b[0] T1 92 40 $b[2]; Add-Button $b[0] Next ($W - $X - 64) '&Close' Next; Add-Event $b[0] Next EndDialog Exit }
New-Dialog CareDlg band5 "$brand is installed" 3 Repair Repair; Add-Button CareDlg Repair $X '&Repair' Remove 80 96; Add-Text CareDlg T2 120 16 '{\Quiet}Puts back missing or damaged files.'; Add-Button CareDlg Remove $X 'Re&move' Cancel 80 148; Add-Text CareDlg T3 172 16 '{\Quiet}Your progress stays on this computer.'
Add-Button CareDlg Cancel ($W - $X - 64) 'Cancel' Repair; Add-Event CareDlg Cancel SpawnDialog CancelDlg; Add-Event CareDlg Repair ReinstallMode amus '1' 1; Add-Event CareDlg Repair Reinstall ALL '1' 2; Add-Event CareDlg Repair EndDialog Return '1' 3; Add-Event CareDlg Remove Remove ALL '1' 1; Add-Event CareDlg Remove EndDialog Return '1' 2

# small boxes
function New-Box($d, $text, $h, $attr, $first) { Add-Row Dialog $d 50 50 280 $h $attr '[ProductName] setup' $first $first $first; if ($text) { Add-Row Control $d Text Text 18 16 244 ($h - 56) 3 '' $text } }
New-Box CancelDlg "Stop setting up $brand?" 84 3 No; Add-Button CancelDlg No 206 '&Keep going' Yes 60 52; Add-Button CancelDlg Yes 140 '&Stop' No 60 52; Add-Event CancelDlg Yes EndDialog Exit; Add-Event CancelDlg No EndDialog Return
New-Box SpaceDlg 'There is not enough space on that drive. Go back and choose another folder, or free some space first.' 100 3 OK; Add-Button SpaceDlg OK 206 'OK' OK 60 68; Add-Event SpaceDlg OK EndDialog Return
Add-Row Dialog ErrorDlg 50 50 330 120 65543 '[ProductName] setup' ErrorText '' ''; Add-Row Control ErrorDlg ErrorText Text 18 14 294 66 3 '' ''
$i = 0; foreach ($b in @('A', 'Cancel', 'ErrorAbort'), @('C', 'Cancel', 'ErrorCancel'), @('I', '&Ignore', 'ErrorIgnore'), @('N', '&No', 'ErrorNo'), @('O', 'OK', 'ErrorOk'), @('R', '&Try again', 'ErrorRetry'), @('Y', '&Yes', 'ErrorYes')) { Add-Button ErrorDlg $b[0] 100 $b[1] '' 60 88; Add-Event ErrorDlg $b[0] EndDialog $b[2] }
New-Box FilesInUse "$brand is open. Close its window, then choose Try again." 150 19 Retry; Add-Row Control FilesInUse List ListBox 18 46 244 60 7 FileInUseProcess; Add-Button FilesInUse Retry 140 '&Try again' Exit 60 118; Add-Button FilesInUse Exit 206 'Cancel' Retry 60 118; Add-Event FilesInUse Retry EndDialog Retry; Add-Event FilesInUse Exit EndDialog Exit
Add-Row Dialog BrowseDlg 50 50 330 260 3 'Choose a folder' Drives OK Cancel; Add-Row Control BrowseDlg Drives DirectoryCombo 18 18 232 80 393227 _Browse '' Up
Add-Button BrowseDlg Up 258 'U&p' New 54 16; Add-Event BrowseDlg Up DirectoryListUp 0; Add-Row Control BrowseDlg List DirectoryList 18 44 294 126 15 _Browse '' Path; Add-Button BrowseDlg New 18 '&New folder' List 80 178; Add-Event BrowseDlg New DirectoryListNew 0
Add-Row Control BrowseDlg Path PathEdit 18 204 294 18 11 _Browse '' OK; Add-Button BrowseDlg OK 186 'OK' Cancel 60 230; Add-Button BrowseDlg Cancel 252 'Cancel' Drives 60 230; Add-Event BrowseDlg OK SetTargetPath '[_Browse]' '1' 1; Add-Event BrowseDlg OK EndDialog Return '1' 2; Add-Event BrowseDlg Cancel Reset 0 '1' 1; Add-Event BrowseDlg Cancel EndDialog Return '1' 2
foreach ($c in 'MUSIC', 'DESKTOP', 'LAUNCH') { Add-Row CheckBox $c '1' }

$p.Run('INSERT INTO `_Streams` (`Name`, `Data`) VALUES (?, ?)', @('app.cab', "stream:$(Join-Path $work 'app.cab')"))
$p.Info(@('2', "$name setup", '3', "A-level $subject trainer", '4', 'Asymptote', '7', 'x64;1033', '9', [Guid]::NewGuid().ToString('B').ToUpper(), '18', 'msi.ps1'), 500, 10)
$p.Save(); $p.Dispose(); "Built $(Split-Path $Out -Leaf) ($([math]::Round((Get-Item $Out).Length / 1MB)) MB), version $version"
