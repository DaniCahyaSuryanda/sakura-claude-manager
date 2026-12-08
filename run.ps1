param(
    [switch]$Build,
    [switch]$Background
)

$rootDir = $PSScriptRoot
Set-Location $rootDir

if ($Build -or (-not (Test-Path "$rootDir\target\release\scm-rust.exe"))) {
    Write-Host "[SCM-Rust] Building release binary..." -ForegroundColor Cyan
    cargo build --release -j 2
    if ($LASTEXITCODE -ne 0) {
        Write-Host "[SCM-Rust] Build failed!" -ForegroundColor Red
        exit $LASTEXITCODE
    }
}

$exe = "$rootDir\target\release\scm-rust.exe"

if ($Background) {
    Write-Host "[SCM-Rust] Menjalankan SCM Rust di latar belakang (Port 4788)..." -ForegroundColor Green
    Start-Process -FilePath $exe -WindowStyle Hidden
    Start-Sleep -Milliseconds 800
    Start-Process "http://127.0.0.1:4788"
} else {
    Write-Host "[SCM-Rust] Menjalankan SCM Rust (Port 4788)..." -ForegroundColor Green
    & $exe
}
