param(
    [string]$Action = "open",
    [switch]$NoBrowser
)

$appDir = "F:\Work Tools\ClaudeCode\scm-rust"
$binPath = "$appDir\target\release\scm-rust.exe"
$port = 4788
$url = "http://127.0.0.1:$port"

# Fungsi memeriksa apakah port 4788 aktif
function Test-RustServerRunning {
    try {
        $tcp = New-Object System.Net.Sockets.TcpClient
        $iar = $tcp.BeginConnect("127.0.0.1", $port, $null, $null)
        $wait = $iar.AsyncWaitHandle.WaitOne(400, $false)
        if ($wait) {
            $tcp.EndConnect($iar)
            $tcp.Close()
            return $true
        }
        $tcp.Close()
        return $false
    } catch {
        return $false
    }
}

# Fungsi menghentikan proses SCM Rust
function Stop-RustServer {
    # 1. Hentikan proses yang mendengarkan port 4788
    try {
        $conns = Get-NetTCPConnection -LocalPort $port -State Listen -ErrorAction SilentlyContinue
        if ($conns) {
            $conns | ForEach-Object {
                try { Stop-Process -Id $_.OwningProcess -Force -ErrorAction SilentlyContinue } catch {}
            }
        }
    } catch {}

    # 2. Hentikan proses bernama scm-rust
    Get-Process -Name "scm-rust" -ErrorAction SilentlyContinue | ForEach-Object {
        try { Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue } catch {}
    }

    # 3. Bersihkan file scm-rust.old.exe jika ada dan sudah tidak terkunci
    $oldExe = "$appDir\target\release\scm-rust.old.exe"
    if (Test-Path $oldExe) {
        try { Remove-Item $oldExe -Force -ErrorAction SilentlyContinue } catch {}
    }
}

# Fungsi menjalankan scm-rust di latar belakang
function Start-RustServerBackground {
    if (-not (Test-Path $binPath)) {
        Write-Host "[SCM-Rust] Binary belum dikompilasi. Melakukan kompilasi release..." -ForegroundColor Cyan
        Set-Location $appDir
        cargo build --release -j 2
        if ($LASTEXITCODE -ne 0) {
            Write-Host "[ERROR] Kompilasi gagal!" -ForegroundColor Red
            return $false
        }
    }

    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $binPath
    $psi.WorkingDirectory = $appDir
    $psi.WindowStyle = [System.Diagnostics.ProcessWindowStyle]::Hidden
    $psi.CreateNoWindow = $true
    $psi.UseShellExecute = $false
    [System.Diagnostics.Process]::Start($psi) | Out-Null

    for ($i = 0; $i -lt 30; $i++) {
        Start-Sleep -Milliseconds 200
        if (Test-RustServerRunning) { return $true }
    }
    return (Test-RustServerRunning)
}

# Handle Action
switch ($Action.ToLower()) {
    "status" {
        if (Test-RustServerRunning) {
            $procs = Get-Process -Name "scm-rust" -ErrorAction SilentlyContinue
            $memTotal = 0
            $pids = @()
            if ($procs) {
                $procs | ForEach-Object {
                    $memTotal += [math]::Round($_.WorkingSet64 / 1MB, 2)
                    $pids += $_.Id
                }
            }
            Write-Host "[ONLINE] Sakura Claude Manager (Rust Edition) aktif!" -ForegroundColor Green
            Write-Host "  URL     : $url" -ForegroundColor Cyan
            Write-Host "  Port    : $port" -ForegroundColor White
            Write-Host "  PID     : $($pids -join ', ')" -ForegroundColor White
            Write-Host "  RAM     : $memTotal MB" -ForegroundColor White
        } else {
            Write-Host "[OFFLINE] Sakura Claude Manager (Rust Edition) sedang tidak berjalan." -ForegroundColor Red
            Write-Host "  Ketik 'scm-rust' untuk menjalankan." -ForegroundColor Yellow
        }
        exit 0
    }

    "stop" {
        Write-Host "Menghentikan Sakura Claude Manager (Rust)..." -ForegroundColor Cyan
        Stop-RustServer
        Start-Sleep -Milliseconds 400
        if (-not (Test-RustServerRunning)) {
            Write-Host "[OK] Sakura Claude Manager (Rust) berhasil dihentikan." -ForegroundColor Green
        } else {
            Write-Host "[WARN] Masih ada proses yang aktif di port $port." -ForegroundColor Yellow
        }
        exit 0
    }

    "restart" {
        Write-Host "Menghentikan Sakura Claude Manager (Rust)..." -ForegroundColor Cyan
        Stop-RustServer
        Start-Sleep -Milliseconds 600

        Write-Host "Memulai ulang Sakura Claude Manager (Rust)..." -ForegroundColor Cyan
        $ok = Start-RustServerBackground
        if ($ok) {
            $procs = Get-Process -Name "scm-rust" -ErrorAction SilentlyContinue
            $pidStr = if ($procs) { ($procs | ForEach-Object { $_.Id }) -join ', ' } else { "-" }
            Write-Host "[OK] Sakura Claude Manager (Rust) berhasil direstart!" -ForegroundColor Green
            Write-Host "  URL  : $url" -ForegroundColor Cyan
            Write-Host "  PID  : $pidStr" -ForegroundColor White
            if (-not $NoBrowser) {
                Start-Process $url
            }
        } else {
            Write-Host "[ERROR] Gagal memulai Sakura Claude Manager (Rust) di port $port." -ForegroundColor Red
        }
        exit 0
    }

    "build" {
        Write-Host "[SCM-Rust] Melakukan kompilasi release binary..." -ForegroundColor Cyan
        Set-Location $appDir
        cargo build --release -j 2
        exit $LASTEXITCODE
    }

    "foreground" {
        if (Test-RustServerRunning) {
            Write-Host "[WARN] SCM Rust sudah berjalan di latar belakang. Menghentikan instance background..." -ForegroundColor Yellow
            Stop-RustServer
            Start-Sleep -Milliseconds 500
        }
        Write-Host "[SCM-Rust] Menjalankan di foreground (Ctrl+C untuk keluar)..." -ForegroundColor Green
        & $binPath
        exit 0
    }

    default {
        # Default: buka browser jika sudah aktif, atau start di background jika belum
        if (Test-RustServerRunning) {
            Write-Host "[ONLINE] Membuka Sakura Claude Manager (Rust) di browser..." -ForegroundColor Green
            Start-Process $url
        } else {
            Write-Host "[SCM-Rust] Memulai Sakura Claude Manager (Rust Edition)..." -ForegroundColor Cyan
            $ok = Start-RustServerBackground
            if ($ok) {
                Write-Host "[ONLINE] Berjalan di $url" -ForegroundColor Green
                Start-Process $url
            } else {
                Write-Host "[ERROR] Gagal memulai SCM Rust." -ForegroundColor Red
            }
        }
        exit 0
    }
}
