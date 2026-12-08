# Contributing

## Model pengembangan: trunk-based

`master` adalah trunk. Semua development langsung ke `master` lewat short-lived branch, lalu merge kembali. Tidak ada branch `develop`, `release/*`, atau `hotfix/*` yang hidup lama.

Aturan trunk:

1. Kerja dari `master` terbaru: `git pull origin master`.
2. Buat branch pendek dari `master`, contoh `feat/bundles-ui`, `fix/ws-replay`, `docs/readme-autostart`.
3. Branch hidup singkat. Selesai satu scope kecil, langsung merge ke `master`.
4. Jangan commit langsung ke `master` untuk perubahan kode. Commit langsung hanya untuk rilis versi dan perbaikan kecil dokumentasi yang mendesak.
5. Jaga `master` selalu bisa di-build: `cargo check` dan `cargo test --test integration_test` harus lulus sebelum merge.

Alur harian:

```powershell
git checkout master
git pull origin master
git checkout -b feat/nama-singkat-fitur
# kerjakan perubahan
cargo check
cargo test --test integration_test -- --nocapture
git add .
git commit -m "feat: ..."
git push -u origin feat/nama-singkat-fitur
# buka PR ke master, review, lalu merge
git checkout master
git pull origin master
```

Setelah merge, hapus branch fitur:

```powershell
git branch -d feat/nama-singkat-fitur
git push origin --delete feat/nama-singkat-fitur
```

## Format commit

Gunakan Conventional Commits, satu commit satu maksud:

```
feat: tambah ...
fix: perbaiki ...
docs: ...
refactor: ...
test: ...
chore: ...
release: vX.Y.Z
```

Contoh scope boleh ditambahkan: `feat(ws): replay buffer ...`.

## Versioning dan tagging

Versi ada di `Cargo.toml` (`package.version`) dan mengikuti Semantic Versioning `MAJOR.MINOR.PATCH`:

- `MAJOR`: perubahan breaking.
- `MINOR`: fitur baru yang kompatibel ke belakang.
- `PATCH`: perbaikan bug.

Setiap rilis ditandai dengan annotated tag `vX.Y.Z` di commit rilis. Tag adalah sumber kebenaran versi rilis di GitHub. Jangan pernah memindah atau menulis ulang tag yang sudah ter-push; kalau rilis salah, buat versi patch baru.

### Cara rilis

1. Pastikan `master` bersih dan test lulus:

   ```powershell
   rtk git status
   rtk cargo test --test integration_test -- --nocapture
   ```

2. Naikkan versi di `Cargo.toml`, contoh dari `0.1.0` ke `0.2.0` untuk fitur baru atau `0.1.1` untuk perbaikan bug.

3. Pindahkan isi `[Unreleased]` di `CHANGELOG.md` ke section versi baru, contoh `## [0.2.0] - 2026-12-09`, lalu kosongkan `[Unreleased]`. Tambahkan baris link compare di bawah file:

   ```markdown
   [Unreleased]: https://github.com/DaniCahyaSuryanda/sakura-claude-manager/compare/v0.2.0...HEAD
   [0.2.0]: https://github.com/DaniCahyaSuryanda/sakura-claude-manager/compare/v0.1.0...v0.2.0
   ```

   Kategori changelog: `Ditambahkan`, `Diubah`, `Diperbaiki`, `Dihapus`, `Keamanan` (padanan Keep a Changelog: Added, Changed, Fixed, Removed, Security).

4. Commit rilis:

   ```powershell
   rtk git add Cargo.toml Cargo.lock CHANGELOG.md
   rtk git commit -m "release: v0.2.0"
   ```

5. Buat annotated tag dan push commit plus tag:

   ```powershell
   rtk git tag -a v0.2.0 -m "v0.2.0"
   rtk git push origin master
   rtk git push origin v0.2.0
   ```

6. Buat GitHub Release dari tag `v0.2.0` dengan catatan dari section changelog versi tersebut. Upload binary `target\release\scm-rust.exe` sebagai asset kalau build release tersedia.

Verifikasi rilis:

```powershell
rtk git tag -l
rtk git ls-remote --tags origin
```

## Pull request

- Judul PR mengikuti format commit.
- Satu PR satu scope. Jangan campur fitur, refactor, dan formatting dalam satu PR.
- Jelaskan perubahan, cara verifikasi, dan risiko. Sertakan output `cargo test` kalau mengubah kode.
- Perubahan UI di `public/index.html` harus dicek manual di browser setelah `cargo run --release`.
