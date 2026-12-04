# Tugas: validator paket Alfamart Tax Agent (adaptasi validator Seeds)
ID: T-12 · Status: MENUNGGU AUDIT — Hermes (K-016: Rust) · Prioritas: sedang
Pelaksana: codex · Auditor: hermes · Bergantung pada: -
Repo/branch target: Polemuhshiy/alfamart-tax-agent main · Branch kerja: codex/t12-rust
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

Tugas T-12 Rust · codex/t12-rust → main · [PR #3](https://github.com/Polemuhshiy/alfamart-tax-agent/pull/3). HEAD implementasi yang diuji: `71cf9bd9c7ab5fbf54ae03fb6c9654f9f5669eed`.  
Verdict pelaksana: CONDITIONAL. Pemeriksaan teknis lulus; izin baris menunggu audit Hermes.

| Kriteria | Hasil | Bukti |
|---|---|---|
| K1 | PASS | k1_hash_dan_daftar: mutasi satu byte, berkas hilang dan tambahan ditolak. |
| K2 | PASS | k2_frontmatter: metadata rusak ditolak. |
| K3 | PASS | k3_jabatan: penghapusan baris jabatan ditolak. |
| K4 | PASS | k4_pangkat: pangkat asing ditolak. |
| K5 | PASS | k5_tautan: tautan relatif mati ditolak. |
| K6 | PASS teknis | k6_sensor, k6_hash, k6_izin, k6_izin_baris_tanpa_sidik, k6_lingkup_k014, k6_lampiran. Validator memakai sensor dari atax-core. Izin basi atau sidik berbeda menghasilkan FAIL. |
| K7 | PASS | k7_bersih dan k7_repo memanggil biner atax, memeriksa JSON, kode keluar dan ketiadaan efek samping database. |

Perintah dijalankan:
- `cargo test -p atax-cli --test paket` sebelum implementasi: sebelas gagal, nol lulus (subperintah belum tersedia).
- `cargo test --workspace --no-fail-fast`: 116 lulus, nol gagal; termasuk tiga belas tes integrasi validator.
- `cargo clippy --workspace --all-targets -- -D warnings`: keluar nol.
- `atax periksa paket` dari akar repo: keluar nol, enam pemeriksaan PASS.

Register mendapat baris K-016 untuk ID keputusan dan waktu WITA. Sidik baris contoh sintetis K4 di T-13 diperbarui setelah peninjauan. Seluruh izin yang diusulkan untuk branch Rust:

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
- `docs/register-keputusan.md:20` — ID keputusan dan waktu WITA.
- `docs/register-keputusan.md:21` — ID keputusan dan waktu WITA.
- `docs/register-keputusan.md:22` — ID keputusan dan waktu WITA; jumlah agregat uji impor.
- `docs/runs/2026-12-04-impor-data-asli.md:1` — ID run bertanggal.
- `docs/runs/2026-12-04-impor-data-asli.md:3` — waktu WITA laporan.
- `docs/runs/2026-12-04-impor-data-asli.md:18` — ID run bertanggal.
- `docs/runs/2026-12-04-tahap-1.md:3` — waktu WITA laporan.
- `docs/runs/2026-12-04-tahap-1.md:9` — perbandingan jumlah baris per tabel.
- `docs/superpowers/plans/2026-12-04-tahap-1-pilar-stalagmit.md:15` — contoh pembulatan dimensi pecahan.
- `docs/superpowers/plans/2026-12-04-tahap-1-pilar-stalagmit.md:189` — contoh pembulatan dimensi pecahan.
- `docs/tugas/T-13-audit10-jalur-bobol.md:15` — contoh sintetis untuk kriteria uji penolakan.
- `docs/tugas/T-13-audit10-jalur-bobol.md:16` — contoh sintetis untuk kriteria uji penolakan.

Audit independen: NOT RUN.  
Pelajaran usulan: uji validator lewat biner yang dipakai pengguna agar perubahan CLI, kode keluar dan format keluaran ikut teruji.  
Langkah berikutnya: audit HEAD PR dan keputusan izin K6 — Hermes.

## Laporan audit
## Keputusan Direktur kerja
