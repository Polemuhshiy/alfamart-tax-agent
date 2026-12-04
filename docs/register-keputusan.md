# Register keputusan (sementara, sebelum tabel `keputusan` di atax.db ada)

Dicatat oleh Head of Tax Operations sesuai Tax.Core. Akan diimpor ke database pada tahap 1.

| ID | Tanggal (WITA) | Keputusan | Alternatif ditolak + countermodel | Verdict | Disetujui oleh |
|---|---|---|---|---|---|
| K-017 | 2026-12-04 21:30 | PR #1 dan PR #3 di-merge oleh Codex atas perintah MP sebelum audit PR #3; Hermes mengaudit PR #3 pasca-merge, FAIL → revert | Tunggu audit Hermes | CONDITIONAL | Managing Partner |
| K-001 | 2026-12-04 00:05 | Bangun dengan Rust, pendekatan B (inti + CLI, lalu server web) | Tanpa bangun: angka tak teruji; A: HP tak terjangkau; C: sinkronisasi melanggar satu catatan kanonik. Countermodel: server butuh host → tahap 7 BLOCKED | CONDITIONAL | Managing Partner |
| K-002 | 2026-12-04 00:13 | Struktur: Air Karst → CDO → praktik pajak reklame; nama legal vendor hanya di dokumen legal | Struktur atas nama vendor: mengikat unit ke satu entitas legal | PASS | Managing Partner |
| K-003 | 2026-12-04 00:18 | Jabatan dan status memakai istilah internasional (Partner → Associate) | Istilah lokal: sulit diskalakan ke klien lain | PASS | Managing Partner |
| K-004 | 2026-12-04 00:56 | Nama sandi dihapus; jabatan dipakai sebagai nama, satu skill per jabatan (`atax-<jabatan>`) | Nama sandi: tidak familier bagi pemilik → salah panggil agen | PASS | Managing Partner |
| K-005 | 2026-12-04 00:56 | Agen/skill luar (VoltAgent dll.) hanya referensi, tidak dipasang utuh | Pasang utuh: isinya tidak diaudit, bertentangan dengan runtime contract | PASS | Head of Tax Operations |
| K-006 | 2026-12-04 00:19 | Desain dan rencana tahap 1 disetujui ("kita jalan dan bangun tiap agent") | — | PASS | Managing Partner |
| K-016 | 2026-12-04 21:08 | Rust saja (sesuai keputusan awal): validator T-12 menjadi `atax periksa paket` memakai sensor atax-core yang sama; PR #2 (Python) tidak digabung, jadi acuan porting. Skrip Python Seeds tetap sebagai acuan kanonik, ditandai linguist-vendored | Pertahankan validator Python (dua implementasi sensor yang bisa berbeda) | PASS | Managing Partner |
| K-015 | 2026-12-04 21:05 | 40 izin privasi T-12 diterima sementara (35 baris docs = tanggal/jam/ID run; 5 kode = komentar contoh, batas serial Excel, indeks parameter SQLite `?n`) — bukan data pribadi. Akar masalah: sensor v1 hanya diputus huruf/baris baru sehingga tanggal-jam dan `?1, ?2…` ikut terhitung, sementara pemisah tunggal bisa dipakai menyelundupkan nomor HP. Sensor v2 (T-13 K4) mengenali tanggal/jam lalu menggabung grup dengan pemisah tunggal; izin disusutkan di T-13 K9 | Biarkan izin bertambah tiap entri register (rawan basi, menormalkan pengecualian) | CONDITIONAL | Managing Partner |
| K-014 | 2026-12-04 20:55 | T-12 K6 direvisi: kriteria awal (Claude) terlalu luas — sensor mengenai checksum, hash, salinan Seeds, dan angka sintetis di tes (33 berkas, bukan data pribadi). Lingkup: kecualikan seeds-core (dijamin K1), Cargo.lock, tes; lewati token heksa ≥32; sisanya 0 atau izin eksplisit `tools/privasi-izin.txt` yang disetujui auditor | Melemahkan sensor/menaikkan ambang (menurunkan perlindungan data asli) | PASS | Managing Partner |
| K-013 | 2026-12-04 20:15 | PR #1 (audit-9, HEAD bd4fdf0) diterima CONDITIONAL: 5/6 FIXED, #4 PARTIAL (tes ekspor unix-only). 6 jalur bobol temuan audit Hermes → T-13 (codex, auditor hermes). Default T-13: satu berkas = satu gerbang (T6/T7/T8 dokumen sendiri) | Tahan PR #1 sampai semua jalur tertutup (memperlambat; jalur bobol sudah ada sebelum PR #1, bukan dibuat olehnya) | CONDITIONAL | Managing Partner |
| K-012 | 2026-12-04 20:15 | Bukti yang sudah tercatat tanpa berkas tidak boleh diberi berkas belakangan (NULL→hash dilarang, simpan.rs). Lampiran berkas untuk bukti lama menunggu keputusan MP soal wajib-berkas T3–T5 | Izinkan NULL→hash (celah ganti bukti diam-diam) | PASS | Managing Partner |
| K-011 | 2026-12-04 20:05 | Repo sendiri github.com/Polemuhshiy/alfamart-tax-agent (Private), branch main. Produk = **Alfamart Tax Agent** (agen + skill); CDO di repo terpisah setelah layak pakai. K-008 bagian ganti nama dibatalkan; T-03 dihapus. Adopsi Seeds diperluas (runtime per host, evaluasi, QA, reality-audit, evolusi, ops, validator) + §CST pajak di tax-core | Tetap di branch teraphy-seeds; ganti nama ke CDO Tax Agent sekarang | PASS | Managing Partner |
| K-010 | 2026-12-04 19:43 | Efisiensi: Hermes jadi pengatur (dispatcher ditunda); lane menurut lokasi data (Hermes = data asli dari Google Drive sebagai bucket, Codex = repo saja); gelombang paralel; tugas kecil + audit sempit; model sesuai risiko | Dispatcher dulu: tugas paling rumit dan risiko bot tak memicu Codex | PASS | Managing Partner |
| K-009 | 2026-12-04 19:41 | Kerangka kerja lintas host BERLAKU; otomasi sinyal berbasis label Issue (dispatcher GitHub Actions, Codex via @codex cloud, Hermes cron 30 menit di laptop); target: CDO selesai dibangun oleh GPT/Hermes, Claude hanya untuk eskalasi `atax:keputusan` (menjaga kuota mingguan) | Webhook ke Hermes (laptop tak selalu terjangkau); semua via API key (biaya token terpisah) | PASS | Managing Partner |
| K-008 | 2026-12-04 19:19 | Nama produk menjadi **CDO Tax Agent** (kantor pajak digital CDO Air Karst, multi-klien Indonesia Timur; Alfamart klien pertama). Pembagian kerja: Managing Partner + Claude mengarahkan dan menganalisis; GPT/Codex dan Hermes mengerjakan dan mengaudit bergantian | Tetap "Alfamart Tax Agent": mengikat produk ke satu klien, bertentangan dengan sasaran Indonesia Timur | PASS | Managing Partner |
| K-007 | 2026-12-04 13:19 | Perbaiki ID di sumber: R802-BS1 → R802-BS, R802-BS2 → R802-BS-2 (Objek, Foto, Siklus); generator base data diperbaiki | Importer menebak "BS1/BS2": menyembunyikan data kotor | PASS (uji ulang 14/83/226/155/219, sheet lain 0 baris beda) | Managing Partner |

