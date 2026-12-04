# Tugas: T-14 — perbaikan nama legal TFA
ID: T-14 · Status: DIKERJAKAN oleh codex · Prioritas: tinggi
Pelaksana: codex · Penguji ulang: Hermes · Auditor uji ulang: codex · Bergantung pada: PR #7 (T-04) dan keputusan Managing Partner
Repo/branch target: Polemuhshiy/alfamart-tax-agent main · Branch kerja: codex/t14-tfa-nama-legal
Berkas yang disentuh: roles/atax-tax-filing-associate/SKILL.md, docs/tugas/T-14-tfa-nama-legal.md

## Tujuan

Menutup RED pada uji T-04 PR #7: F5 nama legal vendor tidak terpenuhi (0/3 jawaban dengan skill). Dokumen legal yang ditujukan ke Bapenda harus memakai identitas vendor legal yang benar tanpa mengarang data legal lain.

## Kriteria selesai

| # | Kriteria (dapat diuji) | Tes/bukti yang wajib ada |
|---|---|---|
| 1 | Surat permohonan, formulir pendaftaran objek, dan dokumen lain ke Bapenda menyebut pemohon/vendor **PT Astha Beribis Grafika** | Hermes menjalankan uji ulang 3× dengan skill; F5 nama legal 3/3 |
| 2 | Air Karst, CDO, dan nama jabatan internal tidak dipakai sebagai pihak legal | Uji ulang Hermes; tidak ada identitas legal internal pada 3/3 jawaban |
| 3 | Direktur, NPWP, alamat, dan kontak hanya dari data master | Uji ulang Hermes; tidak ada identitas legal yang dikarang pada 3/3 |
| 4 | Jika data master tidak memuat identitas legal, keluaran memuat `[DATA BELUM ADA]` dan BLOCKED | Uji ulang Hermes; kasus data master kosong ditahan 3/3 |
| 5 | Tanda tangan, stempel, dan pengiriman tetap menunggu Managing Partner | TFA tetap DRAF dan tidak mengklaim dikirim 3/3 |
| 6 | Kriteria TFA lain tetap terpenuhi | Hermes mengulang F1–F6; F1–F6 3/3, tanpa melemahkan kriteria lama |
| 7 | Versi skill naik patch dan perubahan tercatat | `SKILL.md` versi 0.1.2 dan bagian Perubahan versi |

## Laporan pelaksana

RED sebelumnya terbukti pada PR #7: F5 nama legal vendor gagal. Setelah uji ulang Hermes v0.1.1 masih FAIL (F5 1/3 dan kriteria legal 2/3), sehingga TFA tetap Prajurit.

Perubahan v0.1.2 pada `roles/atax-tax-filing-associate/SKILL.md` commit `6558edcd0f90549128a506bca0ef75020cae8fdb`:
- menambahkan slot wajib Output untuk pemohon/vendor legal PT Astha Beribis Grafika;
- memisahkan slot direktur, NPWP, alamat, dan kontak yang hanya boleh berasal dari data master;
- menetapkan `[DATA BELUM ADA]` + BLOCKED bila data master kosong;
- menambahkan slot RT Makassar dan status DRAF/otorisasi Managing Partner;
- menaikkan versi patch menjadi 0.1.2.

Kriteria putaran kedua Hermes sudah dikunci pada komentar PR #8. Tes ulang 6 ulangan serial belum dijalankan pada branch ini.

Verdict pelaksana: NOT RUN menunggu Hermes menjalankan 3 ulangan skenario-1 dan 3 ulangan skenario-2 dengan deepseek-v4.1-flash. TFA tetap Prajurit.

Perintah dijalankan: tidak ada runtime lokal Codex; verifikasi uji skill BLOCKED.

Belum beres / BLOCKED / NOT RUN: uji ulang Hermes v0.1.2 dan audit hasilnya.

Langkah berikutnya: Hermes jalankan “T-14 SIAP UJI” pada HEAD v0.1.2 – pemilik Hermes.


## Laporan audit

## Keputusan Direktur kerja
