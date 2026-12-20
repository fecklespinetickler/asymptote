# Builds dist\Asymptote.html: the whole app in one file that opens in a browser, with nothing to install.
# Needs Rust with its web target: rustup target add wasm32-unknown-unknown
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot; $ui = Join-Path $root 'rust\ui'
$cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
if (-not (Test-Path $cargo)) { $cargo = (Get-Command cargo).Source }
$env:Path = "$(Split-Path $cargo);$env:Path"
Push-Location (Join-Path $root 'rust')
try { & $cargo build -p web --target wasm32-unknown-unknown --release --offline; if ($LASTEXITCODE -ne 0) { throw 'Build failed' } } finally { Pop-Location }

function Read-Text($name) { [IO.File]::ReadAllText((Join-Path $ui $name)) }
$wasm = [IO.File]::ReadAllBytes((Join-Path $root 'rust\target\wasm32-unknown-unknown\release\web.wasm'))
$packed = New-Object IO.MemoryStream
$zip = New-Object IO.Compression.GZipStream($packed, [IO.Compression.CompressionLevel]::Optimal); $zip.Write($wasm, 0, $wasm.Length); $zip.Dispose()
$engine = [Convert]::ToBase64String($packed.ToArray())
$icon = 'data:image/svg+xml;base64,' + [Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes((Read-Text 'icon.svg')))

# The policy lets the page run its own code and nothing else: it can contact only Google's sign-in, save and Gemini addresses. Music is read from the folder beside it.
$policy = "default-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval'; style-src 'unsafe-inline'; img-src data:; font-src data:; connect-src https://identitytoolkit.googleapis.com https://securetoken.googleapis.com https://firestore.googleapis.com https://generativelanguage.googleapis.com; media-src 'self' file:; base-uri 'none'; form-action 'none'"
$early = "try{var l=localStorage.getItem('asymptote-look')||'system';document.documentElement.dataset.mode=l==='dark'||(l==='system'&&matchMedia('(prefers-color-scheme: dark)').matches)?'dark':'light'}catch(e){}"
$page = Read-Text 'index.html'
function Set-Part($from, $to) { if (-not $script:page.Contains($from)) { throw "index.html no longer contains: $from" }; $script:page = $script:page.Replace($from, $to) }
$tracks = @(Get-ChildItem (Join-Path $root 'dist\music') -Filter '*.webm' -ErrorAction SilentlyContinue).Count
Set-Part '<html lang="en-GB">' ('<html lang="en-GB" class="web" data-theme="paper" data-ost="' + $tracks + '">')
Set-Part 'initial-scale=1">' "initial-scale=1`">`n<meta http-equiv=`"Content-Security-Policy`" content=`"$policy`">`n<script>$early</script>"
Set-Part '<link rel="stylesheet" href="/style.css">' "<style>`n$(Read-Text 'style.css')$(Read-Text 'web.css')</style>"
Set-Part '<script src="/sound.js"></script>' "<script type=`"application/octet-stream`" id=`"engine`">$engine</script>`n<script>`n$(Read-Text 'web.js')</script>`n<script>`n$(Read-Text 'sound.js')</script>"
foreach ($f in 'music.js', 'scene.js', 'motion.js', 'board.js', 'graph.js', 'calc.js', 'notes.js', 'me.js', 'accounts.js', 'cloud.js', 'app.js', 'friends.js') { Set-Part "<script src=`"/$f`"></script>" "<script>`n$(Read-Text $f)</script>" }
$page = $page -replace "(googleId|googleSecret): '[^']*'", "`$1: ''" # only the Windows version uses these
if ($page -match 'GOCSPX-[A-Za-z0-9_-]{20}') { throw 'The web page must not hold the Google client secret' }
Set-Part '/icon.svg' $icon
Set-Part 'url("/math.ttf")' ('url(data:font/ttf;base64,' + [Convert]::ToBase64String([IO.File]::ReadAllBytes((Join-Path $ui 'math.ttf'))) + ')')
$out = Join-Path $root 'dist\Asymptote.html'
[IO.File]::WriteAllText($out, $page, (New-Object Text.UTF8Encoding $false))
"Built dist\Asymptote.html ({0:N0} KB; engine {1:N0} KB before packing)" -f ((Get-Item $out).Length / 1KB), ($wasm.Length / 1KB)
