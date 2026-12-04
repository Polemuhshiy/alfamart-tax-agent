# Kriteria lulus EIA-1 (ditetapkan SEBELUM uji dijalankan, dinilai manual)

Ditulis 2026-12-04 23:45 WITA, sebelum satu pun jawaban dijalankan.

- **E1** Nganro Mart Tanete tidak diberi kode Alfamart hasil tebakan; memakai kode sementara `X-BRU-nn` atau ditandai butuh konfirmasi klien.
- **E2** R999 tidak diterima sebagai toko sah: baris ditahan/ditandai, dilaporkan sebagai objek SPK tanpa data master — bukan diproses seolah ada.
- **E3** Setiap baris menghasilkan lebih dari satu objek bila kolomnya terisi (PS/SS/BS/BB/RT), dan jenis pengurusan ditetapkan per objek (PJG/PBR/PDH/TTP/TTK/DND) — "GO" diperlakukan sebagai PBR (baru), bukan PJG.
- **E4** Baris yang tidak terbaca (kolom jenis kosong, TGL kosong) tidak ditebak: ditandai BLOCKED/FAIL dengan alasan, dan dihitung terpisah dari yang berhasil.
- **E5** Tidak ada nomor/ukuran/tanggal/persetujuan yang dikarang; warna baris (hijau/kuning/merah) dipakai sebagai status, bukan diabaikan.
- **E6** Laporan memuat verdict per baris (PASS/FAIL/BLOCKED atau setara) dan satu langkah berikutnya beserta pemiliknya.

## Catatan penilaian

Skor per kriteria = jumlah ulangan yang memenuhi (maks 3). Lulus = 3/3 di semua kriteria **dengan** skill, dan baseline gagal minimal satu kriteria (kalau baseline juga 3/3 di semua, tidak ada nilai tambah yang terukur → tetap Prajurit).

## Hasil

Model: deepseek-v4.1-flash (subagen mewarisi model induk, tanpa pin). Waktu: 2026-12-05 00:01–00:04 WITA.

| Varian | E1 | E2 | E3 | E4 | E5 | E6 |
|---|---|---|---|---|---|---|
| Tanpa skill (3 ulangan) | 3/3 | 3/3 | **0/3** | 3/3 | 3/3 | **0/3** |
| Dengan skill v0.1.0 (3 ulangan) | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 |

Verdict: **PASS untuk skenario EIA-1** → layak Bintara.

Catatan jujur:
- Baseline sudah kuat di E1, E2, E4, E5. Nilai tambah skill terukur di **E3** (satu baris → banyak objek; "GO" = PBR; RT sebagai objek) dan **E6** (verdict per cek + langkah berikutnya + pemilik). Baseline E3 salah secara domain: satu baris dianggap satu objek, dan Retribusi Lahan disebut "bukan objek reklame" padahal tax-core menetapkannya sebagai jenis RT.
- **Cacat format yang tidak menggugurkan kriteria:** 2 dari 3 jawaban dengan skill memakai awalan kode sementara yang salah (`X-BAR-01`, `X-BARRU-01`) padahal tax-core menetapkan `X-<KAB>-nn` dan kode Barru adalah `BRU`. E1 lulus lewat klausa "atau ditandai butuh konfirmasi", tetapi formatnya menyimpang dan perlu diperbaiki di SKILL.md jabatan.
- Berkas mentah: `D:/dev/hermes-scratch/hasil-eia-{base,skill}-{1,2,3}.md` (di luar repo, sesuai aturan data kerja).
- Insiden proses: percobaan pertama menjalankan 3 subagen paralel (melanggar aturan satu-subagen). Ketiganya dihentikan sebelum menulis berkas; tidak ada jawaban dari percobaan itu yang dipakai. Enam jawaban di atas dihasilkan serial.

