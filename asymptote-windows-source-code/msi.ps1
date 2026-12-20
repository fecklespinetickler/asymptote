# Makes release\Windows\Asymptote-Setup.msi from dist\Asymptote.exe: a setup wizard for the current user, with no
# administrator rights. It uses only what Windows already has (its installer library and makecab).
# -Trial makes a separate product with its own name and codes, for testing beside a real installation; -OldIn then says
# where it looks for the uninstaller of an earlier release.
param([string]$Out, [switch]$Trial, [string]$App, [string]$OldIn)
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot; if (-not $App) { $App = Join-Path $root 'dist\Asymptote.exe' }
$name = if ($Trial) { 'Asymptote Trial' } else { 'Asymptote' }
if (-not $Out) { $Out = Join-Path $root 'release\Windows\Asymptote-Setup.msi' }
$version = (Get-Item $App).VersionInfo.FileVersion
$upgrade = if ($Trial) { '{5D0C7B7E-3C5E-4F0B-9B1B-6A2C5F3E9A10}' } else { '{A51D3F0C-7B57-4E56-8E0F-3B6B1D0C9E27}' }
$ids = if ($Trial) { '{6B1E0A51-', '-0000-4000-8000-00A5F0000001}' } else { '{C3A9D2E4-', '-0000-4000-8000-00A5F0000001}' }
$work = Join-Path $root ('rust\target\msi' + $(if ($Trial) { '-trial' })); New-Item -ItemType Directory -Force $work, (Split-Path $Out) | Out-Null

# ---------------------------------------------------------------- pictures, drawn with the app's own typeface
Add-Type -AssemblyName System.Drawing
$fonts = New-Object Drawing.Text.PrivateFontCollection; $fonts.AddFontFile((Join-Path $root 'rust\ui\math.ttf')); $face = $fonts.Families[0]
function New-Color($hex) { [Drawing.ColorTranslator]::FromHtml($hex) }
function New-Pen($hex, $w, $dash) { $p = New-Object Drawing.Pen (New-Color $hex), ([float]$w); $p.StartCap = $p.EndCap = 'Round'; if ($dash) { $p.DashPattern = [float[]]$dash }; $p }
function Get-Curve($x0, $x1, $y0, $y1, $to) { [Drawing.PointF[]](0..60 | ForEach-Object { $t = $to * $_ / 60; New-Object Drawing.PointF ([float]($x0 + ($x1 - $x0) * $t)), ([float]($y1 + ($y0 - $y1) * [Math]::Exp(-4.4 * $t))) }) }
function New-Picture($file, $w, $h, [scriptblock]$draw) { $b = New-Object Drawing.Bitmap $w, $h; $g = [Drawing.Graphics]::FromImage($b); $g.SmoothingMode = 'AntiAlias'; $g.TextRenderingHint = 'AntiAlias'; & $draw $g; $g.Dispose(); $b.Save((Join-Path $work $file), [Drawing.Imaging.ImageFormat]::Bmp); $b.Dispose() }
# the panel down the left: the curve gets closer to its asymptote with each step
$K = 2; $steps = @(@('welcome', 0.12, '0.9'), @('you', 0.24, '0.99'), @('yours', 0.37, '0.999'), @('gemini', 0.5, '0.9999'), @('where', 0.63, '0.99999'), @('ready', 0.76, '0.999999'), @('progress', 0.9, '0.9999999'), @('done', 1.0, '1'))
foreach ($s in $steps) {
    New-Picture "$($s[0]).bmp" (200 * $K) (427 * $K) {
        param($g) $g.ScaleTransform($K, $K); $r = New-Object Drawing.Rectangle 0, 0, 200, 427
        $g.FillRectangle((New-Object Drawing.Drawing2D.LinearGradientBrush $r, (New-Color '#1b3d70'), (New-Color '#0f1a30'), ([float]75)), $r); $grid = New-Pen '#27446f' 1
        for ($i = 20; $i -lt 200; $i += 32) { $g.DrawLine($grid, $i, 0, $i, 427) }; for ($i = 12; $i -lt 427; $i += 32) { $g.DrawLine($grid, 0, $i, 200, $i) }
        $g.DrawLine((New-Pen '#7fb2e8' 1.5 @(5, 5)), 0, 140, 200, 140); $pts = Get-Curve 14 186 400 147 $s[1]; $g.DrawLines((New-Pen '#ffd640' 5), $pts); $e = $pts[60]
        $g.FillEllipse((New-Object Drawing.SolidBrush (New-Color '#ffffff')), [float]($e.X - 6), [float]($e.Y - 6), 12, 12)
        $f = New-Object Drawing.Font $face, 25; $g.DrawString('Asymptote', $f, [Drawing.Brushes]::White, 14, 26); $f2 = New-Object Drawing.Font $face, 13; $g.DrawString($s[2], $f2, (New-Object Drawing.SolidBrush (New-Color '#a9bfe2')), 16, 88)
    }
}
# what each look is like
function Show-App($g, $x, $w, $dark) {
    $c = if ($dark) { '#111723', '#1f2a40', '#ffd640', '#86a3d0', '#eef2fa' } else { '#f3f6fa', '#ffffff', '#16325c', '#4d74b0', '#14213a' }
    $st = $g.Save(); $g.SetClip((New-Object Drawing.Rectangle $x, 0, $w, 100)); $g.Clear((New-Color $c[0])); $g.FillRectangle((New-Object Drawing.SolidBrush (New-Color $c[1])), 8, 8, 20, 84)
    $g.DrawLine((New-Pen $c[3] 1.4 @(4, 4)), 38, 24, 182, 24); $g.DrawLines((New-Pen $c[2] 3.6), (Get-Curve 42 180 84 28 1)); $f = New-Object Drawing.Font $face, 13; $g.DrawString(([string][char]0x222B + ' x dx'), $f, (New-Object Drawing.SolidBrush (New-Color $c[4])), 112, 50); $g.Restore($st)
}
New-Picture 'look_light.bmp' (190 * $K) (100 * $K) { param($g) $g.ScaleTransform($K, $K); Show-App $g 0 190 $false }
New-Picture 'look_dark.bmp' (190 * $K) (100 * $K) { param($g) $g.ScaleTransform($K, $K); Show-App $g 0 190 $true }
New-Picture 'look_both.bmp' (190 * $K) (100 * $K) { param($g) $g.ScaleTransform($K, $K); Show-App $g 0 95 $false; Show-App $g 95 95 $true }

