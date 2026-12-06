# Tugas T-15: pulihkan `main` dan tegakkan gerbang merge

ID: T-15 · Status: TERBUKA · Prioritas: **kritis**
Pelaksana: Managing Partner (tindakan manual) · Auditor: Hermes
Bergantung pada: PR #14, #15, #18, #19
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

## Tiga akar masalah, bukan satu

| # | Masalah | Bukti |
|---|---|---|
| A | `main` tidak dapat dikompilasi | `cargo test` exit 101, `E0433` di `audit9.rs:100` |
| B | **`ci.yml` tidak ada di `main`** | `git ls-tree -r origin/main --name-only \| grep workflows` → kosong. Workflow hanya di branch PR #14/#15. PR #16/#17 lahir tanpa CI. |
| C | Tidak ada branch protection | `GET .../branches/main/protection` → `404 Branch not protected`; `GET .../rulesets` → `[]` |

Masalah B menjelaskan mengapa klaim "CI wajib" pada PR #13 tidak pernah bisa menjadi kenyataan, dan mengapa temuan pada tabel di bawah tidak pernah terlihat.

## Urutan merge yang sudah diverifikasi

Setiap langkah diuji di host ini (rustc 1.100.1, mingw GCC 14.2.0), bukan hanya dari log CI.

| Urut | PR | Isi | Verifikasi |
|---|---|---|---|
| 1 | **#14** | Pulihkan kompilasi `main` (impor `DataError`, cabang `628`) | 136 tes lulus, clippy 0, CI 4/4 hijau |
| 2 | **#19** | Hilangkan flaky `audit7` (timestamp bertabrakan dengan deret nomor) | 135 tes lulus, clippy 0, CI 4/4 hijau |
| 3 | **#18** | `ci.yml` masuk `main` + pin SHA toolchain, concurrency, timeout | YAML valid, SHA terverifikasi lewat API |
| 4 | **#15** | Celah K3 `0062` | 136 tes lulus, clippy 0, CI 4/4 hijau |
| 5 | **#16** | Dokumentasi: T-15, run report, K-018, L-003, kinerja host | validator 6/6 PASS |
| 6 | **#17** | T-01 dispatcher sinyal (26 tes) | 26/26 tes, workflow check 0 pelanggaran |

**Mengapa #19 sebelum #18:** begitu `ci.yml` masuk `main`, flaky `audit7` akan muncul sebagai merah acak. Lebih baik dibereskan sebelum gerbang menyala.

**Mengapa #18 sebelum branch protection:** branch protection dengan required check akan menolak semua PR selama `main` masih merah.

## Kriteria selesai

| # | Kriteria | Bukti yang harus ada |
|---|---|---|
| 1 | `cargo test --workspace --no-fail-fast` exit 0 di `main` | output perintah pada SHA `main` pasca-merge |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` exit 0 di `main` | output perintah |
| 3 | `.github/workflows/ci.yml` ada di `main` dan berjalan | run CI hijau dengan `head_branch=main` |
| 4 | Branch protection `main` aktif dengan required check `workspace (ubuntu-latest)` dan `workspace (windows-latest)` | `GET .../branches/main/protection` berisi `required_status_checks` |
| 5 | `enforce_admins` dan `required_pull_request_reviews` ditetapkan | isi respons API |
| 6 | Push langsung ke `main` ditolak | output `git push` yang gagal |

## Mengapa ini bukan wewenang agen

Mengubah branch protection dan merge adalah wewenang Managing Partner (register K-018). Hermes melaporkan bukti, urutan, dan verifikasi; tidak mengaktifkannya sendiri.

## Temuan tambahan yang perlu keputusan

1. **`atax periksa paket` buta terhadap build** (L-003): melaporkan 6/6 PASS pada `main` yang tidak dapat dikompilasi. Perlu keputusan apakah validator ditambah `cargo check` atau dokumentasinya diperjelas.
2. **Tes flaky `audit7`** sudah diperbaiki di #19, tetapi kelas bug ini (assertion `contains` atas JSON yang memuat timestamp) bisa terulang. Usulan: larang assertion berbasis `contains` atas seluruh JSON run; periksa bagian `cek` saja.

## Laporan pelaksana
## Laporan audit
## Keputusan Direktur kerja
