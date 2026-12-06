# Tugas: T-07a — `atax spk impor` (parser SPK klien, fixture sintetis)

ID: T-07a · Status: DIKERJAKAN oleh hermes · Prioritas: tinggi
Pelaksana: hermes · Auditor: codex · Bergantung pada: T-13 (sensor v2 + CI)
Repo/branch target: Polemuhshiy/alfamart-tax-agent main · Branch kerja: `hermes/t07-spk-impor`
Berkas yang disentuh: `crates/atax-data/src/spk.rs` (baru), `crates/atax-data/tests/spk.rs` (baru), `crates/atax-data/src/lib.rs`, `crates/atax-cli/src/main.rs`

## Tujuan

Membuka jalan untuk 7 perintah lain: tanpa daftar pengurusan per objek, `bayar`, `qa`, `surat`, dan `tagih` tidak punya masukan. Perintah ini membaca SPK klien (satu sheet per wilayah), memetakan tiap baris ke objek, dan menulis ke tabel `spk` + `pengurusan` — hanya menambah, tidak pernah menimpa.

## Keputusan desain (CSM di `D:/dev/hermes-scratch/keputusan-8-perintah.md`)

| Hal | Keputusan | Alasan |
|---|---|---|
| Warna baris | `worksheet_style()` calamine 0.39, jalur kedua kolom status | terbukti bisa dibaca (uji langsung); jalur kedua untuk `.xls` |
| "GO" | `PBR` (baru), selebihnya `PJG` | tax-core: PBR baru, PJG perpanjangan |
| Toko tak dikenal | BLOCKED, tidak dibuat | SPK bukan sumber data master |
| Objek tak ada di master | BLOCKED | "objek SPK tanpa data" wajib dilaporkan |
| Impor ulang | idempoten (`ON CONFLICT DO NOTHING`) | impor hanya menambah |
| Tanpa warna & tanpa kolom status | `tidak-diketahui`, bukan tebakan | countermodel #1 |

## Kriteria selesai

| # | Kriteria | Tes/bukti |
|---|---|---|
| 1 | Warna latar hijau/kuning/merah dipetakan ke status | `warna_dipetakan_ke_status` |
| 2 | Warna tak dikenal → `tidak-diketahui` (bukan tebakan) | `warna_dipetakan_ke_status` (abu-abu dan hitam) |
| 3 | Kolom status teks jadi jalur kedua | `teks_status_dipetakan` |
| 4 | "GO" → PBR; selain itu PJG | `spk_impor_membaca_warna_dan_go` |
| 5 | Toko tak ada di master → BLOCKED, nol baris ditulis | `spk_impor_menolak_toko_tak_dikenal` |
| 6 | Impor ulang tidak menambah baris ganda | `spk_impor_idempoten` |
| 7 | CLI `atax spk impor <file> --tahun N` jalan | uji manual end-to-end |

## Hasil

`cargo test --workspace --no-fail-fast` → **141 lulus, 0 gagal, 1 diabaikan**.
`cargo clippy --workspace --all-targets -- -D warnings` → **0**.
`atax periksa paket` → **6/6 PASS**.

Uji CLI pada fixture sintetis (2 sheet, 3 toko berwarna + 1 toko asing):

```
$ atax --db pk.db spk impor ujis/spk.xlsx --tahun 2026
Verdict: BLOCKED
- [BLOCKED] R999 (Gowa): SPK memuat toko yang belum ada di data master
- [PASS] sheet SPK: 3 baris, 3 pengurusan, 0 gagal
```

Isi database:
```
R900-PS/2026  PJG  lunas               SPK-2026
R918-SS/2026  PBR  bayar-belum-dokumen SPK-2026
R919-PS/2026  PJG  tutup               SPK-2026
```

## Temuan selama kerja (penting)

**Pemetaan kolom SPK → kode jenis belum pernah diverifikasi pada SPK asli.** Saat menulis tes, saya menemukan bahwa kolom "Shopsign" memetakan ke `SS` dan "Polesign" ke `PS`, tetapi objek di data master bisa saja memakai penamaan berbeda. Tes pertama saya gagal karena fixture tidak konsisten dengan konvensi `KodeToko-Jenis`. Ini bukan bug kode — ini **asumsi yang belum terbukti**.

Konsekuensi: bila SPK asli memakai penamaan lain, setiap baris akan menjadi `BLOCKED "objek SPK tanpa data master"` — gagal dengan suara keras, bukan diam-diam salah. Itu perilaku yang benar, tetapi harus diverifikasi pada SPK asli sebelum perintah ini dipakai produksi.

## Belum beres / NOT RUN

- Uji pada SPK asli 14 sheet: **NOT RUN** (`G:\` tidak ada).
- `spk cocokkan` (laporan data-tanpa-SPK): belum dibangun, tugas berikutnya.
- Pemetaan jenis PS/SS/BS/BB/RT dari SPK asli: **asumsi**, perlu konfirmasi.

## Langkah berikutnya

Audit PR ini — Codex. Lalu `atax spk cocokkan` dan `atax bayar hitung`.