# the pictures to choose from: the same ones the app draws, saved as PNGs in src\native\faces
$faces = @(@('owl', 'Owl'), @('pi', 'Pi'), @('robot', 'Calc'), @('orbit', 'Orbit'), @('wave', 'Wave'))
foreach ($f in $faces) { New-Picture "face_$($f[0]).bmp" (52 * $K) (52 * $K) { param($g) $g.Clear([Drawing.SystemColors]::Control); $g.InterpolationMode = 'HighQualityBicubic'; $i = [Drawing.Image]::FromFile((Join-Path $root "src\native\faces\$($f[0]).png")); $g.DrawImage($i, 0, 0, 52 * $K, 52 * $K); $i.Dispose() } }
# the machine that Turing imagined: a tape of noughts and ones, with a head that reads one square at a time
function Show-Tape($g, $found) {
    $g.Clear((New-Color '#10261f')); $g.FillRectangle((New-Object Drawing.SolidBrush (New-Color '#f3ead0')), 0, 34, 392, 40); $ink = New-Object Drawing.SolidBrush (New-Color '#10261f'); $f = New-Object Drawing.Font $face, 21; $c = New-Object Drawing.StringFormat; $c.Alignment = $c.LineAlignment = 'Center'
    $tape = '', '', '1', '0', '1', '0', '1', '0', '', ''; $worth = '', '', '32', '16', '8', '4', '2', '1', '', ''; $small = New-Object Drawing.Font $face, 10
    for ($i = 0; $i -lt 10; $i++) { $x = 39.2 * $i; $g.DrawLine((New-Pen '#10261f' 2), [float]$x, 34, [float]$x, 74); $lit = $found -and $tape[$i] -eq '1'; if ($lit) { $g.FillRectangle((New-Object Drawing.SolidBrush (New-Color '#ffd640')), [float]($x + 1), 34, 37.2, 40) }; $g.DrawString($tape[$i], $f, $ink, [float]($x + 19.6), 56, $c); $g.DrawString($worth[$i], $small, (New-Object Drawing.SolidBrush (New-Color $(if ($lit) { '#ffd640' } else { '#7fa394' }))), [float]($x + 19.6), 88, $c) }
    $h = if ($found) { 294 } else { 98 }; $g.FillPolygon((New-Object Drawing.SolidBrush (New-Color '#ffd640')), [Drawing.PointF[]]@((New-Object Drawing.PointF $h, 31), (New-Object Drawing.PointF ($h - 12), 10), (New-Object Drawing.PointF ($h + 12), 10)))
}
New-Picture 'tape.bmp' (392 * $K) (100 * $K) { param($g) $g.ScaleTransform($K, $K); Show-Tape $g $false }
New-Picture 'tape_on.bmp' (392 * $K) (100 * $K) { param($g) $g.ScaleTransform($K, $K); Show-Tape $g $true }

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
$props = [ordered]@{ ProductCode = [Guid]::NewGuid().ToString('B').ToUpper(); ProductName = $name; ProductVersion = $version; Manufacturer = 'Asymptote'; ProductLanguage = '1033'; UpgradeCode = $upgrade; ARPNOMODIFY = '1'; ARPPRODUCTICON = 'app.ico'; ARPCOMMENTS = 'A-level Maths trainer'; REINSTALLMODE = 'amus'; MSIRESTARTMANAGERCONTROL = 'Disable'; MSIFASTINSTALL = '1'; SecureCustomProperties = 'OLDER;NEWER;LOOK;COURSE;MUSIC;DESKTOP;YOURNAME;FACE;AIKEY;CODE'; MsiHiddenProperties = 'AIKEY'; FACE = 'owl'; AI = 'later'; DefaultUIFont = 'Body'; ErrorDialog = 'ErrorDlg'; LOOK = 'system'; COURSE = 'A2'; MUSIC = '1'; DESKTOP = '1'; LAUNCH = '1'; _Browse = 'INSTALLDIR' }
foreach ($k in $props.Keys) { Add-Row Property $k $props[$k] }
Add-Row Directory TARGETDIR '' 'SourceDir'; Add-Row Directory LocalAppDataFolder TARGETDIR '.'; Add-Row Directory ProgramsDir LocalAppDataFolder 'Programs'; Add-Row Directory INSTALLDIR ProgramsDir $(if ($Trial) { 'ASYMPT~2|Asymptote Trial' } else { 'ASYMPT~1|Asymptote' }); Add-Row Directory ProgramMenuFolder TARGETDIR '.'; Add-Row Directory DesktopFolder TARGETDIR '.'
$key = "Software\$name"; function Get-Id($n) { $ids[0] + $n + $ids[1] }
Add-Row Component App (Get-Id '0001') INSTALLDIR 256 '' 'app.exe'; Add-Row Component Menu (Get-Id '0002') ProgramMenuFolder 260 '' 'regMenu'; Add-Row Component Desk (Get-Id '0003') DesktopFolder 260 'DESKTOP = "1"' 'regDesk'; Add-Row Component Choices (Get-Id '0004') INSTALLDIR 388 'UILevel = 5' 'regChoices'
Add-Row Feature Main '' 'Asymptote' '' 1 1 INSTALLDIR 0; foreach ($c in 'App', 'Menu', 'Desk', 'Choices') { Add-Row FeatureComponents Main $c }
Add-Row File 'app.exe' App 'ASYMPT~1.EXE|Asymptote.exe' ([int](Get-Item $App).Length) "$version.0" '2057' 512 1; Add-Row Media 1 1 '' '#app.cab' '' ''
foreach ($c in 'Menu', 'Desk', 'Choices') { Add-Row Registry "reg$c" 1 $key $c '1' $c }
Add-Row Icon 'app.ico' "stream:$(Join-Path $root 'src\native\app.ico')"
Add-Row Shortcut scMenu ProgramMenuFolder $(if ($Trial) { 'ASYMPT~2|Asymptote Trial' } else { 'ASYMPT~1|Asymptote' }) Menu '[#app.exe]' '' 'A-level Maths trainer' $null 'app.ico' 0 1 INSTALLDIR
Add-Row Shortcut scDesk DesktopFolder $(if ($Trial) { 'ASYMPT~2|Asymptote Trial' } else { 'ASYMPT~1|Asymptote' }) Desk '[#app.exe]' '' 'A-level Maths trainer' $null 'app.ico' 0 1 INSTALLDIR
# what was chosen in the wizard; the app reads it the next time it opens
$i = 0; foreach ($c in @('look', '[LOOK]'), @('course', '[COURSE]'), @('music', '[MUSIC]'), @('name', '[YOURNAME]'), @('face', '[FACE]'), @('code', '[CODE]'), @('gemini', '[AIKEY]')) { $i++; Add-Row IniFile "ini$i" 'first.ini' INSTALLDIR 'first' $c[0] $c[1] 0 Choices }
Add-Row RemoveFile rmIni App 'first.ini' INSTALLDIR 2; Add-Row RemoveFile rmDir App '' INSTALLDIR 2
Add-Row Upgrade $upgrade '0.0.1' $version '' 768 '' OLDER; Add-Row Upgrade $upgrade $version '' '' 2 '' NEWER
Add-Row LaunchCondition 'NOT NEWER' 'A newer version of Asymptote is already installed.'; Add-Row LaunchCondition 'VersionNT64 >= 603' 'Asymptote needs 64-bit Windows 10 or later.'
if (-not $Trial -or $OldIn) { # releases before Gauss had their own installer and version numbers. It leaves progress alone
    Add-Row AppSearch OLDSETUP oldSetup; Add-Row Signature oldSetup 'Uninstall.exe'; Add-Row DrLocator oldSetup '' $(if ($OldIn) { $OldIn } else { '[LocalAppDataFolder]Programs\Asymptote' }) 0; Add-Row CustomAction RemoveOld 114 OLDSETUP '/S'
    if (-not $Trial) { Add-Row RemoveRegistry oldKey 1 'Software\Microsoft\Windows\CurrentVersion\Uninstall\Asymptote' '-' App }
}
Add-Row CustomAction LaunchApp 210 'app.exe' ''

