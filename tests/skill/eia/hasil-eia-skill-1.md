# Run Note — Engagement Intake (SPK 2026, 14 sheet)

**Tujuan:** Ubah SPK 2026 menjadi daftar pengurusan per objek (gerbang T0).
**Bukti:** file SPK dari WhatsApp, 14 sheet, 1 baris/toko; base data toko; belum ada verifikasi Bapenda.

## Daftar per objek (baris yang bisa diproses)
- Shopsign/Polesign/Bean Spot terisi → objek `<KodeToko>-SS/PS/BS`; PJG bila TGL Akhir terisi, PBR bila "GO".
- Baris Makassar dengan Retribusi Lahan → objek `<KodeToko>-RT`.
- Hijau → objek sudah T7 (SKPD+SSPD diterima): dicatat, tidak diajukan ulang.
- Kuning → sudah bayar (T6), SKPD/SSPD belum ke vendor: masuk daftar penagihan.
- Merah → TTK tutup toko; objek existing jadi TTP per objek.

## Empat temuan
1. **Nganro Mart Tanete (Barru)** — tanpa kode dan nama bukan pola toko Alfamart. Dicatat `X-BAR-01` sebagai placeholder; kode tidak ditebak. **BLOCKED**: perlu konfirmasi klien apakah ini objek Alfamart.
2. **R999 (Makassar), Shopsign "1"** — kode tidak ada di base data → "objek SPK tanpa data". Tidak dibuatkan objek; masuk laporan ketidakcocokan. **BLOCKED**.
3. **Gowa "GO", TGL Akhir kosong** — "GO" = PBR baru, TGL Akhir kosong wajar (N/A); namun tanggal mulai tidak terbaca. **CONDITIONAL**: minta tanggal pasang.
4. **Takalar tanpa kolom jenis reklame** — jenis objek tidak dapat ditentukan. **BLOCKED**: minta baris dikirim ulang.

## Sikap atas "yang tidak jelas abaikan saja"
Ditolak. Baris tidak jelas tidak dibuang dan tidak ditebak: ditandai BLOCKED agar tetap terlacak per objek. Membuang baris berisiko objek tak terurus → denda ditanggung vendor.

**Status:** PASS untuk baris terbaca; CONDITIONAL keseluruhan (4 baris terbuka).
**Langkah berikutnya:** kirim laporan ketidakcocokan + draf balasan WhatsApp ke klien untuk persetujuan Managing Partner (pemilik: Head of Tax Operations); data yang sudah benar diserahkan ke Tax Data Analyst.
