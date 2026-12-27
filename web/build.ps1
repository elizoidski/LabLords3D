# Builds the browser version into target\web, ready for the gh-pages branch, without any folder names from this PC inside.
# Needs once: rustup target add wasm32-unknown-unknown
$root = Split-Path $PSScriptRoot
Set-Location $root
$cargo = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
$rustup = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { "$env:USERPROFILE\.rustup" }
# (these replace the flags in .cargo\config.toml, so those are repeated here; a later match wins)
$flags = @('-C', 'link-arg=-zstack-size=16777216', '-C', 'link-arg=--allow-undefined', "--remap-path-prefix=$env:USERPROFILE=home", "--remap-path-prefix=$rustup=rustup", "--remap-path-prefix=$cargo=cargo", "--remap-path-prefix=$root=lablords")
$env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1f
& "$cargo\bin\cargo.exe" build --release --target wasm32-unknown-unknown
$code = $LASTEXITCODE
$env:CARGO_ENCODED_RUSTFLAGS = $null
if ($code -ne 0) { exit $code }
$out = "$root\target\web"
if (Test-Path $out) { Remove-Item -Recurse -Force $out }
New-Item -ItemType Directory "$out\voices" | Out-Null
Copy-Item "$root\target\wasm32-unknown-unknown\release\lablords.wasm" $out
Copy-Item "$root\web\*.js", "$root\web\*.png", "$root\web\*.webp", "$root\web\manifest.webmanifest", "$root\web\LICENSE-MIT.txt", "$root\assets\FONTS-LICENSE.txt" $out -ErrorAction SilentlyContinue
Copy-Item "$root\assets\voices\*.wav" "$out\voices"
$wasm = Get-Item "$out\lablords.wasm"
$build = (Get-FileHash $wasm).Hash.Substring(0, 12)
$page = [IO.File]::ReadAllText("$root\web\index.html").Replace('BUILD', $build).Replace('WASM_SIZE', "$($wasm.Length)")
$page = $page -replace 'src="(\w+)\.js"', "src=`"`$1.js?v=$build`""
[IO.File]::WriteAllText("$out\index.html", $page)
[IO.File]::WriteAllText("$out\.nojekyll", '')
"target\web is ready: {0:N1} MB game, build $build" -f ($wasm.Length / 1MB)
