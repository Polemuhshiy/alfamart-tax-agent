# Tugas: tutup jalur bobol bukti/privasi (temuan audit Hermes atas PR #1, HEAD bd4fdf0)
ID: T-13 · Status: DIKERJAKAN oleh codex · Prioritas: tinggi
Pelaksana: codex · Auditor: hermes · Bergantung pada: T-02 (PR #1) dan T-12 (PR #2) digabung
Repo/branch target: Polemuhshiy/alfamart-tax-agent main · Branch kerja: codex/t13-jalur-bobol
Berkas yang disentuh: crates/atax-data/src/{impor,simpan,ekspor}.rs, crates/atax-core/src/{gerbang,sensor,tipe}.rs, tests, .github/workflows/ci.yml

## Tujuan
Menutup 6 jalur bobol yang ditemukan auditor + membuat bukti lintas platform. Setiap kriteria: tes gagal dulu (reproduksi auditor), baru perbaikan. Tes lama tidak boleh dilemahkan.

## Kriteria selesai
| # | Kriteria (dapat diuji) | Tes/bukti yang wajib ada |
|---|---|---|
| 1 | Berkas bukti T6+ diperiksa struktur, bukan hanya 4 byte: PDF wajib punya `%%EOF` di 1 KB terakhir dan minimal satu `obj`/`xref` atau `startxref`; JPG/PNG wajib dapat didekode headernya (lebar×tinggi > 0) | reproduksi auditor (`%PDF-1.4` + teks + nol) → TanpaBerkas/FAIL; PDF/JPG/PNG sah kecil di fixtures → lulus |
| 2 | Satu sha256 hanya boleh menjadi berkas untuk SATU gerbang per objek (T6, T7, T8 butuh dokumen sendiri) — default K-013, bisa diubah MP | tes: berkas sama untuk T6 lalu T7 → ditolak, gerbang tetap T6 |
| 3 | Nomor bukti berpola nomor telepon ditolak: `^(\+?62|0)8\d{7,12}$` setelah karakter pemisah dibuang. Kode billing panjang (15–18 digit, tidak diawali 08/628) tetap sah | tes: 081234567890 dan +6281234567890 → ditolak; kode billing 18 digit → diterima |
| 4 | (K-018) Sensor v2: tanggal/jam/run ID dikenali dulu; grup digit bergabung dengan tepat satu pemisah `{spasi, ., -, _, huruf ASCII, koma}`; `', '` (dua karakter) memutus; `/` hanya bila kedua grup ≥3 digit; ≥9 digit disensor. Nominal `Rp` + opsional spasi + `\d{1,3}([.,]\d{3})+(,\d{2})?` utuh. Risiko sisa: HP berpola uang berawalan Rp. | `0812,3456,7890` → disensor; `Rp 1.250.000.000` dan `Rp1,250,000,000` → utuh; `?1, ?2, ?3` → utuh; semua contoh K-015 tetap lulus |
| 5 | (K-018) Impor: objek Batal/Tertahan tetap membawa gerbang hasil impor bila bukti memenuhi syarat yang sama; log mencatat `dari=T0`, `sumber=impor` untuk objek baru, dan status samping mencegah kenaikan berikutnya | tes: Batal/Tertahan dengan gerbang dan bukti sah mempertahankan gerbang + log T0/impor; percobaan naik berikutnya diblokir |
| 6 | Alasan CONDITIONAL/N/A wajib memuat ≥3 huruf atau angka setelah tanda baca dibuang | tes: `CONDITIONAL::`, `N/A: .`, `N/A: --` → keluar 1, register kosong |
| 7 | Tes ekspor tidak hanya `#[cfg(unix)]`: bagian non-symlink (tujuan sudah ada, dua proses) jalan di semua OS; bagian symlink tetap unix-only dengan alasan di komentar | `cargo test` di Windows menjalankan tes ekspor non-symlink |
| 8 | CI GitHub Actions: `cargo test --workspace --no-fail-fast` + `cargo clippy --workspace --all-targets -- -D warnings` di ubuntu-latest dan windows-latest pada setiap PR | link run CI hijau pada HEAD akhir |

| 9 | Setelah sensor v2: `tools/privasi-izin.txt` (T-12) disusutkan — entri yang tidak lagi terdeteksi dihapus, validator keluar 0; sebutkan jumlah izin sebelum→sesudah | `atax periksa paket` keluar 0; daftar entri yang tersisa beserta alasan |
| 10 | Token dianggap hash hanya bila heksadesimal ≥32 karakter dan memiliki huruf a–f; deret ≥32 digit murni tetap diperiksa sensor | reproduksi B2: deret digit murni → FAIL |
| 11 | Teks non-UTF-8 atau mengandung NUL di luar `tests/fixtures/` → FAIL, bukan dilewati | reproduksi B1 → FAIL |
| 12 | Ekstensi terlarang di luar fixture mencakup `.docx .doc .xlsm .pptx .csv .zip .rar .7z` | reproduksi B3 → FAIL |

## Laporan pelaksana

Branch: `codex/t13-jalur-bobol` · HEAD implementasi: `581484fb1a0106fc19a487774eb69dfe8ee84cc6` · WITA 2026-12-05

Aturan bukti baru: setiap PASS harus memiliki nama tes, reproduksi gagal pada checkout main/basis, hasil lulus di branch, dan berkas:baris yang berubah. Eksekusi checkout main/basis tidak dapat dijalankan pada lingkungan Codex ini (tidak ada runtime lokal); karena itu kriteria di bawah yang belum memiliki bukti (b) ditandai NOT RUN, bukan PASS. Reproduksi Hermes pada HEAD basis `66b2dde` dicantumkan sebagai referensi audit, bukan pengganti eksekusi lokal.

| Kriteria | Verdict | Bukti |
|---|---|---|
| K1 | NOT RUN | Tes `k1_pdf_palsu_ditolak`; Hermes mereproduksi gagal pada basis. Branch memperbaiki `crates/atax-data/src/impor.rs:158-210` (EOF/obj-xref-startxref + header PNG/JPEG). Bukti gagal-main/lulus-branch belum dapat dijalankan lokal. |
| K2 | NOT RUN | Tes `k2_sha256_hanya_satu_gerbang`; branch mengubah `crates/atax-data/src/simpan.rs:47-66`. Bukti (b) belum dapat dijalankan lokal. |
| K3 | NOT RUN | Tes `k3_nomor_bukti_tidak_menerima_nomor_hp`; branch mengubah `crates/atax-core/src/gerbang.rs:132-148`. Bukti (b) belum dapat dijalankan lokal. |
| K4 | NOT RUN | Tes sensor K-018 lama tetap ada; tidak ada bukti baseline baru yang dijalankan pada tugas ini. |
| K5 | NOT RUN | Tes impor/status lama tetap ada; tidak ada bukti baseline baru yang dijalankan pada tugas ini. |
| K6 | NOT RUN | Tes `k6_alasan_kosong_ditolak`; branch mengubah `crates/atax-core/src/tipe.rs:101-110`. Bukti (b) belum dapat dijalankan lokal. |
| K7 | NOT RUN | Tes ekspor lama ada; baseline baru belum dijalankan pada tugas ini. |
| K8 | NOT RUN | Workflow matrix ditambah langkah validator; run baru menunggu selesai. |
| K9 | NOT RUN | Validator dan daftar izin tidak diubah pada perbaikan ini; hitungan sebelumnya 43→12 perlu diverifikasi ulang pada HEAD akhir. |
| K10 | NOT RUN | Tes `k10_deret_digit_murni_tidak_dianggap_hash`; branch mengubah `crates/atax-cli/src/paket.rs:312`. Bukti (b) belum dapat dijalankan lokal. |
| K11 | NOT RUN | Tes `k11_teks_non_utf8_di_luar_fixture_ditolak`; branch mengubah `crates/atax-cli/src/paket.rs:275-283`. Bukti (b) belum dapat dijalankan lokal. |
| K12 | NOT RUN | Tes `k12_ekstensi_dokumen_terlarang_ditolak`; branch mengubah `crates/atax-cli/src/paket.rs:291-299`. Bukti (b) belum dapat dijalankan lokal. |

Perintah yang diminta:
- `cargo test --workspace --no-fail-fast` → menunggu hasil CI pada HEAD.
- `cargo clippy --workspace --all-targets -- -D warnings` → menunggu hasil CI pada HEAD.
- `atax periksa paket --root .` → langkah CI ditambahkan untuk ubuntu/windows; hasil menunggu.
- `git diff --stat main...HEAD` → tidak dapat dijalankan karena tidak ada runtime lokal; compare API akan diverifikasi sebelum audit ulang.

Belum beres / BLOCKED / NOT RUN: bukti baseline main untuk (b) dan eksekusi lokal terblokir oleh lingkungan; hasil CI HEAD belum selesai.

Langkah berikutnya: Hermes jalankan ulang reproduksi pada HEAD ini dan lengkapi bukti baseline-main/lulus-branch – pemilik Hermes.


## Laporan audit
## Keputusan Direktur kerja
