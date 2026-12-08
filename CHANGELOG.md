# Changelog

Semua perubahan penting pada proyek ini dicatat di file ini.

Format mengikuti [Keep a Changelog](https://keepachangelog.com/id-ID/1.1.0/).
Versi mengikuti [Semantic Versioning](https://semver.org/lang/id/).

## [Unreleased]

Belum ada perubahan setelah rilis terakhir.

## [0.1.0] - 2026-12-08

### Ditambahkan

- Dashboard web Sakura Claude Manager versi Rust dalam satu binary standalone (UI ter-embed lewat `rust-embed`, tanpa Node.js).
- Terminal asli Windows ConPTY lewat `portable-pty`: spawn sesi `powershell.exe` + `claude` per folder, input/resize dari browser, dan streaming output lewat WebSocket dengan replay buffer.
- REST API: daftar proyek, state dashboard, navigasi folder, native folder picker, rename alias, workspace bundles, launch/resume sesi, kill terminal, update status, dan toast notification.
- Riwayat sesi dari `~/.claude-sessions/*.json` dan `~/.claude/projects/*.jsonl`, dengan filter sesi observer/internal.
- Alias kustom per `id` / `session_id` / `cwd` di `~/.claude-sessions/aliases.json`.
- Workspace bundles di `~/.claude-sessions/bundles.json`.
- Resume sesi lama lewat `claude --resume <session_id>`; kalau file `.jsonl` tidak ditemukan, sesi baru dimulai otomatis.
- System tray Windows: buka dashboard, status port, keluar.
- Toast notification Windows saat sesi selesai bekerja atau butuh input, dengan throttle 2,5 detik.
- Launcher CLI `scm-rust` (`open`/`status`/`stop`/`restart`/`build`/`foreground`), `run.ps1`, dan `register-path.ps1`.
- Test integrasi Axum untuk fallback UI statis, `/api/projects`, `/api/state`, `/api/fs-dirs`, bundle, rename, dan `/api/notify`.
- Dokumentasi README lengkap termasuk autostart Windows dan alur trunk-based development.

[Unreleased]: https://github.com/DaniCahyaSuryanda/sakura-claude-manager/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/DaniCahyaSuryanda/sakura-claude-manager/releases/tag/v0.1.0
