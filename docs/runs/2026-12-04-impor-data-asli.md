# Run RUN-20261204-131801-7178 — impor base data asli (Tax Data Analyst)

Waktu: 2026-12-04 13:18 WITA · Input: `Base Data Pajak Reklame Alfamart 2026.xlsx` · Kode: tahap 1 Task 5

| Cek | Diharapkan | Teramati | Verdict |
|---|---|---|---|
| Wilayah | 14 | 14 | PASS |
| Toko | 83 | 83 | PASS |
| Objek | 226 | 224 | FAIL |
| Foto | 155 | 154 | FAIL |
| Siklus | 219 | 217 | FAIL |

Penyebab tunggal: base data memakai ID `R802-BS1` dan `R802-BS2`, melanggar konvensi `KodeToko-Jenis[-urut]` (seharusnya `R802-BS` dan `R802-BS-2`). Importer menolak ID itu (benar menurut aturan), sehingga 2 objek, 1 foto dan 2 siklus ikut tertolak. Target tidak diubah.

Usulan K-007 (menunggu persetujuan Managing Partner): perbaiki di sumber — `R802-BS1` → `R802-BS`, `R802-BS2` → `R802-BS-2` pada sheet Objek, Foto dan Siklus; nama file foto tetap. Alternatif ditolak: importer menebak arti "BS1/BS2" (menyembunyikan data kotor).
Langkah berikutnya: keputusan K-007 — Managing Partner.

## Ulang setelah K-007 — RUN-20261204-132013-b767, 13:20 WITA
Disetujui Managing Partner 13:19. Base data dibangun ulang dari generator yang sudah diperbaiki; salinan lama disimpan (`base-data-sebelum-K007.xlsx`). Perbandingan seluruh sheet: 0 baris beda selain ID R802.
Wilayah 14 · Toko 83 · Objek 226 · Foto 155 · Siklus 219 — semua PASS. Verdict: PASS.
