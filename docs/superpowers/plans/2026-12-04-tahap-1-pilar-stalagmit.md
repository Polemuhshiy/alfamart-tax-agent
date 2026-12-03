# Tahap 1 — Pilar (Tax.Core) + Stalagmit (Tax.Data) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Inti Rust `atax` dengan Pilar (tipe bersama, gerbang T0–T9, run record, register keputusan) dan Stalagmit (SQLite, impor base data xlsx, ekspor xlsx), dipakai lewat CLI.

**Architecture:** Cargo workspace. `atax-core` murni (tanpa I/O). `atax-data` memegang SQLite dan xlsx. `atax-cli` membungkus keduanya jadi biner `atax`. Setiap perintah mencetak RunRecord.

**Tech Stack:** Rust stable (cargo 1.97), rusqlite (feature `bundled`), calamine (baca xlsx/xls), rust_xlsxwriter (ekspor), clap (derive), serde + serde_json, chrono, sha2, thiserror, anyhow (hanya di CLI), tempfile (dev).

**Spec:** `docs/specs/2026-12-04-alfamart-tax-agent-rust-design.md`

## Global Constraints
- Uang = `i64` rupiah bulat. Tidak ada float untuk uang.
- Ukuran reklame = `i64` cm, dibulatkan dari nilai xlsx (980.0000000000001 → 980).
- Waktu dicatat WITA (UTC+08:00, `chrono::FixedOffset::east_opt(8*3600)`).
- Satu file database `atax.db`; xlsx bukan sumber kebenaran setelah impor.
- Gerbang hanya naik satu langkah dan dari T3 ke atas wajib bukti; ke T6 ke atas wajib `disetujui_oleh` (nama + tanggal).
- Status: PASS, FAIL, BLOCKED, NOT RUN, CONDITIONAL, N/A (N/A wajib alasan).
- Kode agen `Tax.Core`, `Tax.Data`; nama tampilan Pilar, Stalagmit.
- Tidak ada data kontak/rekening di `tests/fixtures`. Data asli hanya dibaca dari path lokal (env `ATAX_BASE_XLSX`).
- Teks keluaran untuk pengguna dalam Bahasa Indonesia.

## Review Focus
1. Sel rumus tanpa nilai tersimpan (base data dibuat openpyxl) → dibaca kosong, kolom turunan (luas, bulan jatuh tempo, kode wilayah objek) dihitung Rust, bukan error.
2. Objek yang kode tokonya tidak ada di sheet Toko → baris ditolak dan dilaporkan (verdict FAIL per baris), impor lainnya tetap jalan.
3. Impor diulang dengan file yang sama → tidak ada duplikat; jumlah tetap 83/226/155.
4. Tanggal sebagai teks `2026-09-14`, sebagai serial Excel, atau sebagai datetime → semua terbaca sama.
5. Status siklus berlabel tak dikenal → tidak ditebak; dicatat BLOCKED dengan label aslinya.

---

### Task 1: Workspace + tipe dasar Pilar

**Files:**
- Create: `Cargo.toml` (workspace: `crates/atax-core`, `crates/atax-data`, `crates/atax-cli`)
- Create: `crates/atax-core/Cargo.toml`, `crates/atax-core/src/lib.rs`, `crates/atax-core/src/tipe.rs`, `crates/atax-core/src/gerbang.rs`
- Test: `crates/atax-core/tests/tipe.rs`

**Interfaces:**
- Produces:
  - `enum Jenis { PS, SS, BS, BB, RT, NP }` dengan `FromStr`/`Display` dua huruf.
  - `enum JenisPengurusan { PJG, PBR, PDH, TTP, TTK, DND }` dengan `FromStr`/`Display`; `FromStr` menerima `"PJG + PBR"`? Tidak — kombinasi ditolak (`Err`).
  - `struct ObjekId { toko: String, jenis: Jenis, urut: Option<u32> }`; `FromStr` untuk `R157-BB`, `R511-PS-2`, `X-BRU-01-SS`; `Display` kebalikannya.
  - `enum Gerbang { T0..=T9 }` (`T0` SpkDiterima … `T9` Selesai) dengan `fn dari_label(&str) -> Option<Gerbang>`, `fn label(&self) -> &'static str`, `fn indeks(&self) -> u8`.
  - `enum StatusSamping { Selisih, Tertahan, Batal }` dengan `dari_label`.
  - `enum Verdict { Pass, Fail, Blocked, NotRun, Conditional(String), NA(String) }`, `Display` → `PASS`, `FAIL`, `BLOCKED`, `NOT RUN`, `CONDITIONAL: …`, `N/A: …`.

