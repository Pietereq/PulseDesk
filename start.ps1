$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$exe = Join-Path $root "src-tauri\target\release\pulsedesk.exe"
if (-not (Test-Path $exe)) {
    Write-Host "Brak pliku $exe — uruchamiam najpierw build.ps1..." -ForegroundColor Yellow
    & (Join-Path $root "build.ps1")
}
Start-Process -FilePath $exe
