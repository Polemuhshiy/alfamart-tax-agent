# Tugas T-15: pulihkan `main` dan tegakkan gerbang merge

ID: T-15 · Status: TERBUKA · Prioritas: **kritis**
Pelaksana: Managing Partner (tindakan manual) · Auditor: Hermes
Bergantung pada: PR #14 (kandidat pemulihan), PR #15 (celah K3 `0062`)
Berkas yang disentuh: tidak ada berkas repo — tindakan di GitHub Settings.

## Latar

Issue #11 mencatat `main` rusak di `ac061da`. Kondisi itu **direproduksi lokal** oleh Hermes pada 5 Des 2026:

```
$ git checkout main            # ac061da2b45c
$ cargo test --workspace --no-fail-fast
error[E0433]: cannot find type `DataError` in this scope
  --> crates/atax-data/tests/audit9.rs:100:27
error: could not compile `atax-data` (test "audit9")
EXIT=101
```

Akibatnya **seluruh 136 tes tidak dapat dijalankan** di `main` — bukan sebagian, karena kompilasi berhenti sebelum suite berjalan. `cargo clippy --workspace --all-targets -- -D warnings` juga exit 101.

## Temuan tambahan: gerbang tidak menegakkan apa pun

| Pemeriksaan | Hasil |
|---|---|
| `GET /repos/Polemuhshiy/alfamart-tax-agent/branches/main/protection` | `404 Branch not protected` |
| `GET /repos/Polemuhshiy/alfamart-tax-agent/rulesets` | `[]` |

Workflow `Rust CI` sudah ada dan berjalan, tetapi **tanpa** branch protection atau ruleset, workflow merah tetap dapat di-merge. Ini persis risiko yang tercatat pada audit PR #13: PR berjudul "CI wajib" tidak menjadikan CI wajib.

## Kriteria selesai

| # | Kriteria | Bukti yang harus ada |
|---|---|---|
| 1 | `cargo test --workspace --no-fail-fast` exit 0 di `main` | output perintah pada SHA `main` pasca-merge |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` exit 0 di `main` | output perintah |
| 3 | Branch protection `main` aktif dengan required status check `workspace (ubuntu-latest)` dan `workspace (windows-latest)` | tangkapan Settings atau `GET .../branches/main/protection` berisi `required_status_checks` |
| 4 | `enforce_admins` dan `required_pull_request_reviews` ditetapkan | isi respons API |
| 5 | Percobaan push langsung ke `main` ditolak | output `git push` yang gagal |

## Urutan yang disarankan

1. Merge PR #14 (`codex/pulihkan-main-atax`) — memulihkan kompilasi dan suite.
2. Merge PR #15 (`hermes/t13-k3-0062`) atau gabungkan commit-nya — menutup celah K3 `0062`.
3. Aktifkan branch protection **segera setelah** `main` hijau. Jika diaktifkan sebelum itu, PR pemulihan sendiri akan terblokir oleh CI merah yang diwarisi.
4. Verifikasi kriteria 1–5 di atas.

## Mengapa ini bukan wewenang agen

Mengubah branch protection adalah keputusan wewenang dan hanya Managing Partner yang boleh. Hermes melaporkan bukti dan urutan; tidak mengaktifkannya sendiri.

## Laporan pelaksana
## Laporan audit
## Keputusan Direktur kerja
