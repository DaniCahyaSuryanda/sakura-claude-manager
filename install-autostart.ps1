param(
    [string]$ExePath = "",
    [switch]$Remove
)

$taskName = "SakuraClaudeManager"
$exe = if ($ExePath) { $ExePath } else { Join-Path $PSScriptRoot "target\release\scm-rust.exe" }

if (-not $Remove) {
    if (-not (Test-Path $exe)) {
        Write-Host "[ERROR] Binary tidak ditemukan: $exe" -ForegroundColor Red
        Write-Host "Build dulu: cargo build --release" -ForegroundColor Yellow
        exit 1
    }
}

# ponytail: Task Scheduler per-user, tanpa admin. Ganti ke service hanya kalau butuh jalan sebelum login.
$action = New-ScheduledTaskAction -Execute $exe -WorkingDirectory (Split-Path $exe -Parent)
$trigger = New-ScheduledTaskTrigger -AtLogOn -User $env:USERNAME
$settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -StartWhenAvailable -ExecutionTimeLimit ([TimeSpan]::Zero)
$principal = New-ScheduledTaskPrincipal -UserId "$env:COMPUTERNAME\$env:USERNAME" -LogonType Interactive -RunLevel Limited

if ($Remove) {
    $existing = Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue
    if ($existing) {
        Unregister-ScheduledTask -TaskName $taskName -Confirm:$false
        Write-Host "[OK] Autostart '$taskName' dihapus." -ForegroundColor Green
    } else {
        Write-Host "[INFO] Task '$taskName' tidak ditemukan." -ForegroundColor Yellow
    }
    exit 0
}

Register-ScheduledTask -TaskName $taskName -Action $action -Trigger $trigger -Settings $settings -Principal $principal -Force | Out-Null
Write-Host "[OK] Autostart terpasang: '$taskName' berjalan saat logon." -ForegroundColor Green
Write-Host "  Binary : $exe" -ForegroundColor Cyan
Write-Host "  Mulai sekarang: Start-ScheduledTask -TaskName $taskName" -ForegroundColor Cyan
Write-Host "  Hapus: .\install-autostart.ps1 -Remove" -ForegroundColor Cyan
