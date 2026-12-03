$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$nodeDir = "$env:LOCALAPPDATA\Programs\nodejs"
$mingwBin = "$env:LOCALAPPDATA\Programs\llvm-mingw\bin"
$gccOnly = "$env:LOCALAPPDATA\Programs\llvm-mingw-gcclibs"
$nsisDir = "$env:LOCALAPPDATA\Programs\nsis"
$cargoBin = "$env:USERPROFILE\.cargo\bin"

$env:Path = "$cargoBin;$mingwBin;$nodeDir;$nsisDir;$env:Path"
$env:CC_x86_64_pc_windows_gnu = "$mingwBin\gcc.exe"
$env:AR_x86_64_pc_windows_gnu = "$mingwBin\ar.exe"
$env:RUSTFLAGS = "-L native=$gccOnly"

# Read version from Cargo.toml
$cargoToml = Get-Content (Join-Path $root "src-tauri\Cargo.toml") -Raw
$version = if ($cargoToml -match 'version\s*=\s*"([^"]+)"') { $Matches[1] } else { "1.0.0" }

Write-Host "=== 1/3 Budowanie frontendu (React + Vite) ===" -ForegroundColor Cyan
Push-Location $root
& "$nodeDir\npm.cmd" run build
if ($LASTEXITCODE -ne 0) { Pop-Location; throw "Frontend build failed ($LASTEXITCODE)" }
Pop-Location

Write-Host "=== 2/3 Kompilacja produkcyjna Rust + Tauri v2 (v$version) ===" -ForegroundColor Cyan
Push-Location (Join-Path $root "src-tauri")
cargo build --release
if ($LASTEXITCODE -ne 0) { Pop-Location; throw "Rust release build failed ($LASTEXITCODE)" }
Pop-Location

$exe = Join-Path $root "src-tauri\target\release\pulsedesk.exe"
Write-Host "Plik wykonywalny: $exe" -ForegroundColor Green

$outDir = Join-Path $root "release-artifacts"
New-Item -ItemType Directory -Force -Path $outDir | Out-Null

if (Test-Path "$nsisDir\makensis.exe") {
    Write-Host "=== 3/3 Budowanie instalatora Windows (NSIS) ===" -ForegroundColor Cyan
    Push-Location (Join-Path $root "installer")
    & "$nsisDir\makensis.exe" "/DAPP_VERSION=$version" "pulsedesk.nsi"
    if ($LASTEXITCODE -ne 0) { Pop-Location; throw "NSIS installer build failed ($LASTEXITCODE)" }
    Pop-Location
    $setup = Join-Path $outDir "PulseDesk-$version-Setup.exe"
    Write-Host "`nGotowe! Instalator Windows: $setup" -ForegroundColor Green
} else {
    Write-Host "Pominięto instalator (brak NSIS w $nsisDir)." -ForegroundColor Yellow
}
