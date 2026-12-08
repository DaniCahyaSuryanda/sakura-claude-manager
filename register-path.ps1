# Script untuk mendaftarkan 'scm-rust' ke User PATH Windows
$binPath = "F:\Work Tools\ClaudeCode\scm-rust\bin"

$currentPath = [Environment]::GetEnvironmentVariable("Path", "User")
$paths = $currentPath -split ';' | Where-Object { $_ -ne '' }

if ($paths -notcontains $binPath) {
    $newPath = ($paths + $binPath) -join ';'
    [Environment]::SetEnvironmentVariable("Path", $newPath, "User")
    Write-Host "[SUKSES] Berhasil menambahkan $binPath ke PATH Environment Variable Anda!" -ForegroundColor Green
    Write-Host "Sekarang Anda dapat mengetik 'scm-rust' di CMD, PowerShell, Terminal, atau Win+R." -ForegroundColor Cyan
} else {
    Write-Host "[INFO] $binPath sudah terdaftar di PATH Environment Variable." -ForegroundColor Yellow
    Write-Host "Anda sudah bisa langsung mengetik 'scm-rust'." -ForegroundColor Cyan
}
