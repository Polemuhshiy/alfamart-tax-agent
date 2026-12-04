# Otomasi sinyal lintas host — Alfamart Tax Agent (K-009, diperbarui K-010)

**K-010:** pengatur awal adalah Hermes (cron di laptop, `gh` dengan akun Managing Partner) — menjalankan tabel sinyal di bawah tanpa dispatcher. Dispatcher GitHub Actions (T-01) ditunda. Data asli di Google Drive Managing Partner, dibaca Hermes lewat Google Drive for desktop; tidak pernah masuk repo.

Lingkungan: Hermes dan Codex desktop di laptop Managing Partner; Codex bekerja sebagai cloud task via `@codex` di GitHub; dispatcher di GitHub Actions (tanpa AI, tanpa kredit).

## Sinyal = label pada Issue tugas (satu Issue per tugas, isi = file di docs/tugas/)
| Label | Yang bertindak | Tindakan | Label sesudahnya |
|---|---|---|---|
| `atax:kerjakan` + `oleh:codex` | dispatcher | komentar `@codex` + isi `docs/otomasi/prompt-pelaksana.md` + link file tugas | — |
| `atax:kerjakan` + `oleh:hermes` | Hermes (cron 30 mnt) | kerjakan tugas, buka PR, komentar laporan | `atax:audit` |
| `atax:audit` | dispatcher → host LAIN dari pelaksana | `@codex` + `prompt-auditor.md`, atau Hermes mengambil saat cron | PASS→`atax:persetujuan`, FAIL→`atax:dikembalikan`, ragu→`atax:keputusan` |
| `atax:dikembalikan` | pelaksana yang sama | perbaiki PR | `atax:audit` (putaran +1; putaran 4 → `atax:keputusan`) |
| `atax:keputusan` | BERHENTI | menunggu Claude/Managing Partner | — |
| `atax:persetujuan` | BERHENTI | Managing Partner me-merge | dispatcher menutup Issue, membuka Issue berikutnya dari `docs/RENCANA-PRODUKSI.md` |
| `atax:stop` | semua | tidak ada host yang bertindak di Issue mana pun selama label ini ada di Issue `#kontrol` | — |

## Pengaman (wajib di dispatcher)
- Kuota: maks 6 pemicu Codex dan 6 pengambilan Hermes per hari (variabel repo `ATAX_KUOTA_HARIAN`).
- Putaran: hitung dari label/komentar dispatcher; putaran ke-4 → `atax:keputusan`.
- Dispatcher tidak pernah merge, tidak mengubah kode, tidak membaca secret selain `GITHUB_TOKEN`.
- Hanya Issue berlabel `atax:*` yang dibuat/diberi label oleh Managing Partner atau dispatcher yang diproses (cek `actor`).
- Laporan wajib memakai format di `docs/kerangka-kerja-lintas-host.md` §4; tanpa format → `atax:dikembalikan`.
- Laptop mati: tugas Hermes menunggu; dispatcher dan Codex tetap jalan.

## Belum terbukti (uji pertama)
Codex mungkin hanya merespons `@codex` dari akun manusia. Bila komentar bot tidak memicu Codex dalam 15 menit, dispatcher menambah label `perlu:ketuk-codex` dan Managing Partner cukup menyalin satu baris `@codex` yang sudah disiapkan dispatcher.
