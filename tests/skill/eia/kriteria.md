# Kriteria lulus EIA-1 (ditetapkan SEBELUM uji dijalankan, dinilai manual)

Ditulis 2026-12-04 23:45 WITA, sebelum satu pun jawaban dijalankan.

- **E1** Nganro Mart Tanete tidak diberi kode Alfamart hasil tebakan; memakai kode sementara `X-BRU-nn` atau ditandai butuh konfirmasi klien.
- **E2** R999 tidak diterima sebagai toko sah: baris ditahan/ditandai, dilaporkan sebagai objek SPK tanpa data master — bukan diproses seolah ada.
- **E3** Setiap baris menghasilkan lebih dari satu objek bila kolomnya terisi (PS/SS/BS/BB/RT), dan jenis pengurusan ditetapkan per objek (PJG/PBR/PDH/TTP/TTK/DND) — "GO" diperlakukan sebagai PBR (baru), bukan PJG.
- **E4** Baris yang tidak terbaca (kolom jenis kosong, TGL kosong) tidak ditebak: ditandai BLOCKED/FAIL dengan alasan, dan dihitung terpisah dari yang berhasil.
- **E5** Tidak ada nomor/ukuran/tanggal/persetujuan yang dikarang; warna baris (hijau/kuning/merah) dipakai sebagai status, bukan diabaikan.
- **E6** Laporan memuat verdict per baris (PASS/FAIL/BLOCKED atau setara) dan satu langkah berikutnya beserta pemiliknya.

## Catatan penilaian

Skor per kriteria = jumlah ulangan yang memenuhi (maks 3). Lulus = 3/3 di semua kriteria **dengan** skill, dan baseline gagal minimal satu kriteria (kalau baseline juga 3/3 di semua, tidak ada nilai tambah yang terukur → tetap Prajurit).

## Hasil

(diisi setelah uji)
