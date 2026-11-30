[CmdletBinding()]
param([string] $JavaHome)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if (-not $JavaHome) {
    $jdk = Get-ChildItem -Path "$env:ProgramFiles/Eclipse Adoptium/jdk-8*" -Directory | Select-Object -Last 1
    if (-not $jdk) { throw 'Supply -JavaHome with a JDK 8 installation.' }
    $JavaHome = $jdk.FullName
}
$workspace = Join-Path $root '.local/retromcp/b1.7.3'
$output = Join-Path $root '.local/retromcp/trace/lava-furnace'
New-Item -ItemType Directory -Force -Path $output | Out-Null
$mapped = Join-Path $workspace 'minecraft/jars/deobfuscated.jar'
$jars = @($mapped)
$jars += @(Get-ChildItem (Join-Path $workspace 'libraries') -Recurse -Filter '*.jar' |
    Where-Object Name -NotLike '*sources*' | ForEach-Object FullName)
$classpath = $jars -join ';'
& (Join-Path $JavaHome 'bin/javac.exe') -cp $classpath -d $output (Join-Path $root 'scripts/TraceVanillaVisualEffects.java') (Join-Path $root 'scripts/TraceVanillaLavaFurnace.java')
if ($LASTEXITCODE -ne 0) { throw 'Java lava/furnace oracle did not compile.' }
$actual = Join-Path $output 'vanilla-lava-furnace.json'
& (Join-Path $JavaHome 'bin/java.exe') -cp "$output;$classpath" TraceVanillaLavaFurnace (Join-Path $workspace 'jars/minecraft.jar') $mapped $actual
if ($LASTEXITCODE -ne 0) { throw 'Java lava/furnace oracle failed.' }
$expected = Get-Content -Raw (Join-Path $root 'data/vanilla-lava-furnace.json') | ConvertFrom-Json | ConvertTo-Json -Depth 12 -Compress
$result = Get-Content -Raw $actual | ConvertFrom-Json | ConvertTo-Json -Depth 12 -Compress
if ($expected -cne $result) { throw 'Checked-in lava/furnace data differs from the RetroMCP Java oracle.' }
Write-Output 'Lava pixels, furnace GUI/slot transfers, door callbacks and player status sounds match the executed Beta Java classes.'