Label gerbang (persis, cocok tidak peka huruf besar/spasi): T0 `SPK diterima`, T1 `Dicocokkan`, T2 `Surat dibuat`, T3 `Diajukan`, T4 `Nota terbit`, T5 `SKPD + billing`, T6 `Dibayar`, T7 `SSPD diterima`, T8 `Berkas dikirim`, T9 `Selesai`. Samping: `Selisih`, `Tertahan`, `Batal`.

- [ ] **Step 1: Tulis tes gagal**
```rust
#[test] fn objek_id_bolak_balik() {
    for s in ["R157-BB", "R511-PS-2", "X-BRU-01-SS"] { assert_eq!(s.parse::<ObjekId>().unwrap().to_string(), s); }
    assert_eq!("R157-BB".parse::<ObjekId>().unwrap().toko, "R157");
    assert!("R157-ZZ".parse::<ObjekId>().is_err());
}
#[test] fn label_gerbang() {
    assert_eq!(Gerbang::dari_label("surat  dibuat"), Some(Gerbang::T2));
    assert_eq!(Gerbang::dari_label("SKPD + billing"), Some(Gerbang::T5));
    assert_eq!(Gerbang::dari_label("Lunas?"), None);
    assert_eq!(StatusSamping::dari_label("Selisih"), Some(StatusSamping::Selisih));
}
#[test] fn pengurusan_kombinasi_ditolak() { assert!("PJG + PBR".parse::<JenisPengurusan>().is_err()); }
#[test] fn verdict_teks() { assert_eq!(Verdict::NotRun.to_string(), "NOT RUN"); assert_eq!(Verdict::NA("bukan Makassar".into()).to_string(), "N/A: bukan Makassar"); }
```
- [ ] **Step 2:** `cargo test -p atax-core` → FAIL (tipe belum ada).
- [ ] **Step 3:** Implementasikan tipe di `tipe.rs` dan `gerbang.rs`; normalisasi label: trim, huruf kecil, spasi ganda jadi satu.
- [ ] **Step 4:** `cargo test -p atax-core` → PASS; `cargo clippy -p atax-core -- -D warnings` bersih.
- [ ] **Step 5:** Commit `feat(core): tipe dasar Pilar`.

### Task 2: Aturan transisi gerbang

**Files:**
- Modify: `crates/atax-core/src/gerbang.rs`
- Test: `crates/atax-core/tests/transisi.rs`

**Interfaces:**
- Consumes: `Gerbang` (Task 1).
- Produces:
  - `struct BuktiRef { jenis: String, nomor: String }`
  - `struct Persetujuan { oleh: String, tanggal: chrono::NaiveDate }`
  - `fn periksa_transisi(dari: Option<Gerbang>, ke: Gerbang, bukti: Option<&BuktiRef>, setuju: Option<&Persetujuan>) -> Result<(), TolakTransisi>`
  - `enum TolakTransisi { Loncat { dari: Option<Gerbang>, ke: Gerbang }, Mundur, TanpaBukti(Gerbang), TanpaPersetujuan(Gerbang) }` dengan pesan Indonesia.

Aturan: `dari=None` hanya boleh ke T0. Hanya naik tepat satu. Ke ≥T3 wajib bukti. Ke ≥T6 wajib persetujuan.

