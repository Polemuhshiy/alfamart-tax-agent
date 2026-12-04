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
| 10 | Pengecualian token hash berlaku untuk heksadesimal minimal 32 karakter dengan setidaknya satu huruf a–f | Deret digit murni tetap diperiksa oleh sensor |
| 11 | Teks non-UTF-8 atau mengandung NUL di luar fixture harus gagal validasi | Tes privasi untuk berkas teks non-UTF-8 dengan NUL |
| 12 | Ekstensi dokumen dan arsip yang dilarang tetap ditolak di luar fixture, termasuk DOCX dan CSV | Tes privasi untuk ekstensi terlarang |

## Laporan pelaksana

Kandidat integrasi ada di PR #14. Bukti tiap eksekusi, SHA, dan hasil CI dicatat di komentar PR. Rujukan hasil audit sebelumnya tetap ada di PR #4 dan PR #9.

| Kriteria | Status pada putaran audit ulang | Bukti |
|---|---|---|
| K1 | Cakupan fixture terbatas | Fixture PDF membuktikan pemeriksaan penanda struktur minimum. Kemampuan membuka PDF sebagai dokumen tidak diuji oleh fixture tersebut. |
| K2 | CONDITIONAL | `k2_sha256_hanya_satu_gerbang_dengan_persetujuan` membuktikan penolakan SHA pada T7 dan gerbang tetap T6. Guard di `crates/atax-data/src/simpan.rs:74` juga menolak sejumlah penggunaan ulang lintas objek. Cakupan lintas objek menunggu keputusan Managing Partner. |
| K3 | Audit ulang | `k3_nomor_hp_awalan_62_tanpa_plus_ditolak` menguji langsung `nomor_bukti_sah` di `crates/atax-core/src/gerbang.rs:133`. |
| K5 | Audit ulang | `k5_impor_status_samping_mempertahankan_gerbang_berbukti` menguji Batal dan Tertahan, log impor T0 ke T4, nomor nota, serta penolakan naik ke T5. Penulisan log ada di `crates/atax-data/src/impor.rs:776`. |
| K4, K6–K12 | Bukti audit sebelumnya dan pengujian ulang kandidat | Lihat hasil per kriteria di PR #4 dan PR #9, lalu matrix pada HEAD terbaru di PR #14. |

Langkah berikutnya: Hermes mengaudit ulang HEAD terbaru di PR #14. Managing Partner memutuskan cakupan penggunaan ulang SHA lintas objek dan persetujuan merge.

## Laporan audit
## Keputusan Direktur kerja



Riwayat laporan perbaikan dan batas bukti putaran awal tercatat pada PR #4. Laporan auditor berada pada PR #9 dan komentar audit PR #14.
