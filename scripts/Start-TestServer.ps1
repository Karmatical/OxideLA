[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string] $Jar,
    [ValidateRange(1024, 65535)][int] $Port = 25566,
    [string] $Java = 'java'
)
$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
$serverJar = (Resolve-Path -LiteralPath $Jar).Path
$serverHome = Join-Path $projectRoot '.local/vanilla-test'
$null = New-Item -ItemType Directory -Path $serverHome -Force
$config = Join-Path $serverHome 'server.properties'
if (-not (Test-Path -LiteralPath $config)) {
    @"
server-ip=127.0.0.1
server-port=$Port
online-mode=false
level-name=world
level-seed=173
allow-flight=true
view-distance=3
spawn-monsters=false
spawn-animals=false
"@ | Set-Content -LiteralPath $config -Encoding ascii
    'oxide_parity' | Set-Content -LiteralPath (Join-Path $serverHome 'ops.txt') -Encoding ascii
}
Push-Location -LiteralPath $serverHome
try {
    Write-Host "Starting supplied Beta Java server in isolated directory: $serverHome"
    Write-Host 'Use the stop console command to save and exit.'
    & $Java -Xms256M -Xmx1024M -jar $serverJar nogui
    if ($LASTEXITCODE -ne 0) { throw "Java server exited with code $LASTEXITCODE." }
} finally { Pop-Location }