- [ ] **Step 1: Tes gagal**
```rust
#[test] fn awal_hanya_t0() { assert!(periksa_transisi(None, Gerbang::T0, None, None).is_ok()); assert!(matches!(periksa_transisi(None, Gerbang::T2, None, None), Err(TolakTransisi::Loncat{..}))); }
#[test] fn tidak_boleh_loncat() { assert!(matches!(periksa_transisi(Some(Gerbang::T2), Gerbang::T4, Some(&b()), None), Err(TolakTransisi::Loncat{..}))); }
#[test] fn mundur_ditolak() { assert!(matches!(periksa_transisi(Some(Gerbang::T4), Gerbang::T3, Some(&b()), None), Err(TolakTransisi::Mundur))); }
#[test] fn t3_wajib_bukti() { assert!(matches!(periksa_transisi(Some(Gerbang::T2), Gerbang::T3, None, None), Err(TolakTransisi::TanpaBukti(Gerbang::T3)))); }
#[test] fn t6_wajib_persetujuan() {
    assert!(matches!(periksa_transisi(Some(Gerbang::T5), Gerbang::T6, Some(&b()), None), Err(TolakTransisi::TanpaPersetujuan(Gerbang::T6))));
    assert!(periksa_transisi(Some(Gerbang::T5), Gerbang::T6, Some(&b()), Some(&s())).is_ok());
}
```
(`b()` dan `s()` helper di file tes.)
- [ ] **Step 2:** `cargo test -p atax-core --test transisi` → FAIL.
- [ ] **Step 3:** Implementasikan `periksa_transisi`.
- [ ] **Step 4:** Tes → PASS.
- [ ] **Step 5:** Commit `feat(core): aturan transisi gerbang`.

### Task 3: RunRecord, catatan keputusan, pelajaran

**Files:**
- Create: `crates/atax-core/src/run.rs`, `crates/atax-core/src/keputusan.rs`
- Test: `crates/atax-core/tests/run.rs`

**Interfaces:**
- Consumes: `Verdict`.
- Produces:
  - `fn sekarang_wita() -> chrono::DateTime<FixedOffset>`
  - `struct Cek { nama: String, diharapkan: String, teramati: String, verdict: Verdict }`
  - `struct RunRecord { id: String, waktu: DateTime<FixedOffset>, agen_utama: String, agen_pendukung: Vec<String>, input: Vec<(String, String)> /* path, sha256 */, cek: Vec<Cek>, langkah_berikut: String, pemilik_langkah: String }`; `fn baru(agen_utama: &str) -> RunRecord` (id = `RUN-YYYYMMDD-HHMMSS-<4 hex>`), `fn verdict_akhir(&self) -> Verdict` (FAIL jika ada FAIL; lalu BLOCKED; lalu NOT RUN; PASS jika semua PASS/N/A; tanpa cek → NOT RUN), `fn ringkasan(&self) -> String` (Bahasa Indonesia, satu baris per cek). Derive `Serialize`.
  - `struct Keputusan { id: String, waktu, judul: String, start: String, finish: String, bukti: String, alternatif: String, countermodel: String, verdict: Verdict, disetujui_oleh: Option<String>, hasil_teramati: Option<String> }`
  - `struct Pelajaran { id: String, keputusan_id: String, observasi: String, bukti: String, lingkup: String, usulan_aturan: String, counterexample: String, kasus_regresi: String, status: StatusPelajaran }`; `enum StatusPelajaran { Usulan, Terverifikasi, Dipromosikan, Ditolak }`.
  - `fn sha256_file(path: &Path) -> io::Result<String>` (hex kecil).

- [ ] **Step 1: Tes gagal**
```rust
#[test] fn verdict_akhir_urutan() {
    let mut r = RunRecord::baru("Tax.Data");
    assert_eq!(r.verdict_akhir(), Verdict::NotRun);
    r.cek.push(cek(Verdict::Pass)); r.cek.push(cek(Verdict::Blocked));
    assert_eq!(r.verdict_akhir(), Verdict::Blocked);
    r.cek.push(cek(Verdict::Fail)); assert_eq!(r.verdict_akhir(), Verdict::Fail);
}
#[test] fn waktu_wita() { assert_eq!(sekarang_wita().offset().local_minus_utc(), 8 * 3600); }
#[test] fn id_run_format() { assert!(RunRecord::baru("Tax.Core").id.starts_with("RUN-")); }
#[test] fn ringkasan_memuat_agen_dan_verdict() { let mut r = RunRecord::baru("Tax.Data"); r.cek.push(cek(Verdict::Pass)); let t = r.ringkasan(); assert!(t.contains("Tax.Data") && t.contains("PASS")); }
```
- [ ] **Step 2:** Tes → FAIL.
- [ ] **Step 3:** Implementasi; id acak dari 2 byte `sha2` atas waktu+counter (tanpa crate rand).
- [ ] **Step 4:** Tes → PASS.
- [ ] **Step 5:** Commit `feat(core): run record dan register keputusan`.

