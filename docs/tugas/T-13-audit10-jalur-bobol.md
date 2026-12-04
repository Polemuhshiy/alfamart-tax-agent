# Tugas: tutup jalur bobol bukti/privasi (temuan audit Hermes atas PR #1, HEAD bd4fdf0)
ID: T-13 · Status: TERBUKA · Prioritas: tinggi
Pelaksana: codex · Auditor: hermes · Bergantung pada: T-02 (PR #1) digabung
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
| 4 | Sensor menghitung deret digit yang diselingi SATU karakter non-digit (huruf, spasi, titik, strip) sebagai satu deret; ≥9 digit → disensor. Kode toko/objek/SPK seperti `R802-BS-2/2024-2025`, `T8AB-PS`, nomor surat `974/123/Bapenda/2026` TIDAK disensor | tes: `0812x3456x7890`, `0812 3456 7890`, `0812.3456.7890` → disensor; daftar kode baku contoh → utuh |
| 5 | Impor: objek berstatus Batal/Tertahan tidak mendapat gerbang di atas T0 (baris → BLOCKED dengan alasan); log gerbang hasil impor mencatat `sumber=impor` dan `dari` = gerbang sebelumnya yang sah (T0 untuk objek baru), bukan NULL | tes: baris Batal dengan gerbang T5 → BLOCKED, nol log; objek baru T5 → log dari=T0 sumber=impor |
| 6 | Alasan CONDITIONAL/N/A wajib memuat ≥3 huruf atau angka setelah tanda baca dibuang | tes: `CONDITIONAL::`, `N/A: .`, `N/A: --` → keluar 1, register kosong |
| 7 | Tes ekspor tidak hanya `#[cfg(unix)]`: bagian non-symlink (tujuan sudah ada, dua proses) jalan di semua OS; bagian symlink tetap unix-only dengan alasan di komentar | `cargo test` di Windows menjalankan tes ekspor non-symlink |
| 8 | CI GitHub Actions: `cargo test --workspace --no-fail-fast` + `cargo clippy --workspace --all-targets -- -D warnings` di ubuntu-latest dan windows-latest pada setiap PR | link run CI hijau pada HEAD akhir |

## Laporan pelaksana
## Laporan audit
## Keputusan Direktur kerja