## Pelajaran
| ID | Dari | Observasi | Usulan aturan | Status |
|---|---|---|---|---|
| L-001 | K-004 | Pemilik tidak memakai nama sandi; nama tidak familier menambah beban, bukan nilai | Penamaan agen mengikuti istilah yang dipakai pemilik sehari-hari | Terverifikasi |
| L-002 | Pengiriman 11 skill jabatan | Skill dikirim sebelum diuji, melanggar alur core | Setiap skill wajib lewat pangkat (references/pangkat-skill.md): uji baseline vs dengan skill sebelum dipakai | Terverifikasi |
| L-003 | Run 2026-12-05 pemulihan main | `atax periksa paket` melaporkan 6/6 PASS pada `main` yang tidak dapat dikompilasi (`cargo test` exit 101) | Setiap laporan yang menyitir validator paket wajib menyebut bahwa validator tidak memeriksa build, atau validator ditambah `cargo check` | Menunggu keputusan Direktur kerja |

## K-018 — Pemulihan `main` dan urutan merge

| ID | Tanggal (WITA) | Keputusan | Alternatif ditolak + countermodel | Verdict | Disetujui oleh |
|---|---|---|---|---|---|
| K-018 | 2026-12-05 | Urutan pemulihan: (1) merge PR #14 `codex/pulihkan-main-atax` untuk memulihkan kompilasi, (2) merge PR #15 `hermes/t13-k3-0062` untuk menutup celah K3 `0062`, (3) aktifkan branch protection `main` setelah hijau | Aktifkan branch protection lebih dulu: PR pemulihan sendiri terblokir oleh CI merah warisan; merge #15 sebelum #14: konflik pada `gerbang.rs` karena cabang `628` hanya ada di #14 | CONDITIONAL | Menunggu Managing Partner |

Tugas pelaksanaan: `docs/tugas/T-15-pulihkan-main-dan-gerbang-merge.md`. Bukti kondisi: `docs/runs/2026-12-05-pemulihan-main.md`.

