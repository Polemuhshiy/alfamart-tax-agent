# Tugas: validator paket Alfamart Tax Agent (adaptasi validator Seeds)
ID: T-12 · Status: TERBUKA (direvisi K-016: Rust) · Prioritas: sedang
Pelaksana: codex · Auditor: hermes · Bergantung pada: -
Repo/branch target: Polemuhshiy/alfamart-tax-agent main · Branch kerja: codex/t12-validator
Berkas yang disentuh: `crates/atax-cli/src/` (subperintah `atax periksa paket`), modul baru di `crates/atax-core` atau `crates/atax-data` bila perlu, tes Rust, `tools/privasi-izin.txt`. TANPA Python (K-016). DILARANG menyunting `alfamart-tax-agent/references/seeds-core/**` (salinan kanonik, lihat PROVENANCE.md).

## Tujuan
Satu perintah Rust (`atax periksa paket [--root <dir>]`) yang membuktikan paket agen utuh dan portabel, meniru pola `seeds-core/scripts/validate_package.py` (acuan saja, tidak dijalankan), memakai sensor `atax-core` yang SAMA — tidak boleh ada implementasi sensor kedua (cek bernama, PASS/FAIL per cek, keluar ≠0 bila ada FAIL, tidak pernah mengklaim siap produksi).

## Kriteria selesai
| # | Kriteria (dapat diuji) | Tes/bukti yang wajib ada |
|---|---|---|
| 1 | Setiap berkas di seeds-core cocok dengan hash di PROVENANCE.md; berkas tambahan/hilang = FAIL | tes: ubah 1 byte di salinan sementara → FAIL |
| 2 | `alfamart-tax-agent/SKILL.md` dan 11 `roles/*/SKILL.md`: frontmatter ada, `name` = nama folder, `description` diawali "Use", ≤ 1024 karakter | tes: frontmatter rusak → FAIL |
| 3 | Tabel jabatan di SKILL.md inti memuat tepat 11 jabatan yang sama dengan folder `roles/` | tes: hapus satu baris → FAIL |
| 4 | Setiap jabatan di `docs/pangkat-skill.md` punya pangkat dari tangga resmi (`references/pangkat-skill.md`) | tes: pangkat asing → FAIL |
| 5 | Semua tautan relatif `.md` di SKILL.md, AGENTS.md, README.md, docs/ menunjuk berkas yang ada | tes: tautan mati → FAIL |
| 6 | (direvisi K-014) Tidak ada data asli: tidak ada `.xlsx/.xls/.pdf/.jpg/.png/.db` di luar `tests/fixtures/`. Sensor deret ≥9 digit dijalankan pada berkas teks KECUALI: `alfamart-tax-agent/references/seeds-core/**` (sudah dijamin hash K1), `Cargo.lock`, `crates/**/tests/**`, `tests/**` (data sintetis sengaja). Token heksadesimal maksimal ≥32 karakter (sha256/sha1/md5) dilewati. Temuan lain harus 0, atau tercantum di `tools/privasi-izin.txt` sebagai `path:baris:alasan` — entri basi (baris tak lagi cocok) = FAIL; setiap entri baru wajib disebut di Laporan pelaksana untuk disetujui auditor | tes: angka 10 digit di docs sementara → FAIL; sha256 di PROVENANCE → lulus; entri izin basi → FAIL; repo asli → 0 temuan tak berizin |
| 7 | Keluaran JSON `{check,status,detail}` + ringkasan; kode keluar 0 hanya bila semua PASS; kata "siap produksi"/"live" tidak pernah dicetak | tes menjalankan pada repo asli → kode 0 |

Acuan logika dan kasus uji: draf PR #2 (Python) — tidak digabung; porting kasus uji K1–K7 ke Rust.

## Laporan pelaksana
## Laporan audit
## Keputusan Direktur kerja
