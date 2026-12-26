# Genera en target\dist los instaladores, los portables y SHA256SUMS.
# Solo ASCII: Windows PowerShell 5.1 lee mal los acentos de un archivo sin BOM.
param([ValidateSet('x64', 'x86', 'arm64')][string[]]$Arch = @('x64', 'x86', 'arm64'))
$ErrorActionPreference = 'Stop'
$triples = @{
    x64   = 'x86_64-pc-windows-msvc'
    x86   = 'i686-pc-windows-msvc'
    arm64 = 'aarch64-pc-windows-msvc'
}
$root = Split-Path $PSScriptRoot -Parent
Push-Location $root
try {
    $command = Get-Command iscc -ErrorAction SilentlyContinue
    $candidates = @(
        if ($command) { $command.Source }
        "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
        "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
        "$env:ProgramFiles\Inno Setup 6\ISCC.exe"
    )
    $iscc = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $iscc) {
        throw 'Falta Inno Setup 6 para crear el instalador: winget install JRSoftware.InnoSetup'
    }

    $metadata = cargo metadata --no-deps --format-version 1 | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'cargo metadata ha fallado.' }
    $version = $metadata.packages[0].version

    $dist = Join-Path $root 'target\dist'
    New-Item -ItemType Directory -Force $dist | Out-Null
    # Restos de otra ejecucion no deben acabar en SHA256SUMS.
    Get-ChildItem $dist -File | Where-Object { $_.Name -like "SkillDeck-$version-win-*.exe" } | Remove-Item

    $targets = $Arch | ForEach-Object { '--target', $triples[$_] }

    # El portable es otro ejecutable: guarda los datos a su lado.
    cargo build --release --locked --target-dir target --features portable @targets
    if ($LASTEXITCODE -ne 0) { throw 'cargo build ha fallado.' }
    foreach ($name in $Arch) {
        $exe = "target\$($triples[$name])\release\SkillDeck.exe"
        Copy-Item $exe (Join-Path $dist "SkillDeck-$version-win-$name-portable.exe")
    }

    cargo build --release --locked --target-dir target @targets
    if ($LASTEXITCODE -ne 0) { throw 'cargo build ha fallado.' }
    foreach ($name in $Arch) {
        $exe = Join-Path $root "target\$($triples[$name])\release\SkillDeck.exe"
        & $iscc /Qp "/DAppVersion=$version" "/DArch=$name" "/DSourceExe=$exe" 'installer\SkillDeck.iss'
        if ($LASTEXITCODE -ne 0) { throw 'Inno Setup ha fallado.' }
    }

    $files = Get-ChildItem $dist -File | Where-Object { $_.Name -like "SkillDeck-$version-win-*.exe" } | Sort-Object Name
    $sums = $files | ForEach-Object { "$((Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower())  $($_.Name)`n" }
    [IO.File]::WriteAllText((Join-Path $dist 'SHA256SUMS'), -join $sums)
    $files | ForEach-Object { Write-Host $_.FullName }
}
finally {
    Pop-Location
}
