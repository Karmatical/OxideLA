[CmdletBinding()]
param(
    [Parameter(Mandatory)][string] $OggRoot,
    [Parameter(Mandatory)][string] $JavaLibraries,
    [string] $JavaHome,
    [string] $OpenALDll
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if (-not $JavaHome) {
    $JavaHome = (Get-ChildItem "$env:ProgramFiles/Eclipse Adoptium/jdk-8*" -Directory | Select-Object -Last 1).FullName
}
$output = Join-Path $root '.local/audio-investigation'
New-Item -ItemType Directory -Force $output | Out-Null
# Use the original launcher's 2010 codec, not RetroMCP's substituted 2023 codec.
$codec = Join-Path $JavaLibraries 'com/paulscode/codecjorbis/20101023/codecjorbis-20101023.jar'
$system = Join-Path $JavaLibraries 'com/paulscode/soundsystem/20120107/soundsystem-20120107.jar'
if (-not (Test-Path $codec)) { throw "Original JOrbis codec not found: $codec" }
$cp = "$codec;$system"
& "$JavaHome/bin/javac.exe" -cp $cp -d $output "$PSScriptRoot/TraceVanillaOgg.java"
if ($LASTEXITCODE -ne 0) { throw 'Ogg oracle compilation failed.' }
& "$JavaHome/bin/java.exe" -cp "$output;$cp" TraceVanillaOgg $OggRoot "$output/java-pcm" > "$output/java-clips.tsv"
if ($LASTEXITCODE -ne 0) { throw 'JOrbis oracle failed.' }
if (-not $OpenALDll) {
    $archive = Join-Path $root '.local/retromcp/b1.7.3/libraries/org/lwjgl/lwjgl/lwjgl-platform/2.9.4-nightly-20150209/lwjgl-platform-2.9.4-nightly-20150209-natives-windows.jar'
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip = [IO.Compression.ZipFile]::OpenRead($archive)
    try {
        $OpenALDll = Join-Path $output 'OpenAL64.dll'
        [IO.Compression.ZipFileExtensions]::ExtractToFile($zip.GetEntry('OpenAL64.dll'), $OpenALDll, $true)
    } finally { $zip.Dispose() }
}
python "$PSScriptRoot/TraceOpenALPanning.py" $OpenALDll "$output/panning.json"
if ($LASTEXITCODE -ne 0) { throw 'OpenAL loopback oracle failed.' }
$expected = Get-Content -Raw "$root/data/vanilla-openal-panning.json" | ConvertFrom-Json | ConvertTo-Json -Depth 8 -Compress
$actual = Get-Content -Raw "$output/panning.json" | ConvertFrom-Json | ConvertTo-Json -Depth 8 -Compress
if ($expected -cne $actual) { throw 'OpenAL panning measurements changed.' }
$previousOggRoot = $env:OXIDE_OGG_ROOT
Push-Location $root
try {
    $env:OXIDE_OGG_ROOT = $OggRoot
    cargo test --locked -p oxide-client compare_java_ogg_pcm -- --ignored --nocapture
    if ($LASTEXITCODE -ne 0) { throw 'Rust PCM differs from the executed JOrbis codec.' }
    cargo test --locked -p oxide-client spatial_audio
    if ($LASTEXITCODE -ne 0) { throw 'Rust panning differs from measured OpenAL gains.' }
} finally {
    $env:OXIDE_OGG_ROOT = $previousOggRoot
    Pop-Location
}
