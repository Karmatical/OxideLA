# Builds the browser version into target/web (DocOps docs/WEB.md) and, with -Serve, serves it on
# http://127.0.0.1:<Port>/. Needs the wasm32-unknown-unknown target and wasm-bindgen-cli at
# the wasm-bindgen version in Cargo.lock. No game files are part of the build.
[CmdletBinding()]
param(
    [switch] $Serve,
    [int] $Port = 8080
)

$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $projectRoot
try {
    $lock = Get-Content -Raw Cargo.lock
    $bindgen = [regex]::Match($lock, 'name = "wasm-bindgen"\r?\nversion = "([^"]+)"').Groups[1].Value
    if (-not (Get-Command wasm-bindgen -ErrorAction SilentlyContinue)) {
        throw "wasm-bindgen is missing. Install it with: cargo install wasm-bindgen-cli --version $bindgen --locked"
    }
    $installed = (& wasm-bindgen --version) -replace '^wasm-bindgen\s+', ''
    if ($installed -ne $bindgen) {
        throw "wasm-bindgen $installed does not match Cargo.lock's $bindgen. Run: cargo install wasm-bindgen-cli --version $bindgen --locked"
    }
    & cargo build --release --locked -p oxide-client --target wasm32-unknown-unknown
    if ($LASTEXITCODE -ne 0) { throw "Build failed with code $LASTEXITCODE." }
    $out = Join-Path $projectRoot 'target/web'
    New-Item -ItemType Directory -Force -Path (Join-Path $out 'pkg') | Out-Null
    & wasm-bindgen --target web --no-typescript --out-name oxide --out-dir (Join-Path $out 'pkg') `
        target/wasm32-unknown-unknown/release/oxide-client.wasm
    if ($LASTEXITCODE -ne 0) { throw "wasm-bindgen failed with code $LASTEXITCODE." }
    Copy-Item -Force web/index.html (Join-Path $out 'index.html')
    Write-Host "Built $out"
    if ($Serve) {
        Write-Host "Serving http://127.0.0.1:$Port/ (Ctrl+C stops)"
        & python -m http.server $Port --bind 127.0.0.1 --directory $out
    }
} finally {
    Pop-Location
}
