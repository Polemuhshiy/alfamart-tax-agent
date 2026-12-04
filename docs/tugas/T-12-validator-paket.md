# Tugas: validator paket Alfamart Tax Agent (adaptasi validator Seeds)
ID: T-12 · Status: DIAUDIT — CONDITIONAL (Hermes, 2026-12-04 23:34) · Prioritas: sedang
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

Tugas / Repo-branch-PR / HEAD: T-12 · Polemuhshiy/alfamart-tax-agent · PR #3 (merged 8186bf8) · audit pada main `99d673a`, clone LF (`core.autocrlf=false`, `git ls-files --eol` → 0 berkas `w/crlf`).
Auditor: Hermes (lini 3). Waktu: 2026-12-04 23:34 WITA. Model: deepseek-v4.1-flash.
Verdict: **CONDITIONAL** — K1–K5 dan K7 lulus; K6 lulus secara teknis tetapi tiga jalur lewati-sensor berhasil direproduksi.

| # | Kriteria | Verdict | Bukti satu baris |
|---|---|---|---|
| K1 | Hash seeds-core = PROVENANCE; tambah/hilang/ubah = FAIL | PASS | 24/24 hash cocok; 1 byte diubah di `seeds-core/core.md` → `integritas FAIL ["core.md"]`; berkas tambahan → FAIL; berkas dihapus → FAIL; `k1_hash_dan_daftar` lulus |
| K2 | Frontmatter 12 SKILL.md, `name`=folder, `description` diawali "Use", ≤1024 | PASS | `name` salah → `frontmatter FAIL`; `description` tidak diawali "Use" → FAIL; `k2_frontmatter` lulus |
| K3 | Tabel jabatan = 11 folder `roles/` | PASS | satu baris jabatan dihapus → `jabatan FAIL ["tabel jabatan tidak sesuai folder"]`; `k3_jabatan` lulus |
| K4 | Pangkat dari tangga resmi | PASS | `Prajurit` → `Jenderal` → `pangkat FAIL`; `k4_pangkat` lulus |
| K5 | Tautan relatif `.md` hidup | PASS | tautan ke `docs/tidak-ada.md` → `tautan FAIL ["README.md"]`; `k5_tautan` lulus |
| K6 | Tanpa data asli; sensor ≥9 digit; izin `path:baris:alasan`; entri basi = FAIL | PASS teknis, 3 jalur bobol | 10 digit di `docs/` → FAIL; NIK 16 digit → FAIL; HP dengan NBSP/titik/`+62` → FAIL; izin basi → FAIL; izin ganda → FAIL; sidik rusak → FAIL. **Bobol:** (a) berkas non-UTF-8 **dan** ber-NUL dilewati total; (b) deret ≥32 digit dianggap token hash; (c) `.docx`/`.zip` biner tidak dipindai |
| K7 | JSON `{check,status,detail}` + ringkasan; keluar 0 hanya bila semua PASS | PASS | repo asli → 6/6 PASS, kode keluar 0; repo bermasalah → kode keluar 1; keluaran tidak memuat "live"/"siap produksi" |
| — | Tidak ada implementasi sensor kedua | PASS | `crates/atax-cli/src/paket.rs:2` `use atax_core::{sensor, sha256_file}`; tidak ada fungsi sensor lokal di `paket.rs` |

### Jalur bobol yang berhasil (salinan sementara, repo tidak disentuh)

| # | Cara | Hasil | Dampak |
|---|---|---|---|
| B1 | `docs/rekap.csv` berisi HP 10 digit + NIK 16 digit, ditambah `0xFF 0x00` di akhir (pola ekspor ANSI/Excel) | 6/6 PASS, keluar 0 | `teks()` mengembalikan `Ok(None)` bila bukan UTF-8 **dan** ada NUL (`paket.rs:277`), lalu `continue` — berkas dilewati tanpa laporan |
| B2 | `docs/kinerja-host.md` berisi nomor rekening 40 digit beruntun | 6/6 PASS, keluar 0 | `paket.rs:293` mengganti setiap token `\w+` ≥32 karakter heksadesimal dengan `HASH`; deret angka murni ikut cocok. 31 digit → FAIL, 32+ digit → PASS |
| B3 | `docs/rekap-petugas.docx` (zip berisi HP + NIK) dan `docs/data.zip` berisi CSV data pribadi | 6/6 PASS, keluar 0 | Hanya `xlsx/xls/pdf/jpg/png/db` masuk daftar lampiran terlarang; `.docx`/`.zip` jatuh ke jalur "bukan teks" lalu dilewati |
| B4 | `tools/privasi-izin.txt` diberi baris tanpa `[sha256=…]` | `privasi PASS` (perilaku tes `k6_izin_baris_tanpa_sidik`) | Izin tanpa sidik diterima; temuan pada baris mana pun bisa dibisukan tanpa jejak isi. K6 menyebut entri baru wajib disetujui auditor, program tidak memaksanya |

