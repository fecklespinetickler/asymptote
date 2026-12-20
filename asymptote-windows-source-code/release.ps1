# Makes the folder to hand out, from the finished files in dist:
#   Windows\Asymptote-Setup.msi   setup wizard (for the current user, no administrator rights)
#   Windows\Asymptote.exe         the app on its own, with nothing to install
#   Web\Asymptote.html            the whole app in one page, with its music in the folder beside it
# -To chooses the folder. -Build runs build.ps1 -Test and build-web.ps1 first.
param([string]$To, [switch]$Build)
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot; if (-not $To) { $To = Join-Path $root 'release' }
if ($Build) { & (Join-Path $root 'build.ps1') -Test; & (Join-Path $root 'build-web.ps1') }
$app = Join-Path $root 'dist\Asymptote.exe'; $page = Join-Path $root 'dist\Asymptote.html'
foreach ($f in $app, $page) { if (-not (Test-Path $f)) { throw "Missing $f. Run release.ps1 -Build." } }
$win = Join-Path $To 'Windows'; $web = Join-Path $To 'Web'; $songs = Join-Path $web 'music'
New-Item -ItemType Directory -Force $win, $songs | Out-Null
& (Join-Path $root 'msi.ps1') -Out (Join-Path $win 'Asymptote-Setup.msi')
Copy-Item $app $win -Force; Copy-Item $page $web -Force
Copy-Item (Join-Path $root 'dist\music\*.webm') $songs -Force
Copy-Item (Join-Path $root 'src\read-me.txt') (Join-Path $To 'Read me.txt') -Force
Get-ChildItem $win, $web -File | ForEach-Object { "$($_.Directory.Name)\$($_.Name)  $([math]::Round($_.Length / 1KB)) KB" }
"Music files: $((Get-ChildItem $songs -File).Count)"