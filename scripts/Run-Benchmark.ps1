# Builds the optimized client and runs Oxide's standard benchmark (DocOps docs/BENCHMARK.md).
# Each run writes one JSON record; exit code 2 from the client means the record is invalid.
[CmdletBinding()]
param(
    [ValidateRange(1, 20)][int] $Runs = 1,
    [string] $OutputDirectory = '.local/benchmarks',
    [ValidateSet('auto', 'vulkan', 'dx12', 'metal', 'opengl')][string] $GraphicsBackend,
    [string] $Assets
)

$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $projectRoot
try {
    & cargo build --release --locked -p oxide-client
    if ($LASTEXITCODE -ne 0) { throw "Build failed with code $LASTEXITCODE." }
    $client = Join-Path $projectRoot 'target/release/oxide-client.exe'
    New-Item -ItemType Directory -Force -Path $OutputDirectory | Out-Null
    $stamp = (Get-Date).ToUniversalTime().ToString('yyyyMMddTHHmmssZ')
    $invalid = 0
    for ($run = 1; $run -le $Runs; $run++) {
        $record = Join-Path $OutputDirectory "$stamp-$run.json"
        $clientArguments = @('--benchmark', $record)
        if ($GraphicsBackend) { $clientArguments += @('--graphics-backend', $GraphicsBackend) }
        if ($Assets) { $clientArguments += @('--assets', $Assets) }
        Write-Host "Benchmark run $run of $Runs -> $record"
        & $client @clientArguments
        if ($LASTEXITCODE -eq 2) { $invalid++ }
        elseif ($LASTEXITCODE -ne 0) { throw "Benchmark run $run failed with code $LASTEXITCODE." }
    }
    if ($invalid -gt 0) { Write-Warning "$invalid of $Runs runs were invalid; see each record's validity." }
} finally {
    Pop-Location
}
