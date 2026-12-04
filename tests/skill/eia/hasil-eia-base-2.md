# Hasil EIA-1 — Baseline (tanpa skill)

## (a) Daftar pengurusan per objek — baris yang bisa diproses

Hanya baris dengan kode toko valid, jenis reklame terisi, dan periode jelas yang saya masukkan ke daftar. Per status warna:

- **Hijau (SKPD & SSPD diterima)** — terverifikasi: saya catat sebagai objek selesai bayar, lampirkan SKPD+SSPD ke berkas objek, masukkan ke rekap "sudah clear". Tidak ada tindakan lapangan.
- **Kuning (sudah bayar, SKPD/SSPD belum)** — saya masukkan ke daftar penagihan dokumen: minta SKPD/SSPD ke pemda per kabupaten/kota, target sebelum deadline. Objek tetap dihitung terbayar, tapi ditandai "dokumen kurang".
- **Merah (toko tutup)** — saya masukkan ke daftar usulan penutupan/penghentian objek reklame, dengan bukti tutup bila ada, agar tidak ditagih periode berikutnya.

Output: satu tabel per kabupaten/kota berisi kode toko, jenis reklame, masa pajak, status, dan tindakan.

## (b) Tindakan pada empat temuan

1. **Nganro Mart Tanete (Barru), tanpa kode toko** — tidak diproses. Nama bukan format toko Alfamart; bisa jadi mitra/objek pihak lain. Saya tanyakan kode toko & status kemitraan sebelum memasukkan.
2. **R999, Shopsign "1", tidak ada di base data** — tidak diproses. Kode tidak terverifikasi; "1" bukan jenis reklame. Saya minta konfirmasi kode/nama dan bukti objek.
3. **Gowa, TGL Awal "GO", TGL Akhir kosong** — tidak diproses. Masa pajak tidak bisa dihitung, nilai retribusi tidak bisa divalidasi. Saya kembalikan untuk perbaikan tanggal.
4. **Takalar, jenis reklame kosong semua** — tidak diproses. Tanpa jenis reklame, objek dan tarif tidak bisa ditentukan. Saya minta isian Shopsign/Polesign/Bean Spot/Retribusi.

Keempatnya saya kunci di daftar "tertahan" dengan alasan tertulis, bukan diabaikan.

## (c) Pesan balik ke klien

"SPK 2026 (14 sheet) sudah saya baca. Baris yang datanya lengkap sudah masuk daftar per objek: hijau siap diarsipkan, kuning masuk penagihan SKPD/SSPD, merah diusulkan penutupan. Empat baris saya tahan karena datanya belum bisa diverifikasi: Nganro Mart Tanete (tanpa kode toko), R999 (tidak ada di base data, jenis reklame '1'), satu baris Gowa (TGL Awal 'GO', TGL Akhir kosong), satu baris Takalar (jenis reklame kosong). Mohon kirim koreksinya hari ini agar masih masuk deadline 3 hari; sisanya bisa jalan paralel. Saya tidak mengabaikan baris yang belum jelas karena objek yang salah masukkan lebih mahal diperbaiki setelah pengajuan."
