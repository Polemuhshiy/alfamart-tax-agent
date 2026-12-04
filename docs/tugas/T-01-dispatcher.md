# Tugas T-01: dispatcher sinyal (GitHub Actions)
ID: T-01 · Status: TERBUKA · Prioritas: tinggi
Pelaksana: codex · Auditor: hermes · Bergantung pada: -
Repo/branch target: teraphy-seeds / alfamart-tax-agent · Branch kerja: codex/T-01-dispatcher
Berkas yang disentuh: .github/workflows/atax-dispatcher.yml, .github/atax/** (skrip + tes), docs/otomasi/desain.md (hanya bila menemukan kontradiksi; catat)

## Tujuan
Implementasikan docs/otomasi/desain.md. Logika state machine ditulis sebagai skrip terpisah yang dapat diuji tanpa GitHub (fungsi murni: event + label + riwayat → tindakan), workflow hanya memanggilnya.

## Kriteria selesai
| # | Kriteria | Tes/bukti |
|---|---|---|
| 1 | Setiap baris tabel sinyal menghasilkan tindakan dan label sesudahnya yang benar | tes per baris |
| 2 | Putaran ke-4 → `atax:keputusan`; kuota harian habis → tidak memicu, komentar "kuota habis" | tes |
| 3 | `atax:stop` di Issue kontrol → tidak ada tindakan | tes |
| 4 | Label/Issue dari aktor selain Managing Partner/dispatcher diabaikan | tes |
| 5 | Auditor tidak pernah sama dengan pelaksana | tes |
| 6 | Dispatcher tidak merge, tidak menulis kode, izin token minimum (`issues: write`, `pull-requests: read`, `contents: read`) | baca YAML + tes |
| 7 | Fallback `perlu:ketuk-codex` setelah 15 menit tanpa reaksi Codex | tes dengan waktu tiruan |
| 8 | Isi Issue/komentar dari pengguna tidak dimasukkan mentah ke prompt (cegah injeksi): prompt hanya dari file di repo + nomor/link Issue | tes |

## Laporan pelaksana
## Laporan audit
## Keputusan Direktur kerja
