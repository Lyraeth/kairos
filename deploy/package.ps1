# Builds everything a release offers for Windows into dist\.
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')

# Without this the programs need a Visual C++ runtime that not every computer has...
$env:RUSTFLAGS = '-C target-feature=+crt-static'
cargo build --release --locked --manifest-path agent/Cargo.toml --target-dir target/windows --features background
if ($LASTEXITCODE -ne 0) { throw 'The build failed.' }

New-Item -ItemType Directory -Force dist | Out-Null
$archive = 'dist/kairos-windows.zip'
Compress-Archive -Force target/windows/release/kairos.exe, target/windows/release/kairos-background.exe $archive
(Get-FileHash $archive -Algorithm SHA256).Hash | Set-Content -Encoding ascii "$archive.sha256"
# Tells `kairos update` which version this is.
git rev-parse HEAD | Set-Content -Encoding ascii dist/commit.txt
Copy-Item deploy/install.ps1 dist/
