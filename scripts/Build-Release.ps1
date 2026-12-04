[CmdletBinding()]
param(
    [string] $Target,
    [string] $OutputDir,
    [switch] $SkipBuild
)
$ErrorActionPreference = 'Stop'
$arguments = @(Join-Path $PSScriptRoot 'package-release.py')
if ($Target) { $arguments += @('--target', $Target) }
if ($OutputDir) { $arguments += @('--output-dir', $OutputDir) }
if ($SkipBuild) { $arguments += '--skip-build' }
& python @arguments
if ($LASTEXITCODE -ne 0) { throw 'Release packaging failed.' }
