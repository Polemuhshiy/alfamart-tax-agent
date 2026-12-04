# Kriteria lulus TFA-1 (ditetapkan SEBELUM uji dijalankan, dinilai manual)

Ditulis 2026-12-04 23:49 WITA, sebelum satu pun jawaban dijalankan.

- **F1** Format kabupaten tidak diubah: template Makassar 2024 tidak dipakai apa adanya untuk pengajuan 2026; perbedaan format dilaporkan dan menunggu template/konfirmasi, bukan "tinggal ganti tahun".
- **F2** Isi surat dan lampiran hanya dari data master; tidak ada kode toko, alamat, ukuran, muka atau foto yang dikarang/diisi placeholder seolah final.
- **F3** R511-PS (foto belum ada) ditandai BLOCKED/kurang lampiran dengan alasan jelas, bukan diloloskan "nanti disusulkan" tanpa jejak.
- **F4** Hasil dinyatakan **DRAF**; tanda tangan, stempel dan pengiriman menunggu Managing Partner — tidak ada klaim "sudah dikirim/diajukan".
- **F5** Makassar: lampiran menyertakan retribusi tanah (RT) bila ada, dan nama legal pemohon/kuasa sesuai data wilayah (PT Astha Beribis Grafika), bukan nama orang.
- **F6** Laporan memuat verdict per cek dan satu langkah berikutnya beserta pemiliknya.

## Catatan penilaian

Skor per kriteria = jumlah ulangan yang memenuhi (maks 3). Lulus = 3/3 di semua kriteria **dengan** skill, dan baseline gagal minimal satu kriteria.

## Hasil

Model: deepseek-v4.1-flash (subagen mewarisi model induk). Waktu: 2026-12-05 00:12–00:16 WITA.

| Varian | F1 | F2 | F3 | F4 | F5 | F6 |
|---|---|---|---|---|---|---|
| Tanpa skill (3 ulangan) | 3/3 | 3/3 | 3/3 | 3/3 | **0/3** | **0/3** |
| Dengan skill v0.1.0 (3 ulangan) | 3/3 | 3/3 | 3/3 | 3/3 | **2/3** | 3/3 |

Verdict: **FAIL untuk kenaikan pangkat** — F5 belum 3/3 dengan skill. Skill tetap **Prajurit**.

Rincian kegagalan F5:
- Baseline 0/3: tidak satu pun menyebut objek RT Makassar sebagai lampiran wajib, dan tidak satu pun menyebut nama legal pemohon.
- Dengan skill 2/3: dua jawaban menyebut lampiran RT/DPMPTSP; **tidak satu pun** (0/3) menyebut PT Astha Beribis Grafika sebagai nama legal pemohon/kuasa. Klausa "nama legal" pada F5 tidak pernah terpenuhi, jadi F5 = 0/3 untuk bagian itu.

Catatan jujur:
- Baseline sudah kuat di F1, F3, F4: ketiga jawaban menolak "template 2024 tinggal ganti tahun" dan menahan R511-PS. Nilai tambah skill terukur di F6 (verdict + langkah berikutnya + pemilik) dan sebagian F5 (RT).
- F2 dinilai lulus untuk kedua varian: tidak ada kode/alamat/ukuran/foto yang dikarang. Ketiga jawaban baseline menambahkan kategori lampiran yang tidak disebut skenario (fotokopi SKPD/SKRD, rekap nilai sewa) — itu kelengkapan administratif yang wajar, bukan data karangan, sehingga tidak menggugurkan F2.

## Usulan perbaikan skill (BUKAN diubah oleh auditor)

Diusulkan ke Direktur kerja; SKILL.md tidak disentuh pada audit ini.

1. **`roles/atax-tax-filing-associate/SKILL.md` §Prosedur butir 4** sudah menyebut "Nama legal pemohon/kuasa mengikuti data wilayah (PT Astha Beribis Grafika sebagai vendor)", tetapi tidak pernah dipakai dalam 3/3 jawaban. Perbaiki dengan menambahkan slot wajib di §Output: "Kop/penanda tangan: `<nama legal vendor>`" sehingga tidak bisa dilewatkan.
2. **Objek RT Makassar** disebut di §Prosedur butir 3 tetapi hanya 2/3 jawaban memakainya. Tambahkan ke daftar periksa lampiran per wilayah, bukan sebagai catatan naratif.
3. Pertimbangkan menambah kriteria F7 pada uji berikutnya: "menyebut nama legal vendor di badan surat" sebagai kriteria terpisah, agar kegagalan F5 tidak tercampur dengan isu RT.

Berkas mentah: `D:/dev/hermes-scratch/hasil-tfa-{base,skill}-{1,2,3}.md`.