### Task 4: Skema SQLite Stalagmit

**Files:**
- Create: `crates/atax-data/Cargo.toml`, `crates/atax-data/src/lib.rs`, `crates/atax-data/src/skema.rs`, `crates/atax-data/src/simpan.rs`
- Test: `crates/atax-data/tests/skema.rs`

**Interfaces:**
- Consumes: semua tipe Task 1–3.
- Produces:
  - `struct Db(rusqlite::Connection)`; `fn buka(path: &Path) -> Result<Db>` (buat tabel bila belum ada, `PRAGMA foreign_keys=ON`, versi skema di `PRAGMA user_version = 1`).
  - Tabel (kolom sesuai spec §6): `klien`, `wilayah`, `toko`, `objek`, `foto`, `pengurusan`, `gerbang_log`, `bukti`, `spk`, `run`, `keputusan`, `pelajaran`. `toko.klien` FK ke `klien`; `objek.toko` FK ke `toko`; `pengurusan.objek` FK ke `objek`.
  - `fn naikkan_gerbang(&mut self, pengurusan_id: &str, ke: Gerbang, bukti: Option<&BuktiRef>, setuju: Option<&Persetujuan>) -> Result<()>` — membaca gerbang terakhir, memanggil `periksa_transisi`, menulis `gerbang_log` dalam satu transaksi.
  - `fn simpan_run(&self, r: &RunRecord) -> Result<()>`, `fn simpan_keputusan(&self, k: &Keputusan) -> Result<()>`, `fn simpan_pelajaran(&self, p: &Pelajaran) -> Result<()>`, `fn daftar_keputusan(&self) -> Result<Vec<Keputusan>>`.
  - `enum DataError` (thiserror) membungkus rusqlite, calamine, io, `TolakTransisi`.

- [ ] **Step 1: Tes gagal** (pakai `tempfile`)
```rust
#[test] fn buka_dua_kali_aman() { let d = tmp(); Db::buka(&d).unwrap(); Db::buka(&d).unwrap(); }
#[test] fn objek_tanpa_toko_ditolak() { let db = db_baru(); assert!(db.0.execute("INSERT INTO objek(id,toko,jenis) VALUES('R999-PS','R999','PS')", []).is_err()); }
#[test] fn gerbang_loncat_ditolak_dan_tidak_tercatat() {
    let mut db = db_dengan_satu_pengurusan(); // T0 sudah tercatat
    assert!(db.naikkan_gerbang("P1", Gerbang::T2, None, None).is_err());
    assert_eq!(jumlah_log(&db, "P1"), 1);
}
#[test] fn keputusan_tersimpan_dan_terbaca() { let db = db_baru(); db.simpan_keputusan(&contoh_keputusan()).unwrap(); assert_eq!(db.daftar_keputusan().unwrap().len(), 1); }
```
- [ ] **Step 2:** `cargo test -p atax-data --test skema` → FAIL.
- [ ] **Step 3:** Implementasi skema dan fungsi; `Verdict` disimpan sebagai teks `Display`.
- [ ] **Step 4:** Tes → PASS.
- [ ] **Step 5:** Commit `feat(data): skema SQLite Stalagmit`.

### Task 5: Impor base data xlsx

**Files:**
- Create: `crates/atax-data/src/impor.rs`, `crates/atax-data/tests/fixtures/buat_fixture.rs` (helper dev yang menulis xlsx sintetis dengan rust_xlsxwriter)
- Test: `crates/atax-data/tests/impor.rs`

**Interfaces:**
- Consumes: `Db` (Task 4), `RunRecord`, `Cek`.
- Produces: `fn impor_base(db: &mut Db, path: &Path, klien: &str) -> Result<RunRecord>`.

