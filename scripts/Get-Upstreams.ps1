[CmdletBinding()]
param()

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Invoke-CheckedGit {
    param([Parameter(Mandatory = $true)][string[]] $GitArguments)

    $gitOutput = & git @GitArguments
    if ($LASTEXITCODE -ne 0) {
        throw "Git failed with exit code $LASTEXITCODE."
    }
    return $gitOutput
}

$null = Get-Command git -ErrorAction Stop
$projectRoot = Split-Path -Parent $PSScriptRoot
$sourceLock = Get-Content -LiteralPath (Join-Path $projectRoot 'upstreams.lock.json') -Raw | ConvertFrom-Json
$upstreamRoot = [System.IO.Path]::GetFullPath((Join-Path $projectRoot 'upstream'))
$upstreamPrefix = $upstreamRoot + [System.IO.Path]::DirectorySeparatorChar
$null = New-Item -ItemType Directory -Path $upstreamRoot -Force

foreach ($repository in $sourceLock.repositories) {
    $destination = [System.IO.Path]::GetFullPath((Join-Path $projectRoot $repository.path))
    if (-not $destination.StartsWith($upstreamPrefix, [System.StringComparison]::OrdinalIgnoreCase)) {
        throw "Source path must be inside upstream/: $($repository.path)"
    }
    if ($repository.commit -notmatch '^[0-9a-f]{40}$') {
        throw "Invalid full commit SHA for $($repository.name)."
    }

    if (Test-Path -LiteralPath $destination) {
        if (-not (Test-Path -LiteralPath (Join-Path $destination '.git'))) {
            throw "Existing directory is not a Git checkout: $destination"
        }
        $actualOrigin = Invoke-CheckedGit -GitArguments @('-C', $destination, 'remote', 'get-url', 'origin')
        if ($actualOrigin -ne $repository.url) {
            throw "Origin differs from the source lock for $($repository.name). Existing files were preserved."
        }
        $actualCommit = Invoke-CheckedGit -GitArguments @('-C', $destination, 'rev-parse', 'HEAD')
        if ($actualCommit -ne $repository.commit) {
            throw "Revision differs from the source lock for $($repository.name). Existing files were preserved."
        }
        $workingChanges = Invoke-CheckedGit -GitArguments @('-C', $destination, 'status', '--porcelain')
        if ($workingChanges) {
            Write-Warning "$($repository.name) has local changes; they were preserved."
        }
    } else {
        Write-Host "Downloading $($repository.name)..."
        Invoke-CheckedGit -GitArguments @('clone', '--depth', '1', '--no-checkout', $repository.url, $destination)
        $downloadedCommit = Invoke-CheckedGit -GitArguments @('-C', $destination, 'rev-parse', 'HEAD')
        if ($downloadedCommit -ne $repository.commit) {
            Invoke-CheckedGit -GitArguments @('-C', $destination, 'fetch', '--depth', '1', 'origin', $repository.commit)
        }
        Invoke-CheckedGit -GitArguments @('-C', $destination, 'checkout', '--detach', $repository.commit)
    }

    Write-Host "$($repository.name): $($repository.commit)"
}
