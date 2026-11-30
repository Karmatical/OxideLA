[CmdletBinding()]
param([string] $JavaHome)
$ErrorActionPreference = 'Stop'
$traceArguments = @((Join-Path $PSScriptRoot 'trace-texture-pack-parity.py'), '--check')
if ($JavaHome) { $traceArguments += @('--jdk', (Join-Path $JavaHome 'bin')) }
& python @traceArguments
if ($LASTEXITCODE -ne 0) { throw 'RetroMCP texture-pack parity check failed.' }
Write-Output 'Texture-pack metadata, discovery, resource fallback, selection and cache identity match the executed Beta Java classes.'