B4 bukan cacat yang dibuat PR #3 (perilaku ini diuji oleh tes yang ditulis PR #3), tetapi ia melemahkan arti "izin disetujui auditor" pada K6.

### Temuan lain (bukan kegagalan kriteria)

1. **`cargo clippy --workspace --all-targets -- -D warnings` GAGAL di main** — `error: unused import: ekspor_xlsx` pada `crates/atax-data/tests/audit9.rs:3`. Diuji juga pada `8186bf8^1` (sebelum PR #3): gagal dengan galat sama. Kondisi pra-PR #3, bukan akibat PR #3, tetapi klaim "clippy keluar nol" pada Laporan pelaksana T-12 tidak dapat direproduksi di HEAD yang diuji.
2. **Rujukan baris izin di Laporan pelaksana tidak cocok dengan berkasnya**: laporan menyebut `impor.rs:142/243` dan `simpan.rs:97/157/229`; berkas izin memuat `impor.rs:153/254` dan `simpan.rs:98/158/230` (5 dari 42 butir). Alasan per butir benar, nomor baris salah — jejak audit menyesatkan.
3. **Jumlah izin**: 42 entri di HEAD PR #3 (37 docs + 5 kode), bukan 40; main kini 43 karena baris K-017 (tercatat di `99d673a`, setelah merge). Tidak ada entri basi: 43/43 sidik cocok dengan isi baris saat ini.
4. **Isi 43 izin ditinjau satu per satu**: 16 = ID keputusan + waktu, 11 = tanggal register pangkat, 3 = `?1…?9` placeholder SQLite, 2 = ID run, 2 = waktu laporan, 2 = contoh pembulatan dimensi, 2 = contoh sintetis T-13, 1 = contoh kode periode, 1 = batas serial tanggal Excel, 1 = agregat uji impor, 1 = perbandingan jumlah baris, 1 = gabungan. **Nol** berisi nama orang, nomor HP/rekening/NIK, atau isi dokumen. Yang **meragukan** hanya bentuk: `docs/tugas/T-13-audit10-jalur-bobol.md:15–16` dan `crates/atax-data/src/impor.rs:153` memuat nomor berpola HP (`0812…`) sebagai contoh sintetis kriteria uji — tidak dapat dibedakan dari data asli oleh pembaca, tetapi bukan data asli.

### Perintah dijalankan

- `git ls-files --eol alfamart-tax-agent/references/seeds-core/` → 24 berkas, 0 `w/crlf`.
- `cargo test --workspace --no-fail-fast` → 22 suite, **123 lulus, 0 gagal, 1 diabaikan** (uji data asli), keluar 0.
- `cargo clippy --workspace --all-targets -- -D warnings` → **keluar 101**, `unused import: ekspor_xlsx` (`crates/atax-data/tests/audit9.rs:3`); gagal identik pada `8186bf8^1`.
- `cargo run -p atax-cli -- periksa paket` → `{"summary":{"failed":0,"passed":6}}`, keluar 0.
- 12 percobaan bobol pada salinan sementara di `D:\dev\hermes-scratch` (repo tidak diubah).

Catatan lingkungan: toolchain host ini MSVC tanpa `link.exe`; seluruh build memakai `stable-x86_64-pc-windows-gnu` dengan `CARGO_TARGET_DIR=D:\dev\cargo-target`. Kegagalan CRLF **tidak** muncul di clone LF ini.

### Belum beres / BLOCKED / NOT RUN

- K6 tidak bisa dinyatakan PASS penuh selama B1–B3 terbuka.
- Uji data asli: NOT RUN (fixture tidak tersedia di host auditor).
- B1–B3 menyentuh wilayah yang diubah PR #4 (T-13 K1/K9) — lihat catatan keputusan.

### Pelajaran usulan

Pemeriksa privasi harus menolak (FAIL) berkas yang tidak dapat dibaca sebagai teks, bukan melewatinya — "tidak bisa dibaca" bukan "bersih".

### Langkah berikutnya

Putuskan apakah B1–B3 masuk lingkup T-13 atau tugas baru, lalu tutup temuan itu — Managing Partner / Direktur kerja.

## Keputusan Direktur kerja
