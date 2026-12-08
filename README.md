# Sakura Claude Manager (Rust Edition)

Dashboard web untuk mengelola banyak sesi [Claude Code](https://claude.ai/product/claude-code) sekaligus di Windows. Satu binary Rust, UI ter-embed, terminal asli lewat Windows ConPTY, streaming live lewat WebSocket.

Versi Rust ini standalone: tidak perlu Node.js, tidak perlu folder `node_modules`. Berjalan di port `4788`, terpisah dari SCM versi Node.js di port `4777`, jadi keduanya bisa jalan bersamaan.

## Fitur

- **Single binary**: seluruh UI (`public/index.html`) ter-bundle ke dalam `.exe` lewat `rust-embed`. Distribusi cukup satu file.
- **Terminal asli (ConPTY)**: sesi dibuat sebagai proses `powershell.exe` + `claude` di PTY asli (`portable-pty`), bukan fake terminal. Input, resize, dan output live.
- **WebSocket streaming**: output PTY di-broadcast per sesi, dengan replay buffer saat reconnect dan repaint paksa supaya TUI Claude Code tidak rusak setelah resize/attach ulang.
- **Riwayat sesi**: membaca `~/.claude-sessions/*.json` (status dari hook) dan `~/.claude/projects/*.jsonl` (history Claude Code). Sesi observer/internal disaring keluar.
- **Alias kustom**: beri nama mudah untuk sesi berdasarkan `id`, `session_id`, atau `cwd`. Tersimpan di `~/.claude-sessions/aliases.json`.
- **Workspace bundles**: simpan kumpulan sesi (nama + folder + session) dalam satu bundle, tersimpan di `~/.claude-sessions/bundles.json`. Buka semua sesi dalam bundle dengan satu klik.
- **Resume sesi lama**: klik history untuk `--resume <session_id>`. Kalau file `.jsonl`-nya sudah tidak ada, SCM otomatis mulai sesi baru dan memberi tahu di terminal.
- **Folder picker**: pilih folder proyek lewat native file dialog (`rfd`) atau navigasi drive/subdir lewat API.
- **Notifikasi desktop Windows**: toast notification saat Claude selesai bekerja (`working` -> `idle`) atau butuh input (`needs_input`), plus endpoint manual. Ada throttle 2,5 detik antar popup.
- **System tray native**: ikon bunga sakura di taskbar Windows. Klik kiri membuka dashboard, klik kanan: Buka Dashboard, Status port, Keluar.
- **RAM kecil**: sekitar 12 MB saat idle (bandingkan 80-120 MB versi Node.js).

## Perintah terminal

Setelah folder `bin/` terdaftar di `PATH` (lihat [Instalasi](#instalasi)), ketik `scm-rust` di PowerShell, CMD, Git Bash, atau Win+R:

```powershell
scm-rust            # Buka dashboard. Kalau server belum jalan, start di background dulu
scm-rust status     # Status port 4788, PID, pemakaian RAM
scm-rust restart    # Stop lalu start ulang
scm-rust stop       # Stop server
scm-rust foreground # Jalankan interaktif di konsol (log terlihat langsung)
scm-rust build      # cargo build --release
```

Di Git Bash tersedia juga `bin/scm-rust` dan `bin/scm-rust-console` (shell script yang meneruskan argumen ke PowerShell script).

## Instalasi

Prasyarat:

- Windows 11 (fitur tray, ConPTY, dan toast notification memakai API Windows).
- Rust toolchain (`cargo`) untuk build dari source.
- [Claude Code](https://claude.ai/product/claude-code) terinstal dan bisa dijalankan dengan perintah `claude`. Sesi yang diluncurkan SCM menjalankan perintah ini:

  ```
  claude --dangerously-skip-permissions --autocompact 1M
  ```

Langkah:

1. Clone repo ini, lalu build release binary:

   ```powershell
   git clone https://github.com/DaniCahyaSuryanda/sakura-claude-manager.git
   cd sakura-claude-manager
   cargo build --release
   ```

   Hasil build: `target\release\scm-rust.exe`.

2. (Opsional) Daftarkan folder `bin\` ke `PATH` pengguna Windows supaya perintah `scm-rust` tersedia di mana saja:

   ```powershell
   .\register-path.ps1
   ```

   Restart terminal setelah menjalankan script ini. Script ini memakai path absolut `F:\Work Tools\ClaudeCode\scm-rust\bin`; sesuaikan variabel `$binPath` di `register-path.ps1` dengan lokasi clone Anda sebelum menjalankannya.

   Catatan: launcher di `bin\scm-rust.ps1`, `bin\scm-rust`, dan `bin\scm-rust-console` juga memakai path absolut `$appDir = "F:\Work Tools\ClaudeCode\scm-rust"`. Ubah variabel itu ke folder clone Anda kalau path-nya berbeda.

## Cara menjalankan

### Lewat launcher (disarankan)

```powershell
scm-rust              # background + buka browser
.\run.ps1             # foreground
.\run.ps1 -Background # background + buka browser
.\run.ps1 -Build      # paksa rebuild release sebelum jalan
```

`run.ps1` otomatis build release kalau binary belum ada.

### Langsung

```powershell
.\target\release\scm-rust.exe
# atau mode dev:
cargo run --release
cargo run
```

Lalu buka [http://127.0.0.1:4788](http://127.0.0.1:4788).

Server hanya bind ke `127.0.0.1`. Koneksi WebSocket divalidasi berdasarkan `Origin` (harus `127.0.0.1:<port>` atau `localhost:<port>`).

### Autostart saat Windows logon

Ada tiga cara. Pilih satu, jangan dipasang bersamaan karena port `4788` hanya bisa dipakai satu proses.

#### Cara 1: Task Scheduler (disarankan, sudah ada scriptnya)

Script `install-autostart.ps1` membuat scheduled task per-user `SakuraClaudeManager` yang jalan saat logon, tanpa perlu admin:

```powershell
cargo build --release
.\install-autostart.ps1
# mulai sekarang tanpa login ulang:
Start-ScheduledTask -TaskName SakuraClaudeManager
# cek task terpasang:
Get-ScheduledTask -TaskName SakuraClaudeManager
# hapus autostart:
.\install-autostart.ps1 -Remove
```

Binary di luar folder repo? Tentukan path manual:

```powershell
.\install-autostart.ps1 -ExePath "D:\apps\scm-rust.exe"
```

#### Cara 2: Folder Startup manual

1. Tekan `Win+R`, ketik `shell:startup`, Enter. Folder Startup Explorer terbuka.
2. Klik kanan folder itu, pilih **New > Shortcut**.
3. Isi lokasi dengan path binary, contoh `F:\Work Tools\ClaudeCode\scm-rust\target\release\scm-rust.exe`, lalu Next dan Finish.
4. Hapus: hapus shortcut tersebut dari folder yang sama.

Cara ini paling sederhana, tapi shortcut ikut terhapus kalau folder Startup dibersihkan oleh aplikasi cleaner.

#### Cara 3: Registry `Run` per-user

```powershell
$exe = "F:\Work Tools\ClaudeCode\scm-rust\target\release\scm-rust.exe"
Set-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -Name "SakuraClaudeManager" -Value "`"$exe`""
# verifikasi:
Get-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -Name SakuraClaudeManager
# hapus:
Remove-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -Name SakuraClaudeManager
```

Ganti `$exe` dengan path binary Anda.

Catatan autostart:

- Autostart berjalan dalam sesi user yang login. SCM tidak jalan sebelum login dan tidak berjalan sebagai service Windows.
- Task Scheduler (`-AtLogOn`) menunggu sampai user login, lalu menjalankan binary. Folder Startup dan registry `Run` juga memakai konteks logon yang sama.
- Kalau `scm-rust` sudah jalan manual, instance autostart gagal bind ke port `4788`. Hentikan dulu dengan `scm-rust stop`, atau biarkan instance lama yang dipakai.
- Cek status setelah reboot/logon: `scm-rust status`, lalu buka <http://127.0.0.1:4788>.

### Konfigurasi port

Port default `4788`. Override lewat environment variable `PORT`:

```powershell
$env:PORT = 4789
cargo run --release
```

## Data yang dipakai

SCM Rust tidak punya database sendiri. Ia membaca dan menulis file yang sudah dipakai Claude Code dan SCM versi Node.js, jadi data lama langsung terbawa:

| Path | Isi |
| --- | --- |
| `~/.claude-sessions/*.json` | Status sesi dari hook (`manager_id`, `session_id`, `cwd`, `status`, `prompt`, `updated`) |
| `~/.claude-sessions/aliases.json` | Alias kustom per `id` / `session_id` / `cwd` |
| `~/.claude-sessions/bundles.json` | Workspace bundles |
| `~/.claude/projects/*/*.jsonl` | History Claude Code (dipakai untuk resume & daftar history) |

Folder proyek default: `F:\Work Tools\Project` kalau folder itu ada, fallback ke home directory. Daftar proyek di dashboard mengambil subfolder dari folder default tersebut.

## API

Server Axum menyediakan REST API untuk UI dan WebSocket untuk terminal.

| Method & path | Fungsi |
| --- | --- |
| `GET /api/projects` | Daftar subfolder proyek dari folder default |
| `GET /api/state` | State dashboard: `defaultDir`, terminal live, history (maks 50), `aliases`, `bundles` |
| `GET /api/fs-dirs?path=` | Navigasi folder: drive yang ada, subdir (maks 100), parent path |
| `POST /api/browse-folder` | Buka native folder picker dialog |
| `POST /api/rename` | Simpan/hapus alias sesi |
| `GET /api/bundles` | Daftar bundle |
| `POST /api/bundles` | Buat atau update bundle |
| `DELETE /api/bundles/:id` | Hapus bundle |
| `POST /api/launch` | Launch sesi baru / resume. Body: `{ "cwd": "...", "resume": "<session_id>" }` |
| `DELETE /api/term/:id` | Matikan terminal (kill proses + tree-nya) |
| `POST /api/status/:id` | Update status sesi di file `~/.claude-sessions/` |
| `POST /api/notify` | Tampilkan toast notification Windows |
| `WS /ws?id=<term_id>` | Streaming terminal dua arah |

Format pesan WebSocket dari client (JSON, field `t`):

```json
{ "t": "ping" }
{ "t": "in", "d": "<teks input ke PTY>" }
{ "t": "resize", "cols": 120, "rows": 30 }
```

Payload utama:

- `POST /api/rename`: `{ "id": "...", "sessionId": "...", "cwd": "...", "alias": "..." }` (semua opsional, `alias` kosong menghapus)
- `POST /api/bundles`: `{ "id": "...", "name": "...", "items": [{ "name": "...", "cwd": "...", "session_id": null }] }`
- `POST /api/notify`: `{ "title": "...", "body": "..." }`

## Struktur proyek

```
scm-rust/
|-- public/index.html     UI dashboard (single file, ter-embed via rust-embed)
|-- src/
|   |-- main.rs           Entry point: router Axum, bind port, tray, monitor notifikasi
|   |-- lib.rs            Re-export modul untuk test
|   |-- config.rs         Port, default dir, path file sesi/alias/bundle
|   |-- routes.rs         Handler REST API
|   |-- ws.rs             Handler WebSocket + replay buffer + resize nudge
|   |-- pty_manager.rs    Spawn/kill PTY ConPTY, ring buffer output, broadcast
|   |-- session_manager.rs Baca history Claude, aliases.json, bundles.json
|   |-- notify.rs         Toast Windows + monitor perubahan status sesi
|   |-- tray.rs           System tray icon & menu konteks
|   `-- embedded_ui.rs    Static file handler dari folder public/
|-- bin/                  Launcher CLI: scm-rust.ps1 / .cmd / shell script
|-- tests/integration_test.rs
|-- run.ps1               Build + jalankan dari root repo
|-- register-path.ps1     Daftarkan bin/ ke PATH pengguna
|-- install-autostart.ps1 Pasang/hapus autostart Task Scheduler saat logon
|-- CHANGELOG.md          Catatan rilis per versi
|-- CONTRIBUTING.md       Alur trunk-based development, versioning, tagging
|-- Cargo.toml
`-- Cargo.lock
```

## Pengembangan

```bash
cargo run                  # dev server di port 4788 (atau $PORT)
cargo build --release      # build release (opt-level 2)
cargo test --test integration_test -- --nocapture
```

Test integrasi menjalankan server di ephemeral port dan memeriksa fallback UI statis, `/api/projects`, `/api/state`, `/api/fs-dirs`, create/delete bundle, rename alias, dan `/api/notify`. Pastikan `~/.claude-sessions` dan `~/.claude/projects` ada agar test `/api/projects` bisa menemukan isi (test mengasumsikan daftar proyek tidak kosong).

## Pengembangan: trunk-based, versioning, dan rilis

Branch `master` adalah trunk. Pengembangan dilakukan lewat short-lived branch lalu merge kembali ke `master`. Tidak ada branch `develop` atau `release/*` yang hidup lama. Aturan lengkap ada di [CONTRIBUTING.md](CONTRIBUTING.md).

Ringkasan alur:

```powershell
rtk git checkout master
rtk git pull origin master
rtk git checkout -b feat/nama-singkat-fitur
# kerjakan perubahan, lalu:
rtk cargo test --test integration_test -- --nocapture
rtk git commit -m "feat: ..."
rtk git push -u origin feat/nama-singkat-fitur
# buka PR ke master, merge, hapus branch fitur
```

- Format commit mengikuti Conventional Commits: `feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`, `release: vX.Y.Z`.
- Versi mengikuti Semantic Versioning dan tercatat di `Cargo.toml` (`package.version`).
- Setiap rilis memakai annotated tag `vX.Y.Z` dan dicatat di [CHANGELOG.md](CHANGELOG.md) mengikuti Keep a Changelog.
- Rilis pertama repo ini adalah `v0.1.0`. Cara rilis versi berikutnya, termasuk langkah tag dan GitHub Release, ada di [CONTRIBUTING.md](CONTRIBUTING.md) bagian "Versioning dan tagging".

## Troubleshooting

- **Dashboard tidak terbuka / port bentrok**: jalankan `scm-rust status`. Kalau belum jalan, ketik `scm-rust`. Kalau port 4788 dipakai aplikasi lain, set `PORT` ke nilai lain sebelum menjalankan binary langsung.
- **`scm-rust` tidak dikenali di terminal**: jalankan `.\register-path.ps1` sekali, lalu buka terminal baru. Pastikan `$binPath` dan `$appDir` menunjuk ke folder clone Anda.
- **Sesi lama gagal di-resume**: SCM memeriksa file `~/.claude/projects/*/<session_id>.jsonl`. Kalau tidak ditemukan, sesi baru dimulai otomatis dengan pesan pemberitahuan di terminal.
- **Build gagal di `-j 2`**: `run.ps1` dan `bin/scm-rust.ps1` membatasi jobs ke 2 supaya tidak membebani RAM saat build. Naikkan sendiri kalau mesin Anda kuat: `cargo build --release -j 6`.
- **Toast tidak muncul**: notifikasi memakai Windows Toast API lewat PowerShell. Pastikan tidak diblokir mode Focus Assist / Do Not Disturb Windows.
- **Autostart tidak jalan setelah reboot**: pastikan binary release masih ada di path task (`Get-ScheduledTask -TaskName SakuraClaudeManager`), task trigger-nya `AtLogOn`, dan tidak ada instance lama yang masih memegang port `4788`. Cek juga Task Scheduler > `SakuraClaudeManager` > tab History untuk error terakhir. Untuk folder Startup / registry `Run`, pastikan shortcut atau value `SakuraClaudeManager` masih ada dan menunjuk ke binary yang valid.

## Lisensi

Belum ada file lisensi. Semua hak cipta pada penulis repo sampai lisensi ditambahkan.
