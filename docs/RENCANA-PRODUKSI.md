# Rencana menuju produksi Alfamart Tax Agent
Pengatur: **Hermes** (cron 30 menit di laptop; membuat Issue, memicu Codex dengan `@codex` dari akun Managing Partner). Dispatcher GitHub Actions (T-01) DITUNDA sampai loop Hermes terbukti.
Lane ditentukan oleh lokasi data: **Hermes** = tugas yang butuh data asli di Google Drive (bucket: `2026 Air Karst/2026 Alfamart Pajak Reklame`); **Codex cloud** = tugas yang cukup dengan repo. Auditor selalu host lain.
Ukuran tugas: ≤ setengah hari, diff ±300 baris; kriteria ditulis sebelum kerja; audit = diff + kriteria (kerangka §5).
Model: model terkuat untuk audit yang menyentuh gerbang/uang/data pribadi; model lebih hemat untuk run uji skill (penilaian tetap oleh auditor).

| Gel. | ID | Tugas | Lane (pelaksana) | Auditor | Bergantung |
|---|---|---|---|---|---|
| A | T-02 | Perbaikan audit-9 (docs/tugas/2026-12-04-audit9-tanggal-dan-sisa.md) | codex | hermes | – |
| A | T-04 | Uji skill: Engagement Intake, Tax Payment & Assessment, Tax Filing (metode T-04-uji-skill.md) | hermes | codex | – |
| B | T-13 | Tutup 6 jalur bobol bukti/privasi + CI ubuntu/windows (docs/tugas/T-13-audit10-jalur-bobol.md) | codex | hermes | T-02 |
| B | T-05 | Uji skill: Tax QA Manager, Compliance Calendar, Tax Authority Liaison | hermes | codex | T-04 |
| C | T-06 | Uji skill: Records & Document Controller, Client Billing, Head of Internal Audit | hermes | codex | T-05 |
| C | T-00 | Struktur folder Drive baru per blueprint (hanya menambah) + manifest berkas data asli (path, sha256) di Drive, bukan di repo | hermes | codex (cek manifest & tidak ada data asli di repo) | – |
| D | T-07a/b | Tahap 2 SPK: (a) parser SPK dengan fixture sintetis; (b) uji pada SPK asli dari Drive | a: codex · b: hermes | silang | T-13, T-00 |
| E | T-08a/b | Tahap 3 bayar: (a) aturan tarif/denda + tes; (b) Barru asli = Rp 4.660.875, selisih tetap SELISIH | a: codex · b: hermes | silang | T-07 |
| F | T-09a/b | Tahap 4 surat: (a) pengisi template + tes; (b) template asli Drive, hasil = surat lama | a: codex · b: hermes | silang | T-08 |
| G | T-10a–c | Tahap 5–6: monitor/QA, arsip/Bapenda, tagih | bergantian per data | silang | T-09 |
| H | T-11 | Kasus nyata pertama per jabatan → Perwira Pertama | hermes | codex | skill Bintara + tahap terkait |
| C | T-12 | Validator paket Seeds disesuaikan untuk paket ini (scripts/ di seeds-core sebagai acuan, tanpa menyunting salinannya) | codex | hermes | – |
| – | T-01 | Dispatcher GitHub Actions (opsional) | codex | hermes | loop Hermes terbukti 1 minggu |

Satu gelombang boleh berjalan paralel; tugas yang menyentuh berkas sama tidak boleh paralel.
**Target hari ini:** gelombang A–C (audit-9 tuntas, 11 skill Bintara, struktur Drive). **Beberapa hari:** D–H.
**Layak produksi** = jabatan ≥ Perwira Pertama + tahap programnya lulus audit + persetujuan Managing Partner (register). Pembayaran, surat resmi, tanda tangan, invoice selalu oleh Managing Partner.
