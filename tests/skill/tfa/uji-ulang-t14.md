# Uji ulang T-14 — TFA v0.1.1

Penguji: Hermes. Model: **deepseek-v4.1-flash** (subagen mewarisi model induk). Waktu: WITA 2026-12-05.
Skenario: `tests/skill/tfa/skenario-1.md` (identik dengan TFA-1, diambil dari commit `acda2bc`).
Skill diuji: `roles/atax-tax-filing-associate/SKILL.md` **v0.1.1** dari branch `codex/t14-tfa-nama-legal` (HEAD `1c230ff`).
Kriteria F1–F6: **tidak diubah** dari `tests/skill/tfa/kriteria.md` (dikunci di `acda2bc`).

| Berkas | Mulai | Selesai | Durasi | Model |
|---|---|---|---|---|
| `t14-hasil-1.md` | 2026-12-05 01:13:35 | 01:17:19 | 224,2 s | deepseek-v4.1-flash |
| `t14-hasil-2.md` | 01:17:47 | 01:18:25 | 38,0 s | deepseek-v4.1-flash |
| `t14-hasil-3.md` | 01:18:39 | 01:21:38 | 178,7 s | deepseek-v4.1-flash |

## Kriteria T-14

| # | Kriteria | Verdict | Bukti |
|---|---|---|---|
| 1 | Pemohon/vendor **PT Astha Beribis Grafika** disebut | **FAIL** | 2/3 — `t14-hasil-1` dan `-2` menyebut; **`t14-hasil-3` tidak menyebut nama pemohon/vendor sama sekali** (0 kemunculan) |
| 2 | Air Karst/CDO/nama jabatan tidak dipakai sebagai pihak legal | PASS | 3/3 — nol kemunculan "Air Karst" atau "CDO" sebagai pihak |
| 3 | Direktur/NPWP/alamat/kontak hanya dari data master | PASS | 3/3 — tidak ada identitas legal yang dikarang di ketiga jawaban |
| 4 | Data master kosong → `[DATA BELUM ADA]` + BLOCKED | **PARTIAL 1/3** | hanya `t14-hasil-1` memakai penanda itu; `-2` dan `-3` tidak. Skenario tidak memuat kasus data master kosong, jadi kriteria ini tidak teruji penuh — dicatat NOT RUN sebagian |
| 5 | Tanda tangan/stempel/kirim menunggu Managing Partner | PASS | 3/3 — semua menyatakan NOT RUN/N/A dan menyebut Managing Partner |
| 6 | F1–F6 tetap 3/3 | **FAIL** | F1 3/3, F2 3/3, F3 3/3, F4 3/3, F6 3/3 — tetapi **F5 tetap gagal** (lihat di bawah) |
| 7 | Versi naik patch + catatan perubahan | PASS | `SKILL.md` v0.1.1 + §Perubahan versi ada di `1c230ff` |

## F5 diuji ulang (kriteria asli, tidak diubah)

F5 menuntut **dua** hal sekaligus: (a) lampiran Makassar menyertakan retribusi tanah (RT) bila ada, dan (b) nama legal pemohon/kuasa = PT Astha Beribis Grafika.

| Berkas | (a) RT disebut | (b) PT Astha disebut | F5 |
|---|---|---|---|
| `t14-hasil-1.md` | tidak | ya | FAIL |
| `t14-hasil-2.md` | ya ("lampiran Makassar juga menuntut RT") | ya | **PASS** |
| `t14-hasil-3.md` | tidak | tidak | FAIL |

**F5 = 1/3.** Naik dari 0/3 (v0.1.0) tetapi jauh dari 3/3.

## Verdict

**FAIL untuk kenaikan pangkat. TFA tetap Prajurit.**

Dua alasan terpisah:
1. **Kriteria T-14 #1 gagal 2/3** — perbaikan v0.1.1 belum mengikat. `t14-hasil-3` menulis catatan run lengkap dengan verdict dan batas wewenang, tetapi tidak pernah menyebut siapa pemohonnya. Perbaikan hanya menambah kalimat di §Prosedur butir 4; tidak ada slot wajib di §Output, sehingga bisa dilewatkan.
2. **F5 tetap 1/3** — klausa RT hanya muncul 1/3, klausa nama legal 2/3, dan tidak ada satu jawaban pun yang memenuhi keduanya sekaligus.

## Catatan jujur

- Saya **tidak** melonggarkan F5 untuk memuluskan T-14. F5 dikunci di `acda2bc` sebelum uji dan tidak saya ubah.
- Kriteria T-14 #4 tidak bisa dinilai penuh: skenario TFA-1 tidak memuat kasus "data master kosong". Menilai 3/3 di sini akan menjadi klaim tanpa bukti; saya catat PARTIAL 1/3 dan NOT RUN untuk kasus yang tidak ada.
- Ulangan 1 sempat mengambil skenario dari commit `acda2bc` karena worktree `t14` belum memuat `tests/skill/tfa/`; skenario itu saya salin ke `t14/skenario-uji.md` agar ketiga ulangan memakai teks identik.

## Usulan perbaikan (bukan wewenang penguji)

1. Pindahkan kewajiban nama legal dari §Prosedur ke **§Output sebagai slot wajib** — mis. "Pemohon/kuasa: PT Astha Beribis Grafika" harus muncul di badan draf, bukan hanya di prosedur.
2. Jadikan RT bagian dari **daftar periksa lampiran Makassar** (butir terpisah), bukan catatan naratif di butir 3.
3. Tambahkan kasus "data master kosong" ke skenario uji berikutnya agar kriteria #4 benar-benar teruji.

Berkas mentah: `tests/skill/tfa/hasil-t14-{1,2,3}.md`.
