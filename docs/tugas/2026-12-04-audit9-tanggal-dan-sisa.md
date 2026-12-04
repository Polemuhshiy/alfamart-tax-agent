# Tugas: perbaiki temuan audit ke-9 tahap 1
Status: DIKERJAKAN oleh codex
Pemilik: Head of Tax Operations · Disarankan untuk: Codex (pembagian beban kredit)

Audit ke-9 (Head of Internal Audit, 4 Des 2026 14:12 WITA) berverdict **CONDITIONAL**: tidak ada jalur gerbang salah, penimpaan data, atau kebocoran nomor pribadi. Temuan 1–2 wajib diperbaiki sebelum tahap 2.

| # | Tingkat | Temuan | Kriteria selesai (tes yang harus ada dan lulus) |
|---|---|---|---|
| 1 | SEDANG | Workbook epoch 1904 (Mac): tanggal bergeser 4 tahun — `crates/atax-data/src/impor.rs` `serial_ke_tanggal` mengabaikan epoch | xlsx dengan `wb.epoch = CALENDAR_MAC_1904` dan Masa Berlaku 2026-01-01 tersimpan 2026-01-01, atau baris ditolak FAIL; tidak pernah tanggal lain |
| 2 | RENDAH-SEDANG | Sel durasi diterima sebagai tanggal; jam ISO rusak (`2026-01-05T99:99:99`) diterima | keduanya → FAIL, tidak tersimpan |
| 3 | RENDAH | Persetujuan dicatat di gerbang T0–T5 tanpa validasi (`simpan.rs`) | persetujuan di gerbang <T6 diabaikan (tidak disimpan) atau divalidasi sama seperti T6 |
| 4 | RENDAH | Ekspor lewat symlink rusak; jeda cek–simpan | ekspor menolak path yang merupakan symlink (`symlink_metadata`) dan membuat file dengan create-new |
| 5 | RENDAH | `UPDATE bukti.file_sha256` dari NULL ke hash | putuskan & dokumentasikan: izinkan hanya NULL→hash satu kali (catat di `gerbang_log`) atau larang; tes untuk pilihan itu |
| 6 | RENDAH | `--verdict "CONDITIONAL:"` tanpa alasan diterima | ditolak; sama untuk `N/A:` kosong |

Setelah selesai: minta audit ulang oleh host yang tidak mengerjakan perbaikan ini.

## Laporan pelaksana · 4 Desember 2026, 19.37 WITA

Tugas: Audit-9 tanggal dan sisa · pelaksana Codex, auditor Hermes.  
Repo/branch/PR: Polemuhshiy/alfamart-tax-agent · codex/audit9 → main · [PR #1](https://github.com/Polemuhshiy/alfamart-tax-agent/pull/1).  
HEAD implementasi yang diuji: `df972de433fe4f8c378d19598318408d1c928943`.  
Verdict: CONDITIONAL menunggu audit independen Hermes.

| Kriteria | Verdict | Bukti |
|---|---|---|
| 1 · epoch 1904 | PASS | `epoch_mac_sel_tanggal`, `epoch_mac_serial_polos`. Sebelum perbaikan kedua nilai menjadi 2021-12-31. Sesudahnya kedua baris menyimpan 2026-01-01. Fixture sintetis dibuat dengan openpyxl, `wb.epoch = CALENDAR_MAC_1904`. |
| 2 · durasi dan jam ISO | PASS | `durasi_bukan_tanggal`, `jam_iso_rusak_ditolak`. Keduanya menghasilkan cek FAIL dan tidak menulis baris objek. |
| 3 · persetujuan dini | PASS | `persetujuan_dini_diabaikan`. Di bawah T6, nama dan tanggal persetujuan diabaikan. Tes transisi dan CLI T6 tetap lulus. |
| 4 · ekspor | PASS | `ekspor_menolak_symlink_rusak`, `ekspor_tidak_menimpa_file_yang_ada`. Ekspor mengecek symlink dan membuka tujuan dengan `File::create_new`. Dua proses CLI ke tujuan sama menghasilkan kode keluar 0 dan 1, dengan satu workbook enam sheet yang bisa dibaca. |
| 5 · bukti | PASS | `bukti_tanpa_hash_tetap_immutabel`. Keputusan implementasi: setelah bukti tercatat tanpa hash, aplikasi menolak penambahan hash pada nomor yang sama. Transaksi gagal mempertahankan gerbang sebelumnya serta nilai NULL. |
| 6 · verdict kosong | PASS | `audit9_verdict_bertitik_dua_wajib_alasan` menjalankan CLI dengan `CONDITIONAL:` dan `N/A:   `. Keduanya keluar 1, register keputusan tetap kosong. |

**Perintah dijalankan**
- `cargo test --workspace --no-fail-fast` sebelum perbaikan dengan tes baru → 103 lulus, 8 gagal. Setelah perbaikan → 111 lulus, 0 gagal.
- `cargo clippy --workspace --all-targets -- -D warnings` → keluar 0.
- `atax --db <db-temporer> data impor <fixture> --klien CONTOH` → keluar 1 sesuai dua baris ditolak. Kueri SQLite menunjukkan hanya dua baris objek, keduanya bertanggal 2026-01-01.
- `atax --db <db-temporer> data ekspor <tujuan-baru>` dua proses serentak → kode keluar 0 dan 1.

**Belum beres / BLOCKED / NOT RUN:** audit independen belum dijalankan. Pengujian data asli NOT RUN; pengujian pelaksana memakai fixture sintetis. Tugas ganti nama belum dimulai.  
**Langkah berikutnya:** audit ulang PR #1 pada HEAD terbarunya — Hermes.