# ---------------------------------------------------------------- order of events
foreach ($a in @('FindRelatedProducts', '', 25), @('AppSearch', '', 50), @('LaunchConditions', '', 100), @('CostInitialize', '', 800), @('FileCost', '', 900), @('CostFinalize', '', 1000), @('WelcomeDlg', 'NOT Installed', 1230), @('CareDlg', 'Installed AND NOT RESUME', 1250), @('ProgressDlg', '', 1280), @('ExecuteAction', '', 1300), @('DoneDlg', '', -1), @('StoppedDlg', '', -2), @('FailedDlg', '', -3)) { Add-Row InstallUISequence $a[0] $a[1] $a[2] }
$run = @(@('FindRelatedProducts', '', 25), @('AppSearch', '', 50), @('LaunchConditions', '', 100), @('CostInitialize', '', 800), @('FileCost', '', 900), @('CostFinalize', '', 1000), @('InstallValidate', '', 1400), @('RemoveExistingProducts', '', 1450), @('InstallInitialize', '', 1500), @('ProcessComponents', '', 1600), @('UnpublishFeatures', '', 1800), @('RemoveRegistryValues', '', 2600), @('RemoveIniValues', '', 3100), @('RemoveShortcuts', '', 3200), @('RemoveFiles', '', 3500), @('RemoveFolders', '', 3600), @('CreateFolders', '', 3700), @('InstallFiles', '', 4000), @('CreateShortcuts', '', 4500), @('WriteRegistryValues', '', 5000), @('WriteIniValues', '', 5100), @('RegisterUser', '', 6000), @('RegisterProduct', '', 6100), @('PublishFeatures', '', 6300), @('PublishProduct', '', 6400), @('InstallFinalize', '', 6600))
if (-not $Trial -or $OldIn) { $run += , @('RemoveOld', 'OLDSETUP AND NOT Installed', 750) }
foreach ($a in $run) { Add-Row InstallExecuteSequence $a[0] $a[1] $a[2] }
foreach ($a in @('CostInitialize', 800), @('FileCost', 900), @('CostFinalize', 1000), @('InstallValidate', 1400), @('InstallInitialize', 1500), @('InstallAdminPackage', 3900), @('InstallFiles', 4000), @('InstallFinalize', 6600)) { Add-Row AdminExecuteSequence $a[0] '' $a[1] }
foreach ($a in @('CostInitialize', 800), @('FileCost', 900), @('CostFinalize', 1000), @('ExecuteAction', 1300)) { Add-Row AdminUISequence $a[0] '' $a[1] }
foreach ($a in @('CostInitialize', 800), @('CostFinalize', 1000), @('InstallValidate', 1400), @('InstallInitialize', 1500), @('CreateShortcuts', 4500), @('PublishFeatures', 6300), @('PublishProduct', 6400), @('InstallFinalize', 6600)) { Add-Row AdvtExecuteSequence $a[0] '' $a[1] }
foreach ($a in @('InstallFiles', 'Copying Asymptote and its music'), @('CreateShortcuts', 'Adding shortcuts'), @('RemoveFiles', 'Removing files'), @('RemoveExistingProducts', 'Replacing the earlier version'), @('InstallValidate', 'Checking for space'), @('CostFinalize', 'Working out what is needed'), @('WriteIniValues', 'Remembering your choices'), @('RegisterProduct', 'Telling Windows about Asymptote'), @('RemoveOld', 'Removing the earlier release')) { Add-Row ActionText $a[0] $a[1] '' }

