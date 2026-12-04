# AGENTS.md — CDO Tax Agent: aturan untuk semua agen (Claude, GPT/Codex, Hermes)

Repo ini adalah **CDO Tax Agent** — Eastern Indonesia Advertising Tax Practice milik Chief Digital Office (CDO) Air Karst; multi-klien, klien pertama Alfamart.

Pembagian kerja (K-008): Managing Partner dan Claude **mengarahkan** (keputusan, desain, analisis laporan, menulis tugas). GPT/Codex dan Hermes **mengerjakan dan mengaudit**, bergantian; yang mengaudit tidak pernah yang mengerjakan. Bahasa kerja: Bahasa Indonesia, waktu WITA.

## Wajib dibaca sebelum bekerja
0. `docs/kerangka-kerja-lintas-host.md` — peran, siklus status tugas, format serah-terima, eskalasi.
1. `alfamart-tax-agent/references/tax-core.md` — misi, gerbang T0–T9, wewenang.
2. `alfamart-tax-agent/references/seeds-core/cognitive-spatial-thinking.md` — cara berpikir CST (START → FINISH, rotasi sudut pandang, countermodel).
3. `alfamart-tax-agent/references/seeds-core/runtime-contract.md` dan `run-contract.md` — batas wewenang dan format laporan.
4. `docs/specs/2026-12-04-alfamart-tax-agent-rust-design.md` — desain; `docs/register-keputusan.md` — keputusan yang sudah diambil.

## Aturan kerja
- Ambil satu tugas dari `docs/tugas/` yang statusnya `TERBUKA`; ubah jadi `DIKERJAKAN oleh <host>` di commit pertama. Jangan kerjakan tugas yang sedang dikerjakan host lain.
- Kerjakan di branch sendiri: `<host>/<nama-tugas>` (mis. `codex/audit9-tanggal`). Jangan push langsung ke `main`.
- TDD: tulis tes yang gagal dulu, lihat gagal, baru perbaiki. Target tes yang gagal tidak boleh dilemahkan.
- Sebelum commit: `cargo test --workspace --no-fail-fast` dan `cargo clippy --workspace --all-targets -- -D warnings` harus bersih; uji data asli dijalankan pemilik bila file tersedia.
- Laporan akhir di file tugas: verdict per kriteria (PASS / FAIL / BLOCKED / NOT RUN), bukti (perintah + hasil), satu langkah berikutnya.
- Dilarang: melemahkan aturan gerbang, menimpa data yang ada, menyimpan nomor pribadi, menambah wewenang. Pembayaran, surat resmi, tanda tangan, invoice selalu menunggu Managing Partner.
- Audit dilakukan host/konteks yang **tidak** menulis perubahannya (Head of Internal Audit, lini 3).

## Peta repo
- `crates/atax-core` — tipe, gerbang, sensor, run record, register keputusan.
- `crates/atax-data` — SQLite, impor/ekspor xlsx.
- `crates/atax-cli` — biner `atax`.
- `roles/` — 11 skill jabatan; `docs/pangkat-skill.md` — pangkat kematangan tiap skill.
- `docs/runs/` — laporan run dan audit; `docs/tugas/` — antrian tugas lintas host.