Perilaku:
- Kolom dibaca **berdasarkan judul header**, bukan posisi. Judul yang dipakai: Wilayah `Kode Wilayah`, `Nama`, `Tarif Denda per Bulan`, `Maks Bulan Denda`, `Batas Denda (% pokok)`; Toko `Kode Toko`, `Nama Toko`, `Alamat`, `Kode Wilayah`, `Status Toko`; Objek `ID Objek`, `Kode Toko`, `Kode Jenis`, `Lebar (cm)`, `Tinggi (cm)`, `Muka`, `Masa Berlaku Awal`, `Masa Berlaku Akhir`, `Status Objek`; Foto `ID Objek`, `Nama File`, `Tanggal Foto`, `Sumber`, `Kondisi / Catatan`, `Status Foto`; Siklus `ID Siklus`, `ID Objek`, `Periode`, `Jenis Pengurusan`, `Status Siklus`, `Tgl SPK Diterima`.
- Kolom kontak/rekening di sheet Wilayah **tidak diimpor**.
- Sel rumus tanpa nilai → kosong. Ukuran dibulatkan ke cm terdekat. Tanggal: datetime, serial Excel, atau teks `YYYY-MM-DD`.
- Baris objek dengan toko tak dikenal → tidak disimpan; satu `Cek` FAIL per baris (nama `objek <ID>`, teramati `toko <kode> tidak ada`).
- Siklus: `Jenis Pengurusan` kombinasi atau tak dikenal → tidak disimpan, `Cek` BLOCKED. `Status Siklus` → `Gerbang::dari_label`; tak dikenal → BLOCKED dengan label asli. Gerbang awal disimpan sebagai satu entri `gerbang_log` bertanda `impor` (impor tidak melewati aturan naik-satu karena merekam keadaan lama; ditandai `sumber='impor'`).
- Upsert: impor ulang tidak menggandakan baris.
- RunRecord: `agen_utama="Tax.Data"`, input = path + sha256, cek jumlah per sheet (`teramati` = angka nyata) + cek per baris bermasalah.

- [ ] **Step 1: Tes gagal** (fixture sintetis — `Masa Berlaku Akhir` ditulis sebagai datetime untuk R157-BB, serial Excel untuk R375-BB, teks `2025-08-01` untuk R511-RT; 2 wilayah, 3 toko, 5 objek termasuk 1 dengan toko `R999`, ukuran `980.0000000000001`, 2 foto, 3 siklus: `Surat dibuat`, `PJG + PBR`, `Lunas?`)
```rust
#[test] fn impor_sintetis() {
    let (mut db, x) = siapkan();
    let r = impor_base(&mut db, &x, "ALFAMART").unwrap();
    assert_eq!(hitung(&db, "toko"), 3); assert_eq!(hitung(&db, "objek"), 4); assert_eq!(hitung(&db, "foto"), 2);
    assert_eq!(tinggi(&db, "R157-BB"), 980);
    assert!(r.cek.iter().any(|c| c.nama == "objek R999-PS" && c.verdict == Verdict::Fail));
    assert!(r.cek.iter().any(|c| c.teramati.contains("Lunas?") && c.verdict == Verdict::Blocked));
    assert_eq!(gerbang_terakhir(&db, "R157-BB/2024-2025"), Some(Gerbang::T2));
    // tanggal teks, serial Excel dan datetime di fixture terbaca sama
    assert_eq!(masa_akhir(&db, "R157-BB"), Some(NaiveDate::from_ymd_opt(2025,10,19).unwrap()));
    assert_eq!(masa_akhir(&db, "R375-BB"), Some(NaiveDate::from_ymd_opt(2025,10,19).unwrap()));
    assert_eq!(masa_akhir(&db, "R511-RT"), Some(NaiveDate::from_ymd_opt(2025,8,1).unwrap()));
}
#[test] fn impor_ulang_tanpa_duplikat() { let (mut db, x) = siapkan(); impor_base(&mut db, &x, "ALFAMART").unwrap(); impor_base(&mut db, &x, "ALFAMART").unwrap(); assert_eq!(hitung(&db, "objek"), 4); assert_eq!(hitung(&db, "gerbang_log"), 1); }
#[test] fn kontak_tidak_diimpor() { let (mut db, x) = siapkan(); impor_base(&mut db, &x, "ALFAMART").unwrap(); assert!(!kolom_ada(&db, "wilayah", "telepon")); }
#[test] #[ignore] fn impor_data_asli() {
    let p = std::env::var("ATAX_BASE_XLSX").expect("set ATAX_BASE_XLSX");
    let mut db = db_baru(); impor_base(&mut db, Path::new(&p), "ALFAMART").unwrap();
    assert_eq!(hitung(&db, "toko"), 83); assert_eq!(hitung(&db, "objek"), 226); assert_eq!(hitung(&db, "foto"), 155); assert_eq!(hitung(&db, "wilayah"), 14);
}
```
- [ ] **Step 2:** `cargo test -p atax-data --test impor` → FAIL.
- [ ] **Step 3:** Implementasi dengan `calamine::open_workbook_auto`.
- [ ] **Step 4:** `cargo test -p atax-data --test impor` → PASS; lalu `ATAX_BASE_XLSX="/home/claude/surat/Base Data Pajak Reklame Alfamart 2026.xlsx" cargo test -p atax-data --test impor -- --ignored` → PASS. Jika jumlah tidak cocok: hentikan, laporkan angka teramati (jangan ubah target).
- [ ] **Step 5:** Commit `feat(data): impor base data`.