# ---------------------------------------------------------------- the wizard
foreach ($s in $steps) { Add-Row Binary $s[0] "stream:$(Join-Path $work "$($s[0]).bmp")" }; foreach ($s in @('look_light', 'look_dark', 'look_both', 'tape', 'tape_on') + @($faces | ForEach-Object { "face_$($_[0])" })) { Add-Row Binary $s "stream:$(Join-Path $work "$s.bmp")" }
Add-Row TextStyle Body 'Segoe UI' 9 $null 0; Add-Row TextStyle Title 'Bahnschrift' 19 0x5c3216 0; Add-Row TextStyle Head 'Segoe UI Semibold' 10 $null 0; Add-Row TextStyle Good 'Segoe UI Semibold' 9 0x3a6b0b 0
foreach ($u in @('bytes', 'bytes'), @('KB', 'KB'), @('MB', 'MB'), @('GB', 'GB'), @('NewFolder', 'New folder|New folder'), @('AbsentPath', '')) { Add-Row UIText $u[0] $u[1] }
$W = 480; $H = 320; $X = 168; $CW = $W - $X - 18
function New-Dialog($d, $art, $title, $attr = 3, $first = 'Next', $default = 'Next', $cancel = 'Cancel') { Add-Row Dialog $d 50 50 $W $H $attr '[ProductName] setup' $first $default $cancel; Add-Row Control $d Art Bitmap 0 0 150 $H 1 '' $art; if ($title) { Add-Row Control $d Heading Text $X 18 $CW 30 196611 '' "{\Title}$title" } }
function Add-Text($d, $n, $y, $h, $text, $attr = 3) { Add-Row Control $d $n Text $X $y $CW $h $attr '' $text }
function Add-Button($d, $n, $x, $text, $next, $w = 60, $y = 288) { Add-Row Control $d $n PushButton $x $y $w 21 3 '' $text $next }
function Add-Event($d, $c, $e, $a, $if = '1', $o = 1) { Add-Row ControlEvent $d $c $e $a $if $o }
function Add-Nav($d, $back, $next, $loop, $label = '&Next') { if ($back) { Add-Button $d Back 266 '&Back' Next; Add-Event $d Back NewDialog $back }; Add-Button $d Next 332 $label Cancel; Add-Button $d Cancel 402 'Cancel' $loop; Add-Event $d Cancel SpawnDialog CancelDlg; if ($next) { Add-Event $d Next NewDialog $next } }
function Add-Radio($d, $n, $prop, $x, $y, $w, $h, $next, $opts, $across) { Add-Row Control $d $n RadioButtonGroup $x $y $w $h 3 $prop '' $next; $k = 0; foreach ($o in $opts) { $k++; if ($across) { Add-Row RadioButton $prop $k $o[0] (($k - 1) * $across) 0 ($across - 2) 15 $o[1] } else { Add-Row RadioButton $prop $k $o[0] 0 (($k - 1) * 17) $w 15 $o[1] } } }

