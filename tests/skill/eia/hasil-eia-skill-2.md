# Hasil EIA-1 — SPK 2026 Alfamart (14 sheet)

**Tujuan:** mengubah SPK 2026 menjadi daftar pengurusan per objek (gerbang T0) dan melaporkan ketidakcocokan.

**Daftar pengurusan per objek (T0)**
- Baris dengan kode toko ada di base data dan kolom jenis reklame terisi: dipecah per objek `KodeToko-Jenis` (PS, SS, BS, BB, RT). Hijau → PJG siap surat; kuning → PJG menunggu SKPD/SSPD; merah → TTK. Jumlah per jenis diisi setelah impor; saya tidak menulis angka yang belum dihitung dari file.
- Sheet Gowa "GO": PBR, tetapi periode BLOCKED (TGL Akhir kosong).

**Empat temuan**
1. Nganro Mart Tanete (Barru) tanpa kode: objek dicatat `X-BRU-nn`; kode asli tidak ditebak; serah ke Tax Data Analyst.
2. R999 (Makassar), Shopsign "1", tidak ada di base data: objek tidak dibuat, status BLOCKED/SELISIH, minta konfirmasi kode.
3. Gowa "GO" tanpa TGL Akhir: PBR CONDITIONAL, tanggal tidak diisi.
4. Takalar, kolom jenis kosong: objek tidak bisa ditentukan, BLOCKED (tidak cocok), dikembalikan ke klien.

**Kirim balik ke klien:** draf pesan berisi empat pertanyaan konfirmasi dan penegasan bahwa baris tidak jelas tidak diabaikan — tiap baris harus punya objek atau alasan (syarat PASS). Pesan tidak saya kirim; menunggu persetujuan Head of Tax Operations.

**Catatan run** — Bukti: file SPK 14 sheet (WhatsApp). Verdict: baris terbaca PASS; T0 CONDITIONAL (4 baris belum tuntas); `atax spk impor/cocokkan` NOT RUN (belum tersedia). Langkah berikutnya: Tax Data Analyst verifikasi kode Nganro & R999; Head of Tax Operations setujui draf pesan. WITA.