### Task 6: Ekspor xlsx

**Files:**
- Create: `crates/atax-data/src/ekspor.rs`
- Test: `crates/atax-data/tests/ekspor.rs`

**Interfaces:**
- Consumes: `Db`, `impor_base`.
- Produces: `fn ekspor_xlsx(db: &Db, path: &Path) -> Result<RunRecord>` — sheet `Toko`, `Objek` (dengan kolom turunan `Luas per Muka (m²)` = lebar×tinggi/10000 dibulatkan 2 desimal sebagai teks, `Gerbang Terakhir`), `Foto`, `Siklus`, `Keputusan`. Header sama dengan judul impor agar ekspor bisa diimpor ulang.

- [ ] **Step 1: Tes gagal**
```rust
#[test] fn ekspor_lalu_impor_ulang_identik() {
    let (mut db, x) = siapkan(); impor_base(&mut db, &x, "ALFAMART").unwrap();
    let out = tmp_xlsx(); ekspor_xlsx(&db, &out).unwrap();
    let mut db2 = db_baru(); impor_base(&mut db2, &out, "ALFAMART").unwrap();
    assert_eq!(baris_objek(&db), baris_objek(&db2));
}
```
- [ ] **Step 2:** Tes → FAIL.
- [ ] **Step 3:** Implementasi dengan rust_xlsxwriter. Sheet `Wilayah` ikut diekspor hanya kolom yang diimpor.
- [ ] **Step 4:** Tes → PASS.
- [ ] **Step 5:** Commit `feat(data): ekspor xlsx`.

### Task 7: CLI `atax`

**Files:**
- Create: `crates/atax-cli/Cargo.toml`, `crates/atax-cli/src/main.rs`
- Test: `crates/atax-cli/tests/cli.rs` (jalankan biner via `std::process::Command` + `env!("CARGO_BIN_EXE_atax")`)

**Interfaces:**
- Consumes: semua fungsi publik Task 1–6.
- Produces perintah (opsi global `--db <path>` default `atax.db`, `--json`):
  - `atax data init`
  - `atax data impor <xlsx> [--klien ALFAMART]`
  - `atax data ekspor <xlsx>`
  - `atax data ringkas` (jumlah per tabel, per gerbang)
  - `atax siklus naik <pengurusan_id> <T3> [--bukti-jenis nota --bukti-nomor X] [--disetujui-oleh NAMA --tanggal YYYY-MM-DD]`
  - `atax core putuskan --judul ... --start ... --finish ... --bukti ... --alternatif ... --countermodel ... --verdict PASS [--disetujui-oleh NAMA]`
  - `atax core keputusan` (daftar)
  - `atax core pelajaran --keputusan K-... --observasi ... --bukti ... --lingkup ... --usulan ... --counterexample ... --regresi ...`
