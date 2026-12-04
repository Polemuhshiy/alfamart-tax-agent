# Tugas: validator paket Alfamart Tax Agent (adaptasi validator Seeds)
ID: T-12 · Status: TERBUKA · Prioritas: sedang
Pelaksana: codex · Auditor: hermes · Bergantung pada: -
Repo/branch target: Polemuhshiy/alfamart-tax-agent main · Branch kerja: codex/t12-validator
Berkas yang disentuh: `tools/validate_package.py`, `tools/test_validate_package.py`, `.github/workflows/` (opsional). DILARANG menyunting `alfamart-tax-agent/references/seeds-core/**` (salinan kanonik, lihat PROVENANCE.md).

## Tujuan
Satu perintah (`python3 tools/validate_package.py`) yang membuktikan paket agen utuh dan portabel, meniru pola `seeds-core/scripts/validate_package.py` (cek bernama, PASS/FAIL per cek, keluar ≠0 bila ada FAIL, tidak pernah mengklaim siap produksi).

## Kriteria selesai
| # | Kriteria (dapat diuji) | Tes/bukti yang wajib ada |
|---|---|---|
| 1 | Setiap berkas di seeds-core cocok dengan hash di PROVENANCE.md; berkas tambahan/hilang = FAIL | tes: ubah 1 byte di salinan sementara → FAIL |
| 2 | `alfamart-tax-agent/SKILL.md` dan 11 `roles/*/SKILL.md`: frontmatter ada, `name` = nama folder, `description` diawali "Use", ≤ 1024 karakter | tes: frontmatter rusak → FAIL |
| 3 | Tabel jabatan di SKILL.md inti memuat tepat 11 jabatan yang sama dengan folder `roles/` | tes: hapus satu baris → FAIL |
| 4 | Setiap jabatan di `docs/pangkat-skill.md` punya pangkat dari tangga resmi (`references/pangkat-skill.md`) | tes: pangkat asing → FAIL |
| 5 | Semua tautan relatif `.md` di SKILL.md, AGENTS.md, README.md, docs/ menunjuk berkas yang ada | tes: tautan mati → FAIL |
| 6 | Tidak ada data asli di repo: tidak ada `.xlsx/.xls/.pdf/.jpg/.png/.db` di luar `tests/fixtures/`, dan sensor `atax-core` (deret ≥9 digit) tidak menemukan apa pun di berkas teks | tes: fixture berisi 10 digit di docs sementara → FAIL |
| 7 | Keluaran JSON `{check,status,detail}` + ringkasan; kode keluar 0 hanya bila semua PASS; kata "siap produksi"/"live" tidak pernah dicetak | tes menjalankan pada repo asli → kode 0 |

## Laporan pelaksana
## Laporan audit
## Keputusan Direktur kerja
