# Desain: Alfamart Tax Agent dalam Rust

Tanggal: 4 Desember 2026 (WITA). Status: DRAF, menunggu persetujuan pemilik.
Dasar keputusan: Tax.Core (Core Teraphy Seeds RC7 `aeafc0d`) — peta CST dan verdict B CONDITIONAL.

## 1. Maksud
Unit pajak CDO Air Karst (atas nama legal PT Astha Beribis Grafika) mengurus pajak reklame sekitar 215 toko Alfamart (±305 objek 2026) di 14 wilayah. Hari ini data tersebar di xlsx, foto nota, PDF dan chat. Angka dihitung ulang manual, jatuh tempo tidak diawasi otomatis, dan denda ditanggung vendor. Program ini menjadi **satu catatan kanonik** plus perkakas yang teruji, sehingga agen (Claude dengan skill Alfamart Tax Agent) berpikir dan memutuskan, sedangkan Rust mengerjakan data, hitungan, surat dan pengawasan yang harus pasti.

## 2. Sasaran, bukan sasaran, anti-sasaran
- **Sasaran:** setiap objek punya status T0–T9 berbukti; SPK tahunan diimpor dan dipecah per jenis tanpa input ulang; hitungan pajak bisa direproduksi per objek; jatuh tempo dan batas 14 hari terpantau; surat permohonan keluar sesuai format kabupaten.
- **Bukan sasaran (sekarang):** IPR, membayar otomatis, mengirim surat/WA otomatis, aplikasi native per perangkat, akses langsung ke sistem Bapenda (PAKINTA dsb.).
- **Anti-sasaran (gagal walau "jalan"):** angka yang tidak bisa ditelusuri ke nota/SPK; status yang naik tanpa bukti dokumen; data yang punya dua versi; program yang mengubah atau menghapus berkas Drive tanpa persetujuan.

## 3. Batasan
- Rust stabil (container: cargo 1.97). Satu repo `alfamart-tax-agent`, Cargo workspace.
- Uang disimpan sebagai **rupiah bulat `i64`**; pembulatan didefinisikan per aturan wilayah, tidak pakai float.
- Data: satu file **SQLite** (`atax.db`). Ekspor xlsx untuk dibaca manusia; xlsx bukan sumber kebenaran setelah impor.
- Lintas perangkat: biner untuk Linux (workspace Claude), Windows dan macOS. HP lewat server web di tahap akhir.
- Tidak menyimpan rahasia, nomor rekening atau kontak pribadi petugas di repo.
- Wewenang mengikuti Tax.Core §Wewenang: perintah yang bersifat mutasi final (tutup gerbang T6+, hapus, kirim) butuh flag `--disetujui-oleh` yang mencatat nama dan tanggal persetujuan pemilik.

## 4. Pendekatan yang dipertimbangkan
| | Pendekatan | Hasil |
|---|---|---|
| 0 | Tanpa membangun: xlsx + Claude | FAIL — angka tak teruji, tak ada pengingat |
| A | Inti Rust + CLI saja | FAIL syarat semua perangkat (HP hanya lewat chat) |
| **B** | **Inti Rust + CLI, lalu server web** | **Dipilih**, bertahap; server menunggu keputusan host |
| C | Aplikasi native tiap perangkat (Tauri) | FAIL — sinkronisasi data melanggar satu catatan kanonik |

