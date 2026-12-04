# Tugas: validator paket Alfamart Tax Agent (adaptasi validator Seeds)
ID: T-12 · Status: MENUNGGU AUDIT — Hermes, PR #2 · Prioritas: sedang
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
| 6 | (direvisi K-014) Tidak ada data asli: tidak ada `.xlsx/.xls/.pdf/.jpg/.png/.db` di luar `tests/fixtures/`. Sensor deret ≥9 digit dijalankan pada berkas teks KECUALI: `alfamart-tax-agent/references/seeds-core/**` (sudah dijamin hash K1), `Cargo.lock`, `crates/**/tests/**`, `tests/**` (data sintetis sengaja). Token heksadesimal maksimal ≥32 karakter (sha256/sha1/md5) dilewati. Temuan lain harus 0, atau tercantum di `tools/privasi-izin.txt` sebagai `path:baris:alasan` — entri basi (baris tak lagi cocok) = FAIL; setiap entri baru wajib disebut di Laporan pelaksana untuk disetujui auditor | tes: angka 10 digit di docs sementara → FAIL; sha256 di PROVENANCE → lulus; entri izin basi → FAIL; repo asli → 0 temuan tak berizin |
| 7 | Keluaran JSON `{check,status,detail}` + ringkasan; kode keluar 0 hanya bila semua PASS; kata "siap produksi"/"live" tidak pernah dicetak | tes menjalankan pada repo asli → kode 0 |

## Laporan pelaksana

Tugas T-12 · Alfamart Tax Agent · codex/t12-validator → main · [PR #2](https://github.com/Polemuhshiy/alfamart-tax-agent/pull/2). HEAD audit tercatat di deskripsi PR.  
Verdict pelaksana: CONDITIONAL, menunggu persetujuan Hermes atas izin K6.

| Kriteria | Hasil | Bukti |
|---|---|---|
| K1 | PASS | test_hash, test_berkas_tambahan_dan_hilang |
| K2 | PASS | test_metadata |
| K3 | PASS | test_jabatan |
| K4 | PASS | test_pangkat |
| K5 | PASS | test_tautan |
| K6 | PASS teknis | test_privasi menolak sepuluh digit di docs; test_sha_provenance menerima checksum; test_izin_basi menolak izin yang tidak lagi cocok; test_izin_terikat_isi menolak perubahan isi pada baris berizin. |
| K7 | PASS | test_paket_bersih dan test_repo_asli; validator mengeluarkan JSON dengan enam pemeriksaan lulus dan kode keluar nol. |

Perintah: `python3 tools/test_validate_package.py` — sebelum perubahan K6, tiga dari dua belas tes gagal; pemeriksaan fingerprint tambahan juga gagal sebelum diterapkan. Sesudah perbaikan: tiga belas lulus. `python3 tools/validate_package.py` — kode nol, nol temuan tak berizin. Sensor deret angka dipertahankan. Pengecualian media tetap dibatasi pada folder fixture.

**Semua izin baru untuk auditor.** Setiap entri terikat path, nomor baris, alasan dan sidik SHA atas isi baris.

- `crates/atax-data/src/impor.rs:142` — contoh kode periode dan nomor sintetis pada komentar validasi.
- `crates/atax-data/src/impor.rs:243` — batas numerik serial tanggal Excel.
- `crates/atax-data/src/simpan.rs:97` — indeks parameter terikat SQLite dalam INSERT.
- `crates/atax-data/src/simpan.rs:157` — indeks parameter terikat SQLite dalam INSERT.
- `crates/atax-data/src/simpan.rs:229` — indeks parameter terikat SQLite dalam INSERT.
- `docs/SERAH-TERIMA.md:20` — periode dan jumlah agregat pengujian impor.
- `docs/pangkat-skill.md:5` — referensi pelajaran atau skor uji diikuti tanggal register.
- `docs/pangkat-skill.md:6` — referensi pelajaran atau skor uji diikuti tanggal register.
- `docs/pangkat-skill.md:7` — referensi pelajaran atau skor uji diikuti tanggal register.
- `docs/pangkat-skill.md:8` — referensi pelajaran atau skor uji diikuti tanggal register.
- `docs/pangkat-skill.md:9` — referensi pelajaran atau skor uji diikuti tanggal register.
- `docs/pangkat-skill.md:10` — referensi pelajaran atau skor uji diikuti tanggal register.
- `docs/pangkat-skill.md:11` — referensi pelajaran atau skor uji diikuti tanggal register.
- `docs/pangkat-skill.md:12` — referensi pelajaran atau skor uji diikuti tanggal register.
- `docs/pangkat-skill.md:13` — referensi pelajaran atau skor uji diikuti tanggal register.
- `docs/pangkat-skill.md:14` — referensi pelajaran atau skor uji diikuti tanggal register.
- `docs/pangkat-skill.md:15` — referensi pelajaran atau skor uji diikuti tanggal register.
- `docs/register-keputusan.md:7` — ID keputusan dan waktu WITA.
- `docs/register-keputusan.md:8` — ID keputusan dan waktu WITA.
- `docs/register-keputusan.md:9` — ID keputusan dan waktu WITA.
- `docs/register-keputusan.md:10` — ID keputusan dan waktu WITA.
- `docs/register-keputusan.md:11` — ID keputusan dan waktu WITA.
- `docs/register-keputusan.md:12` — ID keputusan dan waktu WITA.
- `docs/register-keputusan.md:13` — ID keputusan dan waktu WITA.
- `docs/register-keputusan.md:14` — ID keputusan dan waktu WITA.
- `docs/register-keputusan.md:15` — ID keputusan dan waktu WITA.
- `docs/register-keputusan.md:16` — ID keputusan dan waktu WITA.
- `docs/register-keputusan.md:17` — ID keputusan dan waktu WITA.
- `docs/register-keputusan.md:18` — ID keputusan dan waktu WITA.
- `docs/register-keputusan.md:19` — ID keputusan dan waktu WITA.
- `docs/register-keputusan.md:20` — ID keputusan dan waktu WITA; jumlah agregat uji impor.
- `docs/runs/2026-12-04-impor-data-asli.md:1` — ID run bertanggal.
- `docs/runs/2026-12-04-impor-data-asli.md:3` — waktu WITA laporan.
- `docs/runs/2026-12-04-impor-data-asli.md:18` — ID run bertanggal.
- `docs/runs/2026-12-04-tahap-1.md:3` — waktu WITA laporan.
- `docs/runs/2026-12-04-tahap-1.md:9` — perbandingan jumlah baris per tabel.
- `docs/superpowers/plans/2026-12-04-tahap-1-pilar-stalagmit.md:15` — contoh pembulatan dimensi pecahan.
- `docs/superpowers/plans/2026-12-04-tahap-1-pilar-stalagmit.md:189` — contoh pembulatan dimensi pecahan.
- `docs/tugas/T-13-audit10-jalur-bobol.md:15` — contoh sintetis untuk kriteria uji penolakan.
- `docs/tugas/T-13-audit10-jalur-bobol.md:16` — contoh sintetis untuk kriteria uji penolakan.

Audit independen: NOT RUN. Pelajaran usulan: ikat izin ke isi baris agar perubahan data pada lokasi yang sama perlu diperiksa kembali.  
Langkah berikutnya: periksa empat puluh izin pada HEAD PR dan putuskan hasil audit — Hermes.

## Laporan audit
## Keputusan Direktur kerja