New-Dialog WelcomeDlg welcome 'Welcome'
Add-Text WelcomeDlg T1 58 60 "Asymptote takes you through AS and A-level Maths one level at a time, with mock exams as long as the real thing."
Add-Text WelcomeDlg T2 112 34 "This is version $version, Turing. Setup takes about a minute and needs no administrator password."
Add-Text WelcomeDlg T4 154 34 "There is a code to crack on the way. Get it right and you begin with a boost."
Add-Text WelcomeDlg T3 200 60 "Asymptote is already on this computer, and this brings it up to date. Your progress from Gauss carries on where it was. Anything older is kept in Settings, under Backups." 2
Add-Row ControlCondition WelcomeDlg T3 Show $(if ($Trial -and -not $OldIn) { 'OLDER' } else { 'OLDSETUP OR OLDER' }); Add-Nav WelcomeDlg '' YouDlg Next '&Start'

New-Dialog YouDlg you 'Who is studying?' 3 Name
Add-Text YouDlg H1 58 14 '{\Head}Your name, or a nickname'; Add-Row Control YouDlg Name Edit $X 75 190 18 3 YOURNAME '{24}' Face
Add-Text YouDlg H2 112 14 '{\Head}Pick a picture'; $i = 0; foreach ($f in $faces) { Add-Row Control YouDlg "Pic$i" Bitmap ($X + 58 * $i) 132 40 40 1 '' "face_$($f[0])"; $i++ }
Add-Radio YouDlg Face FACE $X 176 $CW 16 Back $faces 58; Add-Text YouDlg T1 206 46 'There are twenty-two to collect in the app, some for achievements. You can also make your own there, or use a PNG.'; Add-Nav YouDlg WelcomeDlg YoursDlg Name