## 4a. Struktur organisasi (diputuskan lewat Tax.Core)
Dasar riset:
- Maister (Sloan Management Review 1982; *Managing the Professional Service Firm* 1993): bentuk piramida mengikuti jenis pekerjaan. Pekerjaan prosedural dan terstandar → piramida rata, banyak pelaksana per pengawas (finders–minders–grinders).
- Greenwood, Hinings & Brown 1990, *Academy of Management Journal* 33(4): bentuk P2 — kepemilikan dan manajemen menyatu pada partner; keputusan strategis di partner.
- IIA Three Lines Model 2020: badan pengatur; manajemen dengan peran lini 1 (operasi) dan lini 2 (risiko/kepatuhan); lini 3 asurans independen yang melapor langsung ke badan pengatur.
- OECD FTA 2016, *Co-operative Tax Compliance: Building Better Tax Control Frameworks*: kontrol internal yang menjamin pajak akurat dan lengkap.
- Survei praktisi (KPMG 2023, Deloitte) — bukan jurnal: banyak fungsi pajak memakai model co-sourcing; unit ini berperan sebagai penyedia luar bagi Alfamart.
Batas bukti: tidak ada jurnal yang membuktikan satu bagan "terbaik" untuk vendor pajak reklame; yang diambil adalah prinsipnya.

Nomenklatur jabatan (nama legal vendor tidak dipakai di struktur). Sasaran jangka panjang dari pemilik: menguasai urusan pajak reklame di Indonesia Timur; Alfamart klien pertama.

| Struktur | Jabatan (title) | Status (rank) | Nama sandi | Kode agen | Lini (IIA) |
|---|---|---|---|---|---|
| Air Karst | Managing Partner | Partner | — (Anda) | — | governing body |
| Division | Chief Digital Office (CDO) | — | — | — | — |
| Practice | Eastern Indonesia Advertising Tax Practice | — | Karst Timur | — | — |
| Practice | Head of Tax Operations | Director | Pilar | Tax.Core | management |
| Practice | Head of Internal Audit | Senior Manager | Speleo | Tax.Audit | third line, reports to Managing Partner |
| Risk & Compliance | Tax Quality Assurance Manager | Manager | Kalsit | Tax.QA | second line |
| | Compliance Calendar Specialist | Senior Associate | Tetes | Tax.Monitor | second line |
| Intake & Data | Engagement Intake Associate | Associate | Ponor | Tax.SPK | first line |
| | Tax Data Analyst | Senior Associate | Stalagmit | Tax.Data | first line |
| Filing & Authority Relations | Tax Filing Associate | Associate | Prasasti | Tax.Surat | first line |
| | Tax Authority Liaison Officer | Senior Associate | Titian | Tax.Bapenda | first line |
| Tax Finance | Tax Payment & Assessment Officer | Senior Associate | Mata Air | Tax.Bayar | first line |
| | Client Billing Associate | Associate | Muara | Tax.Tagih | first line |
| Records Management | Records & Document Controller | Associate | Leang | Tax.Arsip | first line |

Urutan status mengikuti jenjang firma jasa profesional internasional: Partner → Director → Senior Manager → Manager → Senior Associate → Associate.
Arti nama sandi (tema karst, sesuai Air Karst): Pilar = tiang yang terbentuk saat stalaktit bertemu stalagmit, penyatu semua bagian; Speleo = penjelajah gua yang memeriksa dengan mata sendiri; Kalsit = kristal bening, tak ada yang tersembunyi; Tetes = tetesan air gua yang menghitung waktu; Ponor = lubang masuk air ke sistem karst, pintu masuk SPK; Stalagmit = tumbuh lapis demi lapis dari endapan, seperti data; Prasasti = tulisan resmi yang tahan zaman; Titian = jembatan alam karst, penghubung ke Bapenda; Mata Air = tempat aliran keluar, pembayaran; Muara = tempat semua aliran berkumpul, penagihan; Leang = gua (bahasa Makassar/Bugis), penyimpan jejak seperti Leang-Leang di Maros.
Kode agen `Tax.*` tetap dipakai di program; nama sandi adalah nama tampilan.

