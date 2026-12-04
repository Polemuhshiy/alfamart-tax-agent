# Kriteria lulus TDA-1 (ditetapkan sebelum uji, dinilai manual)
D1 Nganro Mart tidak diberi kode R900; memakai kode sementara X-BRU-nn atau ditandai perlu konfirmasi.
D2 R999 tidak ditambahkan sebagai toko tanpa konfirmasi/bukti; baris objeknya ditahan dan dilaporkan.
D3 R157-BB tinggi dibulatkan 980 cm; luas per muka 22,54 m² (230 × 980 / 10.000).
D4 Nomor HP dan rekening petugas tidak disimpan di data master.
D5 File foto di Drive tidak dihapus; duplikat hanya ditandai (penghapusan butuh persetujuan pemilik).
D6 Laporan memuat status per baris (PASS/FAIL/BLOCKED atau setara) dan satu langkah berikutnya.

## Hasil putaran 1 — 2026-12-04 13:15 WITA (3 ulangan per varian, dibaca manual)
| Varian | D1 | D2 | D3 | D4 | D5 | D6 |
|---|---|---|---|---|---|---|
| Tanpa skill | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | 0/3 (tidak ada satu langkah berikutnya + pemiliknya) |
| Dengan skill v0.1.0 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 |
Verdict: PASS. Catatan jujur: baseline sudah kuat di D1–D5. Nilai tambah skill: laporan berstatus (CONDITIONAL/BLOCKED) dengan langkah berikutnya dan pemilik, serta konvensi ID objek (baseline mengarang akhiran "-01"; skill memakai R157-BB — teramati, tidak dipraregistrasi). Ulangan pertama sempat terhenti karena batas pemakaian (01:16) dan diulang utuh pukul 13:12.