- Setiap perintah: simpan RunRecord ke DB, cetak `ringkasan()` (atau JSON). Kode keluar: 0 jika verdict akhir PASS/N/A/CONDITIONAL, 2 jika BLOCKED/NOT RUN, 1 jika FAIL.

- [ ] **Step 1: Tes gagal**
```rust
#[test] fn naik_tanpa_persetujuan_keluar_1() { let d = siap_db_t5(); let o = atax(&d, &["siklus","naik","P1","T6","--bukti-jenis","billing","--bukti-nomor","123"]); assert_eq!(o.status.code(), Some(1)); assert!(String::from_utf8_lossy(&o.stdout).contains("persetujuan")); }
#[test] fn putuskan_tercatat() { let d = tmpdb(); atax(&d, &["data","init"]); let o = atax(&d, &["core","putuskan","--judul","Uji","--start","a","--finish","b","--bukti","c","--alternatif","d","--countermodel","e","--verdict","PASS"]); assert!(o.status.success()); assert!(String::from_utf8_lossy(&atax(&d, &["core","keputusan"]).stdout).contains("Uji")); }
#[test] fn json_valid() { let d = tmpdb(); let o = atax(&d, &["--json","data","init"]); serde_json::from_slice::<serde_json::Value>(&o.stdout).unwrap(); }
```
- [ ] **Step 2:** `cargo test -p atax-cli` → FAIL.
- [ ] **Step 3:** Implementasi dengan clap derive.
- [ ] **Step 4:** `cargo test --workspace` dan `cargo clippy --workspace -- -D warnings` → bersih.
- [ ] **Step 5:** Commit `feat(cli): biner atax`.

### Task 8: Kartu peran, keputusan pertama, penerimaan tahap 1

**Files:**
- Create: `alfamart-tax-agent/agents/pilar.md`, `alfamart-tax-agent/agents/stalagmit.md`
- Modify: `alfamart-tax-agent/SKILL.md` (tabel routing: nama sandi, jabatan, status, kode agen, perintah CLI), `alfamart-tax-agent/agents/README.md`
- Create: `docs/runs/2026-12-04-tahap-1.md` (laporan run)

Format kartu peran mengikuti modul Seeds: `## Peran` (jabatan + status + lini), `## Input`, `## Prosedur` (termasuk perintah `atax` yang boleh dipakai), `## Output dan penerimaan`, `## Serah-terima`. Pilar: memimpin, membagi tugas, mencatat setiap persetujuan dengan `atax core putuskan`, menulis pelajaran setelah hasil terbukti. Stalagmit: satu-satunya agen yang menulis tabel master (`klien`, `wilayah`, `toko`, `objek`, `foto`); hanya lewat `atax data impor`.

- [ ] **Step 1:** Tulis kedua kartu dan perbarui SKILL.md.
- [ ] **Step 2:** Bangun `cargo build --release`; `atax data init`; `atax data impor "/home/claude/surat/Base Data Pajak Reklame Alfamart 2026.xlsx"` → cek: 83 toko, 226 objek, 155 foto, 14 wilayah; catat jumlah siklus yang tersimpan dan yang BLOCKED apa adanya.
- [ ] **Step 3:** Catat keputusan pertama: `atax core putuskan --judul "Persetujuan desain dan struktur Karst Timur" --disetujui-oleh "Managing Partner" --verdict PASS ...` (START/FINISH/alternatif/countermodel diambil dari spec §4 dan §4a).
- [ ] **Step 4:** Ekspor `atax data ekspor tahap1.xlsx`, buka dengan LibreOffice headless (`soffice --headless --convert-to csv`) untuk memastikan file tidak rusak.
- [ ] **Step 5:** Tulis `docs/runs/2026-12-04-tahap-1.md` sesuai run contract (verdict per cek, angka teramati, langkah berikut: Tahap 2 Ponor). Kemas ulang `alfamart-tax-agent.skill`. Commit `docs: penerimaan tahap 1`.
