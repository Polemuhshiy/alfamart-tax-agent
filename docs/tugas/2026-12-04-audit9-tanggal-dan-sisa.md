# Tugas: perbaiki temuan audit ke-9 tahap 1
Status: TERBUKA (belum diambil host mana pun)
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