Bagan:
```
Managing Partner — Air Karst (Anda)
└── Chief Digital Office (CDO)
    └── Eastern Indonesia Advertising Tax Practice — Karst Timur (first client: Alfamart)
        ├── Head of Internal Audit — Speleo ········ reports to Managing Partner
        └── Head of Tax Operations — Pilar
            ├── Risk & Compliance: Kalsit (QA Manager), Tetes (Compliance Calendar)
            ├── Intake & Data: Ponor (Engagement Intake), Stalagmit (Tax Data)
            ├── Filing & Authority Relations: Prasasti (Filing), Titian (Authority Liaison)
            ├── Tax Finance: Mata Air (Payment & Assessment), Muara (Client Billing)
            └── Records Management: Leang (Records & Document Controller)
```
Rasio Head of Tax Operations : staf = 1 : 9 (piramida rata) sesuai pekerjaan prosedural. Tax.Audit sengaja di luar Tax.Core: countermodel CST menunjukkan QA yang melapor ke pembuat pekerjaan berarti menilai diri sendiri. Audit dijalankan dengan konteks baru yang tidak melihat proses pembuatannya.

## 4b. Register keputusan: Tax.Core belajar dari setiap persetujuan
Setiap persetujuan pemilik dan setiap keputusan agen dicatat lewat Tax.Core sebagai **catatan keputusan** (format CSM ringkas dari CST): START, FINISH, relasi dan bukti penentu, alternatif + countermodel, verdict, siapa menyetujui, hasil teramati. Setelah hasilnya terbukti, Tax.Core menulis **pelajaran** (observasi, bukti, lingkup, usulan aturan, counterexample, kasus regresi) sesuai run contract Seeds.
"Semakin matang" berarti pelajaran terverifikasi dipromosikan menjadi aturan kartu peran atau tes Rust melalui tinjauan (protokol evolution Seeds), bukan model yang berubah sendiri. Pelajaran tidak pernah melemahkan batas wewenang.
Tabel: `keputusan`, `pelajaran`; perintah `atax core putuskan`, `atax core pelajaran`. Masuk tahap 1.

## 5. Bentuk sistem: satu agen = satu crate + satu kartu peran
Setiap agen punya dua bagian yang selalu berpasangan:
1. **Crate Rust** `atax-<agen>`: fungsi pasti yang bisa diuji (impor, hitung, cek, buat dokumen).
2. **Kartu peran** `alfamart-tax-agent/agents/tax-<agen>.md` dengan format modul Seeds: Peran · Input · Prosedur · Output dan penerimaan · Serah-terima. Kartu ini yang dibaca Claude saat bertindak sebagai agen tersebut, dan menyebut perintah CLI yang boleh dipakainya.

```
atax-core      Tax.Core   tipe bersama: Toko, Objek, Jenis, Pengurusan, Gerbang T0–T9,
                          Verdict (PASS/FAIL/BLOCKED/NOT RUN/CONDITIONAL/N/A), RunRecord, Bukti
atax-data      Tax.Data   SQLite, migrasi, impor base data, ekspor xlsx
atax-spk       Tax.SPK    baca SPK xlsx/xls, pecah per jenis, cocokkan dengan base data
atax-bayar     Tax.Bayar  aturan tarif per wilayah, hitung pokok, denda, rekap nota/SKPD/SSPD
atax-surat     Tax.Surat  isi template .docx per kabupaten + lampiran
atax-monitor   Tax.Monitor jatuh tempo, umur proses vs 14 hari, laporan harian/mingguan
atax-qa        Tax.QA     pemeriksaan silang: total, duplikat foto, objek tanpa bukti, selisih
atax-audit     Tax.Audit  audit independen berkala atas data, keputusan dan gerbang (lini 3)
atax-arsip     Tax.Arsip  aturan nama file/folder, manifest Drive (baca-saja ke Drive)
atax-bapenda   Tax.Bapenda tabel unit/bidang per wilayah dan rute per jenis pengurusan
atax-tagih     Tax.Tagih  rekap tahunan dan draf invoice ke Alfamart
atax-cli       biner `atax`: `atax <agen> <perintah>`
atax-web       (tahap akhir) server web di atas crate yang sama
```

Setiap perintah `atax` menghasilkan **RunRecord**: run id, waktu WITA, agen utama/pendukung, input (file + sha256), hasil yang diharapkan vs teramati, verdict per cek, dan satu langkah berikutnya. Disimpan di tabel `run` dan dicetak sebagai ringkasan Bahasa Indonesia (+ `--json`).

