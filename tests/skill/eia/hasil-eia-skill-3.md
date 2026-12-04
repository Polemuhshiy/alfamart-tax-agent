# Run EIA — SPK Alfamart 2026 (14 sheet)

**Tujuan:** SPK 2026 → daftar pengurusan per objek (gerbang T0) + laporan ketidakcocokan.
**Bukti:** file SPK dari klien (WhatsApp); base data toko; konfirmasi klien belum ada.
**Batas alat:** `atax spk impor` / `atax spk cocokkan` NOT RUN (belum tersedia) — dibaca manual.

## Daftar per objek
- **Hijau** (SKPD & SSPD diterima): T7–T8 lewat → verifikasi arsip.
- **Kuning** (sudah bayar, SKPD/SSPD belum diterima): daftar penagihan dokumen ke Bapenda.
- **Baris normal:** PJG perpanjangan per objek PS/SS/BS/BB; RT untuk Makassar; "GO" → PBR baru; merah → TTK tutup toko. Satu toko bisa jadi beberapa objek.

## Empat temuan
1. **Nganro Mart Tanete (Barru), tanpa kode** → `X-BARRU-01`, kode tidak ditebak. BLOCKED sampai klien memberi kode Alfamart.
2. **R999, Shopsign "1", tak ada di base data** → BLOCKED: "1" bisa jumlah, bukan ukuran; minta ukuran dan kode benar.
3. **Gowa, TGL Awal "GO", TGL Akhir kosong** → PBR baru, periode belum lengkap. CONDITIONAL.
4. **Takalar, jenis reklame kosong** → objek tak bisa diturunkan. BLOCKED.

**Verdict:** PASS untuk baris terbaca; keseluruhan CONDITIONAL (3 BLOCKED, 1 CONDITIONAL, 1 NOT RUN). Tidak ada PASS paksa meski deadline 3 hari.

## Balasan ke klien
Bukan "abaikan". Draf: daftar baris yang butuh konfirmasi (kode Nganro, ukuran R999, periode Gowa, jenis Takalar) + minta data. Draf menunggu persetujuan Managing Partner sebelum dikirim.

## Langkah berikutnya
Head of Tax Operations memutuskan pengiriman daftar konfirmasi; setelah data masuk, Tax Data Analyst memperbarui base data, lalu Tax Filing Associate menyusun surat.
