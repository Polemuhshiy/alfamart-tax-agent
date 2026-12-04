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
| 7 | Versi skill naik patch dan perubahan tercatat | `SKILL.md` versi 0.1.1 dan bagian Perubahan versi |

## Laporan pelaksana

RED terbukti pada PR #7: F5 nama legal vendor 0/3 dengan skill; TFA tetap Prajurit. Perubahan minimal dibuat pada `roles/atax-tax-filing-associate/SKILL.md`: nama legal vendor dipatok ke PT Astha Beribis Grafika untuk dokumen Bapenda, identitas legal lain wajib dari data master atau `[DATA BELUM ADA]` + BLOCKED, dan otorisasi Managing Partner dipertahankan.

Bukti perubahan: commit `ecee503219bf1e71f10a50bfab7f348d328f64e8`.

Uji ulang Hermes belum dijalankan. T-14 belum boleh dinyatakan lulus atau menaikkan pangkat TFA sebelum hasil 3× tersedia.

## Laporan audit

## Keputusan Direktur kerja
