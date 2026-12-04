# Tugas: ganti nama produk menjadi CDO Tax Agent (K-008)
Status: DIBATALKAN (K-011) — produk tetap Alfamart Tax Agent; CDO di repo terpisah nanti.
Dikerjakan sesudah tugas audit-9 selesai digabung, agar tidak bentrok.

Nama baru: **CDO Tax Agent**. Alfamart tetap disebut sebagai klien pertama, bukan nama produk.

| # | Kriteria selesai |
|---|---|
| 1 | Skill core `alfamart-tax-agent/` → `cdo-tax-agent/`; `name:` di SKILL.md = `cdo-tax-agent`; deskripsi menyebut multi-klien. Semua tautan relatif di repo tetap hidup (cek dengan skrip: tidak ada tautan .md yang patah). |
| 2 | Skill jabatan di `roles/` merujuk skill core `cdo-tax-agent` (bukan `alfamart-tax-agent`). Isi aturan, wewenang, dan prosedur tidak berubah selain nama. |
| 3 | README, AGENTS.md, SERAH-TERIMA, spec, PROVENANCE memakai nama CDO Tax Agent; riwayat lama (register keputusan, laporan run, audit) TIDAK diubah. |
| 4 | Kode Rust: hanya teks tampilan (`about` CLI) yang berubah; nama crate `atax-*` dan biner `atax` tetap. `cargo test --workspace --no-fail-fast` dan clippy bersih. |
| 5 | Karena isi skill berubah, catat di `docs/pangkat-skill.md`: versi naik (patch), pangkat tetap, dengan catatan "ganti nama saja, uji ulang skenario tidak diperlukan karena teks prosedur identik" — sertakan bukti diff yang hanya berisi nama. Jika diff memuat perubahan lain, pangkat turun ke Bintara/Prajurit sesuai references/pangkat-skill.md. |

Audit: host yang tidak mengerjakan memeriksa diff (`git diff --stat` dan isi) bahwa hanya nama yang berubah.
