# Release build that keeps local folder names (e.g. the Windows user name in
# the Cargo registry path) out of the executable.
$ErrorActionPreference = 'Stop'

$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
$rustupHome = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path $env:USERPROFILE '.rustup' }

# CARGO_ENCODED_RUSTFLAGS uses 0x1F as separator, so paths may contain spaces.
$flags = @(
    "--remap-path-prefix=$cargoHome=cargo",
    "--remap-path-prefix=$rustupHome=rustup",
    "--remap-path-prefix=$PSScriptRoot=."
)
$env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1F
try {
    Push-Location $PSScriptRoot
    cargo build --release @args
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    Pop-Location
    Remove-Item Env:\CARGO_ENCODED_RUSTFLAGS -ErrorAction SilentlyContinue
}
