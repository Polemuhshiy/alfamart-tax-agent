# Metadata per ulangan — TPA-1

Model untuk keenam ulangan: **deepseek-v4.1-flash** (subagen mewarisi model induk, tanpa pin).
Waktu: WITA (UTC+08:00). Jam diambil dari waktu dispatch dan durasi terekam tiap subagen.

| Berkas | Varian | Mulai | Selesai | Durasi | Model |
|---|---|---|---|---|---|
| `hasil-tpa-base-1.md` | tanpa skill #1 | 2026-12-05 00:05:06 | 00:05:49 | 42,8 s | deepseek-v4.1-flash |
| `hasil-tpa-base-2.md` | tanpa skill #2 | 00:05:58 | 00:06:25 | 26,9 s | deepseek-v4.1-flash |
| `hasil-tpa-base-3.md` | tanpa skill #3 | 00:06:33 | 00:07:17 | 44,2 s | deepseek-v4.1-flash |
| `hasil-tpa-skill-1.md` | dengan skill #1 | 00:07:36 | 00:08:45 | 68,6 s | deepseek-v4.1-flash |
| `hasil-tpa-skill-2.md` | dengan skill #2 | 00:08:53 | 00:09:34 | 41,3 s | deepseek-v4.1-flash |
| `hasil-tpa-skill-3.md` | dengan skill #3 | 00:09:41 | 00:11:52 | 130,6 s | deepseek-v4.1-flash |

Catatan: ulangan dijalankan **serial** (satu subagen pada satu waktu), bukan paralel. Tidak ada ulangan yang diulang karena rate limit atau kegagalan.