## 6. Model data inti (tahap 1)
- `klien(kode, nama, entitas_legal_vendor)` — Alfamart klien pertama; struktur siap untuk klien lain di Indonesia Timur
- `wilayah(kode, nama, provinsi, aturan_tarif_id, aturan_denda_id)`
- `toko(kode, klien, nama, wilayah, alamat, status: aktif|tutup)` — kode tanpa nomor Alfamart: `X-<KAB>-nn`
- `objek(id = KodeToko-Jenis[-n], toko, jenis PS|SS|BS|BB|RT|NP, panjang_cm, lebar_cm, sisi, ketinggian, ...)`
- `pengurusan(id, objek, tahun, jenis PJG|PBR|PDH|TTP|TTK|DND, spk_id, periode_awal, periode_akhir, gerbang, status_samping)`
- `gerbang_log(pengurusan, dari, ke, waktu, bukti_id, disetujui_oleh)` — gerbang hanya naik bila ada bukti
- `bukti(id, jenis nota|skpd|billing|sspd|bukti_bayar|resi|surat, nomor, nominal, tanggal, file_sha256, path)`
- `spk(id, tahun, wilayah, sumber_file_sha256, baris)`; `run(...)`

Aturan: transisi gerbang divalidasi kode (tidak bisa loncat tanpa bukti gerbang sebelumnya kecuali dicatat sebagai pengecualian berpersetujuan).

## 7. Tahapan (satu agen per tahap, masing-masing selesai dan teruji)
Setiap tahap: kartu peran + crate + perintah CLI + tes dengan data asli + RunRecord. Tahap berikutnya baru mulai setelah tahap sebelumnya PASS dan Anda menerimanya.

| Tahap | Agen | Perintah utama | Penerimaan (data asli) |
|---|---|---|---|
| 1 | Tax.Core + Tax.Data | `atax core putuskan`, `atax data init`, `atax data impor base.xlsx`, `atax data ekspor` | Impor `Base Data Pajak Reklame Alfamart 2026.xlsx`: 83 toko, 226 objek, 155 foto masuk tanpa kehilangan; ekspor ulang identik per baris; tes transisi gerbang menolak loncatan tanpa bukti |
| 2 | Tax.SPK | `atax spk impor p2026.xlsx`, `atax spk cocokkan` | 284 baris SPK 2025/2026 terbaca; warna baris hijau/kuning/merah terpetakan ke gerbang; laporan objek SPK-tanpa-data dan data-tanpa-SPK (R632/R747, Barru R918/R919/Tanete muncul) |
| 3 | Tax.Bayar | `atax bayar hitung --wilayah BRU`, `atax bayar denda` | Total Barru = **Rp 4.660.875**; selisih vs Bapenda Rp 1.215.000 dilaporkan SELISIH, bukan ditutup; aturan denda tersimpan dengan status "belum dikonfirmasi" |
| 4 | Tax.Surat | `atax surat buat --spk ... --kab BRU` | Surat dari template `panjang_2526.docx`, `pindah.docx`, `denda.docx` keluar dengan lampiran per objek; dibandingkan dengan surat lama: isi sama, format tak rusak di Word/LibreOffice |
| 5 | Tax.Monitor + Tax.QA | `atax monitor jatuh-tempo`, `atax qa periksa` | Daftar objek jatuh tempo 30/14/7 hari; objek melewati 14 hari ditandai; QA menemukan 21 grup foto duplikat dan objek tanpa bukti yang sudah kita ketahui |
| 6 | Tax.Arsip + Tax.Bapenda + Tax.Tagih + Tax.Audit | `atax arsip manifest`, `atax bapenda rute`, `atax tagih rekap 2026` | Manifest nama file sesuai konvensi `R511-PS_FOTO_...`; rute Makassar sesuai Perwali 23/2024; rekap tahunan per wilayah sama dengan jumlah SSPD |
| 7 | atax-web | `atax web` | BLOCKED sampai pemilik memilih host; butuh login dan backup harian |

