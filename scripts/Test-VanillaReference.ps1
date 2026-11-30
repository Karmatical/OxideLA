[CmdletBinding()]
param([string] $GameDirectory)

$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
if (-not $GameDirectory) {
    $GameDirectory = (Get-Content -LiteralPath (Join-Path $projectRoot '.local/reference-path.txt') -Raw).Trim()
}
$gameRoot = (Resolve-Path -LiteralPath $GameDirectory).Path
$instanceRoot = Split-Path -Parent $gameRoot
$multiMcRoot = Split-Path -Parent (Split-Path -Parent $instanceRoot)
$pack = Get-Content -LiteralPath (Join-Path $instanceRoot 'mmc-pack.json') -Raw | ConvertFrom-Json
$enabled = @($pack.components | Where-Object { $_.disabled -ne $true })
$minecraft = @($enabled | Where-Object { $_.uid -eq 'net.minecraft' })
if ($minecraft.Count -ne 1 -or $minecraft[0].version -ne 'b1.7.3') {
    throw 'The reference must select Minecraft b1.7.3.'
}
if (@($enabled | Where-Object { $_.uid -notin @('net.minecraft', 'org.lwjgl') }).Count) {
    throw 'The reference has additional enabled components.'
}
foreach ($folder in @('jarmods', 'patches', '.minecraft/mods', '.minecraft/coremods')) {
    $candidate = Join-Path $instanceRoot $folder
    if ((Test-Path -LiteralPath $candidate) -and @(Get-ChildItem -LiteralPath $candidate -File -Recurse -Force).Count) {
        throw "The reference has files under $folder. Inspect them before using it for comparisons."
    }
}
foreach ($texture in @('terrain.png', 'gui/gui.png', 'gui/icons.png', 'mob/char.png')) {
    if (Test-Path -LiteralPath (Join-Path $gameRoot $texture)) {
        throw "The reference has a loose texture override: $texture"
    }
}
$optionsPath = Join-Path $gameRoot 'options.txt'
if (Test-Path -LiteralPath $optionsPath) {
    $selectedPack = @(Get-Content -LiteralPath $optionsPath | Where-Object { $_ -match '^skin:' })
    if ($selectedPack.Count -and $selectedPack[-1] -ne 'skin:Default') {
        throw 'The reference must use the Default texture pack.'
    }
}
$jar = Join-Path $multiMcRoot 'libraries/com/mojang/minecraft/b1.7.3/minecraft-b1.7.3-client.jar'
# Mojang version metadata verified on 2026-11-04; no game download is needed.
$expectedHash = '43db9b498cb67058d2e12d394e6507722e71bb45'
$actualHash = (Get-FileHash -LiteralPath $jar -Algorithm SHA1).Hash.ToLowerInvariant()
if ($actualHash -ne $expectedHash) { throw 'Client JAR differs from the official Beta 1.7.3 binary.' }
Write-Output "Verified vanilla Beta 1.7.3: $gameRoot"
Write-Output "Client SHA-1: $actualHash"
