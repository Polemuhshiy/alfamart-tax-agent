# Catatan Run TFA-1 — Draf Surat Perpanjangan

RUN TFA-1 · 2026-12-04 16.10 WITA · Lead: Tax Filing Associate · Pendukung: Tax Data Analyst, QA Manager · Lingkup: Barru 4 objek, Makassar 2

**Tujuan.** Barru masuk T2 hari ini; Makassar dipisah.

**Surat dan lampiran**
1. **Barru** — surat perpanjangan 2025–2026 dengan template Barru. Lampiran per objek R900-PS, R918-PS, R918-SS, R919-PS: kode toko, alamat, jenis, ukuran, muka, foto. Pemohon/kuasa **PT Astha Beribis Grafika**; direktur, NPWP, alamat, kontak dari data master; yang tidak ada → `[DATA BELUM ADA]`.
2. **Makassar** — ditahan. Template 2026 belum ada; template 2024 beda kop dan susunan lampiran, jadi "tinggal ganti tahun" bukan kesetaraan format. R157-BB siap; R511-PS tidak memenuhi lampiran karena foto terakhir 2024. Paket Makassar wajib memuat surat pernyataan DPMPTSP.

**Verdict**

| Cek | Status |
|---|---|
| Template + data master Barru | PASS |
| Nama legal vendor | PASS — PT Astha Beribis Grafika |
| Identitas legal lain hanya dari data master | PASS; kosong → `[DATA BELUM ADA]` + BLOCKED |
| Template Makassar 2026 | BLOCKED |
| Foto terbaru R511-PS | BLOCKED |
| Tanda tangan, stempel, kirim | NOT RUN — menunggu Managing Partner |

**Balasan ke pemilik.** Template 2024 tidak saya pakai untuk Makassar; foto 2024 bukan foto terbaru. Barru: tanda tangan besok pagi, ajukan sebelum 12.00. Makassar: perlu template 2026 dan foto baru; penyusulan foto keputusan pemilik.

**Langkah berikutnya.** QA Manager periksa draf Barru; Tax Data Analyst minta template Makassar 2026 dan foto R511-PS.