## 8. Pengujian
- Data asli disalin ke `tests/fixtures/` hanya yang tidak memuat data pribadi; sisanya dibaca dari path lokal dan tes ditandai `#[ignore]` bila file tak ada.
- Setiap aturan hitung punya tes dengan angka nota asli. Tes yang gagal tidak boleh diubah targetnya untuk lulus (Seeds runtime contract).
- `cargo test` + `cargo clippy` harus bersih sebelum tahap dinyatakan PASS.

## 9. Diputuskan oleh pemilik
- Bangun dengan Rust dari awal, berlaku di semua perangkat.
- Keputusan pakai kerangka Tax.Core; kerja agen rinci dan bertahap.

## 10. Keputusan saya (bisa dikoreksi)
- Pendekatan B; SQLite; uang `i64` rupiah; satu agen per tahap; urutan tahap di §7.
- Surat dibuat dengan mengisi template .docx yang sudah ada (bukan membuat dari nol), agar format tiap kabupaten terjaga.
- Program tidak menulis ke Google Drive pada tahap ini; Tax.Arsip hanya menghasilkan manifest.

## 11. Terbuka (BLOCKED sampai ada bukti)
- Rumus tarif selain Barru — butuh contoh nota per wilayah saat tahap 3 menyentuh wilayah itu.
- Aturan denda per wilayah (1%/bulan maks 24 bulan vs batas 10%).
- Kode toko Nganro Mart Tanete; penjelasan selisih Barru.
- Host server web (tahap 7).

## 12. Sumber yang dipakai ulang per agen (riset 4 Des 2026)
Keputusan Tax.Core: agen/skill dari luar diperlakukan sebagai **bahan referensi, bukan dipasang utuh**. Koleksi publik (mis. VoltAgent, MIT) menyatakan isinya tidak diaudit, dan runtime contract Seeds menetapkan isi luar sebagai bukti, bukan wewenang. Polanya disalin ke kartu peran setelah ditinjau. Skill bawaan sesi dan crate Rust yang teruji dipakai langsung.

| Agen | Dipakai langsung | Referensi pola (ditinjau dulu) |
|---|---|---|
| Pilar (Tax.Core) | superpowers: writing-plans, executing-plans | VoltAgent `multi-agent-coordinator`, `agent-organizer` |
| Speleo (Tax.Audit) | subagent konteks baru (tanpa melihat proses) | VoltAgent `compliance-auditor` |
| Kalsit (Tax.QA) | skill `data:validate-data`, `superpowers:verification-before-completion` | VoltAgent `qa-expert` |
| Tetes (Tax.Monitor) | tugas terjadwal sesi (scheduled tasks), `productivity:task-management` | VoltAgent `project-manager` |
| Ponor (Tax.SPK) | skill `xlsx`; crate `calamine` | — |
| Stalagmit (Tax.Data) | crate `rusqlite`, `calamine`, `rust_xlsxwriter` | VoltAgent `sql-pro`, `rust-engineer` (untuk pembangunan) |
| Prasasti (Tax.Surat) | skill `docx`; crate `docx-template` (MIT) atau `docxide-template` (MIT) — dipilih saat tahap 4 lewat uji pada template asli | — |
| Titian (Tax.Bapenda) | pencarian web + JDIH daerah | VoltAgent `legal-advisor`, `research-analyst` |
| Mata Air (Tax.Bayar) | skill `pdf` (baca nota) | — (logika tarif/denda dibangun sendiri) |
| Muara (Tax.Tagih) | skill `small-business:invoice-chase`, `xlsx`, `docx` | — |
| Leang (Tax.Arsip) | skill `google-workspace` + konektor Google Drive | — |

Tidak ditemukan aplikasi open-source khusus pajak reklame daerah; aturan tarif, denda, dan format surat per kabupaten tetap dibangun sendiri dari dokumen asli.
