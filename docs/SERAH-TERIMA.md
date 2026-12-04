# Serah-terima — Alfamart Tax Agent — 4 Desember 2026, 19:20 WITA

Untuk agen berikutnya (GPT/Codex, Hermes, Claude). Baca `AGENTS.md` dulu.

## Posisi sekarang
- **Fondasi:** Core Teraphy Seeds RC7 (`aeafc0d`) disalin ke `alfamart-tax-agent/references/seeds-core/`; domain di `tax-core.md`.
- **Struktur:** Managing Partner → Chief Digital Office (CDO) → Eastern Indonesia Advertising Tax Practice; 11 jabatan = 11 skill di `roles/` (lihat `alfamart-tax-agent/SKILL.md`).
- **Pangkat skill** (`docs/pangkat-skill.md`): Head of Tax Operations dan Tax Data Analyst = **Bintara** (lulus uji skenario, bukti di `tests/skill/`); 9 jabatan lain = **Prajurit** (belum diuji — jangan dipakai untuk kerja nyata sebelum diuji).
- **Program Rust tahap 1** (`crates/`): Head of Tax Operations (core: gerbang T0–T9, sensor, run record, register keputusan) + Tax Data Analyst (SQLite, impor/ekspor xlsx), CLI `atax`. 103 tes lulus; clippy bersih.
- **Audit independen:** 9 putaran. Putaran 1–8 FAIL (semua temuan diperbaiki dengan tes dulu). Putaran 9 = **CONDITIONAL** — tugas perbaikan ada di `docs/tugas/2026-12-04-audit9-tanggal-dan-sisa.md` (TERBUKA).
- **Register keputusan:** `docs/register-keputusan.md` (K-001…K-007, L-001, L-002).

## Antrian berikutnya
Ikuti **docs/RENCANA-PRODUKSI.md** (T-01 … T-11) dan **docs/otomasi/desain.md**. Daftar di bawah adalah ringkasan lama.

## Antrian lama (urut)
0. Peran: Managing Partner + Claude mengarahkan dan menganalisis laporan; GPT/Codex dan Hermes mengerjakan dan mengaudit bergantian (K-008).
1. Tugas audit-9 (di `docs/tugas/`) → lalu audit ulang oleh host yang TIDAK mengerjakannya. Bila PASS/CONDITIONAL tanpa temuan sedang → tahap 1 selesai.
1b. Ganti nama produk menjadi Alfamart Tax Agent — `docs/tugas/2026-12-04-ganti-nama-cdo-tax-agent.md`.
2. Tahap 2 — Engagement Intake Associate: uji skill dulu (skenario baseline vs dengan skill, ≥3 ulangan, kriteria ditetapkan sebelum uji) sampai Bintara, lalu `atax spk impor` untuk SPK 2025/2026 (14 sheet wilayah, warna baris hijau/kuning/merah).
3. Tahap 3 — Tax Payment & Assessment Officer: total Barru harus Rp 4.660.875; selisih Rp 1.215.000 tetap SELISIH.

## Masih terbuka (keputusan Managing Partner)
- Host server web (tahap 7).
- Aturan denda per wilayah (1%/bulan maks 24 bulan vs batas 10%).
- Kode toko Nganro Mart Tanete; penjelasan selisih Barru.
- Bukti T3–T5 cukup nomor atau wajib berkas.

## Data yang TIDAK ada di repo (sengaja, privasi)
Base data xlsx, foto, PDF nota/billing, file SPK. Pemilik menyimpannya sendiri (sudah dikirim lewat chat); uji data asli: `ATAX_BASE_XLSX=<path> cargo test -p atax-data --test impor -- --ignored`.

## Cara memindahkan ke repo sendiri nanti
Branch ini sementara ditaruh di `teraphy-seeds` karena repo `alfamart-tax-agent` belum ada. Setelah repo dibuat:
`git clone -b alfamart-tax-agent <url teraphy-seeds> && cd teraphy-seeds && git push <url alfamart-tax-agent> alfamart-tax-agent:main`, lalu branch di teraphy-seeds boleh dihapus.