New-Dialog YoursDlg yours 'Make it yours' 3 Course
Add-Text YoursDlg H1 56 14 '{\Head}What are you studying?'; Add-Radio YoursDlg Course COURSE $X 73 $CW 34 Look @(@('A2', 'The full A-level (9MA0)'), @('AS', 'AS only (8MA0)'))
Add-Text YoursDlg H2 118 14 '{\Head}How should it look?'; Add-Radio YoursDlg Look LOOK $X 135 $CW 16 Music @(@('system', 'Match Windows'), @('light', 'Light'), @('dark', 'Dark')) 96
foreach ($l in @('PicBoth', 'look_both', 'system'), @('PicLight', 'look_light', 'light'), @('PicDark', 'look_dark', 'dark')) { Add-Row Control YoursDlg $l[0] Bitmap $X 156 142 75 $(if ($l[2] -eq 'system') { 1 } else { 0 }) '' $l[1]; Add-Row ControlCondition YoursDlg $l[0] Show "LOOK = `"$($l[2])`""; Add-Row ControlCondition YoursDlg $l[0] Hide "LOOK <> `"$($l[2])`"" }
Add-Row Control YoursDlg Music CheckBox $X 242 $CW 16 3 MUSIC 'Play lo-fi music while I study' Back; Add-Text YoursDlg Later 262 14 'You can change all of this later in Settings.'; Add-Nav YoursDlg YouDlg AiDlg Course

New-Dialog AiDlg gemini 'Would you like an AI marker?' 3 Ai
Add-Text AiDlg T1 58 46 'Google Gemini can mark your written explanations and proofs against the mark scheme, and say why. It is optional, and you can always change its marks.'
Add-Radio AiDlg Ai AI $X 110 $CW 34 Key @(@('later', 'Not now. I can add it later in Settings'), @('now', 'Yes, I have a Gemini key')); Add-Text AiDlg H1 154 14 '{\Head}Paste your key' 2; Add-Row Control AiDlg Key Edit $X 171 $CW 18 2097154 AIKEY '{200}' Link
Add-Row Control AiDlg Link Hyperlink $X 196 $CW 16 3 '' 'No key? <a href="https://aistudio.google.com/apikey">Get one free from Google AI Studio</a>' Back
Add-Text AiDlg T2 218 60 'The key is locked to your Windows account, and moves to your Asymptote account if you sign in. When marking, the question and your answer are sent to Google, so leave out anything personal.' 2
foreach ($c in 'H1', 'Key', 'T2') { Add-Row ControlCondition AiDlg $c Show 'AI = "now"'; Add-Row ControlCondition AiDlg $c Hide 'AI <> "now"' }
Add-Nav AiDlg YoursDlg '' Ai; Add-Event AiDlg Next '[AIKEY]' '{}' 'AI <> "now"' 1; Add-Event AiDlg Next NewDialog WhereDlg '1' 2

New-Dialog WhereDlg where 'Where should it go?' 3 Folder
Add-Text WhereDlg H1 58 14 '{\Head}Folder'; Add-Row Control WhereDlg Folder PathEdit $X 76 220 18 11 _Browse '' Change; Add-Button WhereDlg Change 394 '&Change...' Desktop 68 74
Add-Event WhereDlg Change SpawnDialog BrowseDlg; Add-Text WhereDlg Size 100 16 "It takes about $([math]::Ceiling((Get-Item $App).Length / 1MB)) MB, most of it music."
Add-Text WhereDlg H2 132 14 '{\Head}Shortcuts'; Add-Row Control WhereDlg Desktop CheckBox $X 150 $CW 16 3 DESKTOP 'Put Asymptote on my desktop' Back; Add-Text WhereDlg Menu 170 16 'It is always added to the Start menu.'
Add-Nav WhereDlg AiDlg '' Folder; Add-Event WhereDlg Next SetTargetPath '[_Browse]' '1' 1; Add-Event WhereDlg Next NewDialog ReadyDlg '1' 2

New-Dialog ReadyDlg ready 'Ready when you are'
Add-Text ReadyDlg T1 54 30 'Choose Install to begin, or Back to change something. But first, the code.'
foreach ($t in @('Tape', 'tape', 1), @('TapeOn', 'tape_on', 0)) { Add-Row Control ReadyDlg $t[0] Bitmap $X 88 294 75 $t[2] '' $t[1] }; Add-Row ControlCondition ReadyDlg Tape Hide 'CODE = "42"'; Add-Row ControlCondition ReadyDlg Tape Show 'CODE <> "42"'; Add-Row ControlCondition ReadyDlg TapeOn Show 'CODE = "42"'; Add-Row ControlCondition ReadyDlg TapeOn Hide 'CODE <> "42"'
Add-Text ReadyDlg Q1 170 30 "Turing's machines read a tape of 0s and 1s. Each square is worth twice the one to its right. What number is on this one?"
Add-Radio ReadyDlg Code CODE $X 206 $CW 16 Back @(@('21', '21'), @('42', '42'), @('101', '101010'), @('64', '64')) 73; Add-Text ReadyDlg R0 230 46 'A right answer earns half as much XP again on your first ten questions.'
foreach ($r in @('R1', '21', '{\Head}Close. The last square counts 1s, and it holds a 0, so the whole tape is worth twice that.'), @('R2', '42', "{\Good}Cracked it: 32 + 8 + 2. A boost is waiting for you in the app. It's also the answer to life, the universe and everything."), @('R3', '101', '{\Head}Those are the squares as written. Add up what each 1 is worth: 32, then 8, then 2.'), @('R4', '64', '{\Head}That would be a 1 in the next square along, with 0s after it. Add up the 1s you can see.')) { Add-Text ReadyDlg $r[0] 230 46 $r[2] 2; Add-Row ControlCondition ReadyDlg $r[0] Show "CODE = `"$($r[1])`""; Add-Row ControlCondition ReadyDlg $r[0] Hide "CODE <> `"$($r[1])`"" }
Add-Row ControlCondition ReadyDlg R0 Hide 'CODE'; Add-Nav ReadyDlg WhereDlg '' Code '&Install'; Add-Event ReadyDlg Next EndDialog Return 'OutOfDiskSpace <> 1' 1; Add-Event ReadyDlg Next SpawnDialog SpaceDlg 'OutOfDiskSpace = 1' 2

New-Dialog ProgressDlg progress 'Getting closer' 5 Cancel Cancel
Add-Text ProgressDlg T1 58 34 'Asymptote is being set up. It carries about seventy lo-fi tracks, so this can take a minute.'; Add-Row Control ProgressDlg Bar ProgressBar $X 108 $CW 12 65537 '' 'Progress'; Add-Row Control ProgressDlg Doing Text $X 126 $CW 16 3 '' ''
Add-Text ProgressDlg T2 160 100 "While you wait: Alan Turing, who this version is named after, was a keen long-distance runner with a marathon best of about 2 hours 46. In 1936 he proved that no program can look at every other program and always say whether it will finish. This one will."
Add-Button ProgressDlg Cancel 402 'Cancel' Cancel; Add-Event ProgressDlg Cancel SpawnDialog CancelDlg; Add-Row EventMapping ProgressDlg Bar SetProgress Progress; Add-Row EventMapping ProgressDlg Doing ActionText Text

New-Dialog DoneDlg done '' 3 Next Next Next
foreach ($t in @('H1', '{\Title}You have arrived', 'REMOVE <> "ALL" AND NOT YOURNAME'), @('H3', '{\Title}You have arrived, [YOURNAME]', 'REMOVE <> "ALL" AND YOURNAME'), @('H2', '{\Title}Asymptote is removed', 'REMOVE = "ALL"')) { Add-Row Control DoneDlg $t[0] Text $X 18 $CW 30 2 '' $t[1]; Add-Row ControlCondition DoneDlg $t[0] Show $t[2] }
foreach ($t in @('T1', 'Asymptote is ready. You can open it from the Start menu at any time.', 'REMOVE <> "ALL"'), @('T2', 'Your progress is still on this computer, so you can install Asymptote again and carry on.', 'REMOVE = "ALL"')) { Add-Text DoneDlg $t[0] 58 40 $t[1] 2; Add-Row ControlCondition DoneDlg $t[0] Show $t[2] }
Add-Row Control DoneDlg Open CheckBox $X 108 $CW 16 2 LAUNCH 'Open Asymptote now' Next; Add-Row ControlCondition DoneDlg Open Show 'NOT Installed'; Add-Button DoneDlg Next 402 '&Finish' Open
Add-Event DoneDlg Next DoAction LaunchApp 'LAUNCH = "1" AND NOT Installed' 1; Add-Event DoneDlg Next EndDialog Return '1' 2
foreach ($b in @('StoppedDlg', 'Setup was stopped', 'Nothing on this computer was changed. Run setup again whenever you like.'), @('FailedDlg', 'Setup did not finish', 'Something went wrong, and the changes were undone. If Asymptote is open, close it and run setup again.')) { New-Dialog $b[0] where $b[1] 3 Next Next Next; Add-Text $b[0] T1 58 50 $b[2]; Add-Button $b[0] Next 402 '&Close' Next; Add-Event $b[0] Next EndDialog Exit }
New-Dialog CareDlg ready 'Asymptote is installed' 3 Repair Repair; Add-Text CareDlg T1 58 34 'What would you like to do?'; Add-Button CareDlg Repair $X '&Repair' Remove 90 100; Add-Text CareDlg T2 126 16 'Puts back any missing or damaged files.'; Add-Button CareDlg Remove $X 'Re&move' Cancel 90 154; Add-Text CareDlg T3 180 16 'Your progress stays on this computer.'
Add-Button CareDlg Cancel 402 'Cancel' Repair; Add-Event CareDlg Cancel SpawnDialog CancelDlg; Add-Event CareDlg Repair ReinstallMode amus '1' 1; Add-Event CareDlg Repair Reinstall ALL '1' 2; Add-Event CareDlg Repair EndDialog Return '1' 3; Add-Event CareDlg Remove Remove ALL '1' 1; Add-Event CareDlg Remove EndDialog Return '1' 2

# small boxes
function New-Box($d, $text, $h, $attr, $first) { Add-Row Dialog $d 50 50 280 $h $attr '[ProductName] setup' $first $first $first; if ($text) { Add-Row Control $d Text Text 18 16 244 ($h - 56) 3 '' $text } }
New-Box CancelDlg 'Stop setting up Asymptote?' 84 3 No; Add-Button CancelDlg No 206 '&Keep going' Yes 60 52; Add-Button CancelDlg Yes 140 '&Stop' No 60 52; Add-Event CancelDlg Yes EndDialog Exit; Add-Event CancelDlg No EndDialog Return
New-Box SpaceDlg 'There is not enough space on that drive. Go back and choose another folder, or free some space first.' 100 3 OK; Add-Button SpaceDlg OK 206 'OK' OK 60 68; Add-Event SpaceDlg OK EndDialog Return
Add-Row Dialog ErrorDlg 50 50 330 120 65543 '[ProductName] setup' ErrorText '' ''; Add-Row Control ErrorDlg ErrorText Text 18 14 294 66 3 '' ''
$i = 0; foreach ($b in @('A', 'Cancel', 'ErrorAbort'), @('C', 'Cancel', 'ErrorCancel'), @('I', '&Ignore', 'ErrorIgnore'), @('N', '&No', 'ErrorNo'), @('O', 'OK', 'ErrorOk'), @('R', '&Try again', 'ErrorRetry'), @('Y', '&Yes', 'ErrorYes')) { Add-Button ErrorDlg $b[0] 100 $b[1] '' 60 88; Add-Event ErrorDlg $b[0] EndDialog $b[2] }
New-Box FilesInUse 'Asymptote is open. Close its window, then choose Try again.' 150 19 Retry; Add-Row Control FilesInUse List ListBox 18 46 244 60 7 FileInUseProcess; Add-Button FilesInUse Retry 140 '&Try again' Exit 60 118; Add-Button FilesInUse Exit 206 'Cancel' Retry 60 118; Add-Event FilesInUse Retry EndDialog Retry; Add-Event FilesInUse Exit EndDialog Exit
Add-Row Dialog BrowseDlg 50 50 330 260 3 'Choose a folder' Drives OK Cancel; Add-Row Control BrowseDlg Drives DirectoryCombo 18 18 232 80 393227 _Browse '' Up
Add-Button BrowseDlg Up 258 'U&p' New 54 16; Add-Event BrowseDlg Up DirectoryListUp 0; Add-Row Control BrowseDlg List DirectoryList 18 44 294 126 15 _Browse '' Path; Add-Button BrowseDlg New 18 '&New folder' List 80 178; Add-Event BrowseDlg New DirectoryListNew 0
Add-Row Control BrowseDlg Path PathEdit 18 204 294 18 11 _Browse '' OK; Add-Button BrowseDlg OK 186 'OK' Cancel 60 230; Add-Button BrowseDlg Cancel 252 'Cancel' Drives 60 230; Add-Event BrowseDlg OK SetTargetPath '[_Browse]' '1' 1; Add-Event BrowseDlg OK EndDialog Return '1' 2; Add-Event BrowseDlg Cancel Reset 0 '1' 1; Add-Event BrowseDlg Cancel EndDialog Return '1' 2
foreach ($c in 'MUSIC', 'DESKTOP', 'LAUNCH') { Add-Row CheckBox $c '1' }

$p.Run('INSERT INTO `_Streams` (`Name`, `Data`) VALUES (?, ?)', @('app.cab', "stream:$(Join-Path $work 'app.cab')"))
$p.Info(@('2', "$name setup", '3', 'A-level Maths trainer', '4', 'Asymptote', '7', 'x64;1033', '9', [Guid]::NewGuid().ToString('B').ToUpper(), '18', 'msi.ps1'), 500, 10)
$p.Save(); $p.Dispose(); "Built $(Split-Path $Out -Leaf) ($([math]::Round((Get-Item $Out).Length / 1MB)) MB), version $version"
