# Tugas: struktur folder Google Drive + manifest berkas data asli
ID: T-00 · Status: TERBUKA · Prioritas: tinggi
Pelaksana: hermes · Auditor: codex · Bergantung pada: -
Repo/branch target: Polemuhshiy/alfamart-tax-agent main · Branch kerja: hermes/t00-drive
Berkas repo yang disentuh: `docs/runs/2026-12-04-t00-drive.md` (laporan, TANPA data asli). Semua lainnya di DATA_DRIVE.

## Tujuan
Drive `2026 Air Karst/2026 Alfamart Pajak Reklame` siap dipakai agen: folder baru sesuai blueprint, dan manifest yang membuktikan berkas lama tidak berubah.

## Kriteria selesai
| # | Kriteria (dapat diuji) | Tes/bukti yang wajib ada |
|---|---|---|
| 1 | Sebelum apa pun: `_manifest/manifest-awal-<tanggal>.csv` berisi path relatif, ukuran, sha256, waktu ubah untuk SEMUA berkas yang sudah ada | jumlah baris = jumlah berkas (perintah hitung) |
| 2 | Folder baru dibuat HANYA dengan menambah, mengikuti blueprint (per kabupaten/kota → per toko/objek → 00-SPK, 01-Surat, 02-Nota-SKPD, 03-Bayar, 04-SSPD, 05-Resi-Arsip); tidak ada berkas lama yang dipindah, diubah nama, atau dihapus | `manifest-akhir` dibandingkan `manifest-awal`: semua baris lama identik |
| 3 | Berkas lama dipetakan ke objek lewat `_manifest/peta-berkas.csv` (path lama → ObjekId → jenis dokumen → gerbang), bukan dengan memindah berkas; yang tidak bisa dipetakan diberi status TIDAK-DIKETAHUI | jumlah dipetakan / tidak diketahui dilaporkan |
| 4 | Laporan di repo hanya berisi angka ringkas dan struktur folder; tidak ada nama orang, nomor HP/rekening, atau isi dokumen | Codex menjalankan sensor `atax-core` + grep deret ≥9 digit pada laporan → nol temuan |

## Laporan pelaksana
## Laporan audit
## Keputusan Direktur kerja
