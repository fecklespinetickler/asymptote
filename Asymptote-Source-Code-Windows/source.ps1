# Copies the source code to a folder of its own: the Rust program, its screens, the build scripts and the guide.
# Left out: music, saves, finished programs, build files, and the Google client secret.
param([Parameter(Mandatory)][string]$To)
$ErrorActionPreference = 'Stop'; $root = $PSScriptRoot
if (Test-Path -LiteralPath $To) { if (@(Get-ChildItem -LiteralPath $To -Force).Count -and -not (Test-Path -LiteralPath (Join-Path $To 'rust\src\main.rs'))) { throw "$To already holds something else" } }
New-Item -ItemType Directory -Force $To | Out-Null
$skip = '\\(target[\w-]*|obj|bin)\\|\.(exe|dll|msi|wasm|webm|log)$'; $n = 0
foreach ($d in 'rust', 'src') { foreach ($f in Get-ChildItem (Join-Path $root $d) -Force | Where-Object { $_.Name -notlike 'target*' } | ForEach-Object { if ($_.PSIsContainer) { Get-ChildItem $_.FullName -Recurse -File -Force } else { $_ } }) { $rel = $f.FullName.Substring($root.Length + 1); if (('\' + $rel) -match $skip -and $f.Name -ne 'WebView2Loader.dll') { continue }; $out = Join-Path $To $rel; New-Item -ItemType Directory -Force (Split-Path $out) | Out-Null; Copy-Item -LiteralPath $f.FullName $out -Force; $n++ } }
foreach ($f in Get-ChildItem $root -File | Where-Object { $_.Extension -in '.ps1', '.md', '.rules' }) { Copy-Item -LiteralPath $f.FullName $To -Force; $n++ }
$a = Join-Path $To 'rust\ui\js\accounts.js'; $u = New-Object Text.UTF8Encoding $false; [IO.File]::WriteAllText($a, ([IO.File]::ReadAllText($a) -replace "googleSecret: '[^']*'", "googleSecret: ''"), $u)
foreach ($f in Get-ChildItem -LiteralPath $To -Recurse -File | Where-Object { $_.Length -lt 5MB }) { if ([IO.File]::ReadAllText($f.FullName) -match 'GOCSPX-[A-Za-z0-9_-]{20}') { throw "A secret is still in $($f.Name)" } }
"$n source files in $To"