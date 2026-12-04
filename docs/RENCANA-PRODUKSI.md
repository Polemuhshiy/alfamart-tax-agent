# Rencana menuju produksi CDO Tax Agent (dijalankan GPT/Codex dan Hermes)
Pelaksana bergantian; auditor selalu host lain. Claude hanya untuk `atax:keputusan`.

| # | ID | Tugas | Pelaksana | Auditor | Selesai bila |
|---|---|---|---|---|---|
| 1 | T-01 | Dispatcher GitHub Actions sesuai docs/otomasi/desain.md (file tugas: T-01-dispatcher.md) | codex | hermes | tes dispatcher lulus (state machine, kuota, putaran, stop, actor) |
| 2 | T-02 | Perbaikan audit-9 (docs/tugas/2026-12-04-audit9-tanggal-dan-sisa.md) | codex | hermes | audit PASS/CONDITIONAL tanpa temuan sedang |
| 3 | T-03 | Ganti nama ke CDO Tax Agent | hermes | codex | diff hanya nama |
| 4 | T-04 | Uji skill 3 jabatan: Engagement Intake, Tax Payment & Assessment, Tax Filing (metode: docs/tugas/T-04-uji-skill.md) | hermes | codex | tiap skill Bintara |
| 5 | T-05 | Uji skill 3 jabatan: Tax QA Manager, Compliance Calendar, Tax Authority Liaison | codex | hermes | tiap skill Bintara |
| 6 | T-06 | Uji skill 3 jabatan: Records & Document Controller, Client Billing, Head of Internal Audit | hermes | codex | tiap skill Bintara |
| 7 | T-07 | Tahap 2 program: `atax spk impor/cocokkan` (spec §7 baris 2) | codex | hermes | penerimaan spec §7 |
| 8 | T-08 | Tahap 3: `atax bayar` — total Barru Rp 4.660.875, selisih tetap SELISIH | hermes | codex | penerimaan spec §7 |
| 9 | T-09 | Tahap 4: `atax surat` dari template asli | codex | hermes | penerimaan spec §7 |
| 10 | T-10 | Tahap 5–6: monitor, QA, arsip, Bapenda, tagih | hermes | codex | penerimaan spec §7 |
| 11 | T-11 | Kasus nyata pertama per jabatan (naik ke Perwira Pertama) | bergantian | host lain | QA PASS pada 1 kasus nyata per jabatan |

Tugas 7–10 butuh data asli yang tidak ada di repo: pelaksana menulis BLOCKED dan meminta Managing Partner melampirkan file ke Issue (bukan ke repo).
**Layak produksi** = jabatan berpangkat ≥ Perwira Pertama + tahap programnya lulus audit + persetujuan Managing Partner (dicatat di register). Pembayaran, surat resmi, tanda tangan dan invoice tetap selalu oleh Managing Partner.
