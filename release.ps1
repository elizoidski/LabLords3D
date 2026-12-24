# Builds the game for sharing: target\release\lablords.exe, without any folder names from this PC inside.
Set-Location $PSScriptRoot
$cargo = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
$rustup = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { "$env:USERPROFILE\.rustup" }
# (these replace the flags in .cargo\config.toml, so the stack size is repeated here; a later match wins)
$flags = @('-C', 'link-arg=-Wl,--stack,16777216', "--remap-path-prefix=$env:USERPROFILE=home", "--remap-path-prefix=$rustup=rustup", "--remap-path-prefix=$cargo=cargo", "--remap-path-prefix=$PSScriptRoot=lablords")
$env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1f
& "$cargo\bin\cargo.exe" build --release --offline
$env:CARGO_ENCODED_RUSTFLAGS = $null
exit $LASTEXITCODE