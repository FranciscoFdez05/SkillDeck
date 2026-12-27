# Escribe en $OutFile la seccion de CHANGELOG.md de una version, seguida de
# las instrucciones de scripts\release-install.md.
# Solo ASCII: Windows PowerShell 5.1 lee mal los acentos de un archivo sin BOM.
param(
    [Parameter(Mandatory)][string]$Version,
    [Parameter(Mandatory)][string]$OutFile
)
$ErrorActionPreference = 'Stop'
$changelog = [IO.File]::ReadAllText((Join-Path (Split-Path $PSScriptRoot -Parent) 'CHANGELOG.md'))
$pattern = '(?ms)^## ' + [regex]::Escape($Version) + '\b[^\r\n]*\r?\n(.*?)(?=^## |\z)'
$match = [regex]::Match($changelog, $pattern)
if (-not $match.Success) { throw "CHANGELOG.md no tiene la version $Version." }
$folder = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutFile)
$install = [IO.File]::ReadAllText((Join-Path $PSScriptRoot 'release-install.md')).Replace('X.Y.Z', $Version)
[IO.File]::WriteAllText($folder, $match.Groups[1].Value.Trim() + "`n`n" + $install.Trim() + "`n")
