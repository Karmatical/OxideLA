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
$output = Join-Path $root '.local/retromcp/trace/sounds'
New-Item -ItemType Directory -Force -Path $output | Out-Null
$jars = @((Join-Path $workspace 'minecraft/jars/deobfuscated.jar'))
$jars += @(Get-ChildItem (Join-Path $workspace 'libraries') -Recurse -Filter '*.jar' |
    Where-Object Name -NotLike '*sources*' | ForEach-Object FullName)
$classpath = $jars -join ';'
& (Join-Path $JavaHome 'bin/javac.exe') -cp $classpath -d $output (Join-Path $root 'scripts/TraceVanillaSounds.java') (Join-Path $root 'scripts/TraceVanillaBlockAudio.java')
if ($LASTEXITCODE -ne 0) { throw 'Java sound oracle did not compile.' }
$actual = Join-Path $output 'beta-sounds.json'
& (Join-Path $JavaHome 'bin/java.exe') -cp "$output;$classpath" TraceVanillaSounds (Join-Path $workspace 'jars/minecraft.jar') $actual
if ($LASTEXITCODE -ne 0) { throw 'Java sound oracle failed.' }
$expected = Get-Content -Raw (Join-Path $root 'data/beta-sounds.json') | ConvertFrom-Json | ConvertTo-Json -Depth 8 -Compress
$result = Get-Content -Raw $actual | ConvertFrom-Json | ConvertTo-Json -Depth 8 -Compress
if ($expected -cne $result) { throw 'Checked-in sound data differs from the RetroMCP Java oracle.' }
Write-Output 'All block and entity sound mappings match the executed Beta Java classes.'
$actual = Join-Path $output 'vanilla-block-audio.json'
& (Join-Path $JavaHome 'bin/java.exe') -cp "$output;$classpath" TraceVanillaBlockAudio (Join-Path $workspace 'jars/minecraft.jar') $actual
if ($LASTEXITCODE -ne 0) { throw 'Java block audio sequence oracle failed.' }
$expected = Get-Content -Raw (Join-Path $root 'data/vanilla-block-audio.json') | ConvertFrom-Json | ConvertTo-Json -Depth 10 -Compress
$result = Get-Content -Raw $actual | ConvertFrom-Json | ConvertTo-Json -Depth 10 -Compress
if ($expected -cne $result) { throw 'Resource pools or mining sound sequences differ from the RetroMCP Java oracle.' }
Write-Output 'Resource registration, seeded clip sequences, and dirt/log/leaf mining traces match Java.'
