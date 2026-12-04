# Run: pemulihan `main` dan audit K3 awalan 0062

RUN ID: run-2026-12-05-01 · 5 Des 2026 (WITA) · Pelaksana: Hermes · Auditor: (menunggu host lain)
Lingkungan: Windows 11, rustc 1.100.1 `x86_64-pc-windows-gnu`, mingw64 GCC 14.2.0, gh 2.63.2
Repo: `Polemuhshiy/alfamart-tax-agent` · `main` = `ac061da2b45cf4e397c0b0c08c0f1d8ceda68aed`

## Ringkas

Toolchain Rust belum ada di host audit. Dipasang portable ke `E:\DevTools` (cargo 1.100.1, toolchain GNU karena MSVC linker tidak tersedia tanpa admin). Setelah itu seluruh klaim CI dapat diverifikasi ulang secara lokal — bukan lagi membaca log GitHub.

## Verifikasi per klaim

| Klaim | Status | Bukti |
|---|---|---|
| `main` rusak, `cargo test` gagal | **PASS (terkonfirmasi)** | `EXIT=101`; `error[E0433]: cannot find type DataError` di `crates/atax-data/tests/audit9.rs:100:27` |
| `cargo clippy -D warnings` gagal di `main` | **PASS (terkonfirmasi)** | `CLIPPY_EXIT=101`, 2 error |
| `atax periksa paket` lulus di `main` | **PASS (terkonfirmasi)** | 6/6 PASS — **tetapi tidak mendeteksi kompilasi rusak**, lihat temuan |
| PR #14 lulus seluruh suite | **PASS (terkonfirmasi)** | `815ee1e`: 136 lulus, 0 gagal, 0 diabaikan |
| Celah K3 awalan `0062` | **PASS (terbukti)** | Tes reproduksi gagal sebelum patch, lulus sesudahnya |
| Branch protection `main` | **FAIL** | `404 Branch not protected`; `rulesets` = `[]` |

## Temuan

### F-1 · `atax periksa paket` buta terhadap kesehatan build (tinggi)

`main` tidak dapat dikompilasi, tetapi validator paket melaporkan 6/6 PASS dengan exit 0. Validator memeriksa integritas berkas, frontmatter, jabatan, pangkat, tautan, dan privasi — tidak satu pun menyentuh `cargo build`. Akibatnya validator dapat hijau pada repo yang tidak dapat dibangun, dan laporan pelaksana yang menyitir "validator 6/6" tidak membuktikan apa pun tentang kebenaran program.

**Usulan:** tambahkan kriteria yang menjalankan `cargo check --workspace` (atau menerima hasil CI sebagai masukan eksplisit), atau perjelas di `tax-core.md` bahwa `periksa paket` adalah pemeriksaan paket dokumentasi, bukan pemeriksaan build.

### F-2 · Tidak ada gerbang merge (tinggi)

`main` tidak dilindungi. Workflow merah tetap dapat di-merge. Tercatat sebagai T-15 untuk Managing Partner.

### F-3 · Celah K3 awalan `0062` (sedang, sudah diperbaiki)

`crates/atax-core/src/gerbang.rs:137-139` tidak menangani `0062…`. Nomor HP bentuk internasional tanpa plus lolos `nomor_bukti_sah` dan dapat masuk `bukti_nomor` lalu terekspor. Diperbaiki di PR #15 dengan TDD.

### F-4 · `main` rusak karena tes, bukan karena kode (rendah, informatif)

Kegagalan `main` berasal dari `crates/atax-data/tests/audit9.rs` yang memakai `DataError` tanpa mengimpor. Kode pustaka sendiri belum terbukti rusak. Ini memperkuat urutan pemulihan: PR #14 (impor) mendahului PR #15 (perilaku).

## Perubahan yang dibuat

| Artefak | Isi |
|---|---|
| PR #15 `hermes/t13-k3-0062` | `gerbang.rs` + `audit13_k3.rs`; 136 lulus, clippy 0, paket 6/6, CI 4/4 hijau |
| `docs/tugas/T-15-pulihkan-main-dan-gerbang-merge.md` | tugas baru untuk Managing Partner dengan kriteria dan urutan |
| `docs/runs/2026-12-05-pemulihan-main.md` | laporan ini |

## Belum beres / BLOCKED / NOT RUN

- **BLOCKED (wewenang):** mengaktifkan branch protection — hanya Managing Partner.
- **BLOCKED (wewenang):** merge PR #14 dan #15 — hanya Managing Partner.
- **NOT RUN:** audit independen PR #15 oleh host lain (Codex). Hermes pelaksana, jadi tidak boleh mengaudit pekerjaannya sendiri.
- **NOT RUN:** uji dengan data asli Google Drive — data tidak ada di host ini.
- **NOT RUN:** T-00, T-04, T-05, T-06, T-07–T-11 — di luar lingkup run ini.

## Pelajaran usulan

Validator paket harus menyatakan secara eksplisit apa yang **tidak** diperiksanya, agar verdict PASS-nya tidak dibaca sebagai bukti program berjalan.

## Langkah berikutnya

Managing Partner memutuskan urutan merge PR #14 → PR #15, lalu mengaktifkan branch protection `main` (T-15) — satu langkah, wewenang Managing Partner.
