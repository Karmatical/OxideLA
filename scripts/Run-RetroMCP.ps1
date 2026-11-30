[CmdletBinding()]
param(
    [ValidateSet('help', 'decompile')][string] $Task = 'help',
    [string[]] $TaskArguments = @(),
    [string] $Java
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$workspace = Join-Path $root '.local/retromcp/b1.7.3'
if (-not $Java) {
    $Java = Join-Path $root '.local/retromcp/tools/jdk8/jdk8u504-b01/bin/java.exe'
    if (-not (Test-Path -LiteralPath $Java)) {
        $installed = Get-ChildItem -Path "$env:ProgramFiles/Eclipse Adoptium/jdk-8*/bin/java.exe" -ErrorAction SilentlyContinue | Sort-Object FullName | Select-Object -Last 1
        if (-not $installed) { throw 'Java 8 not found. Supply -Java with the path to a JDK 8 java.exe.' }
        $Java = $installed.FullName
    }
}
$cli = Join-Path $root '.local/retromcp/tools/RetroMCP-Java-CLI.jar'
if ((Get-FileHash -LiteralPath $cli -Algorithm SHA256).Hash.ToLowerInvariant() -ne '707ffc3f84d7f4a0840a2cabbdc09c51d872dc360b9586e65dadc923fd935e7e') {
    throw 'RetroMCP CLI checksum differs from the verified v1.2 release.'
}
Push-Location -LiteralPath $workspace
try {
    & $java -jar $cli $Task @TaskArguments
    if ($LASTEXITCODE -ne 0) { throw "RetroMCP exited with $LASTEXITCODE" }
} finally { Pop-Location }
