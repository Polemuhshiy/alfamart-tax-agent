//! Skema SQLite: satu catatan kanonik.
use rusqlite::Connection;

pub const VERSI_SKEMA: i64 = 1;

pub const DDL: &str = r#"
CREATE TABLE IF NOT EXISTS klien(
  kode TEXT PRIMARY KEY, nama TEXT NOT NULL, entitas_legal_vendor TEXT);
CREATE TABLE IF NOT EXISTS wilayah(
  kode TEXT PRIMARY KEY, nama TEXT NOT NULL, provinsi TEXT,
  tarif_denda_bulan REAL, maks_bulan_denda INTEGER, batas_denda_persen REAL);
CREATE TABLE IF NOT EXISTS toko(
  kode TEXT PRIMARY KEY,
  klien TEXT NOT NULL REFERENCES klien(kode),
  nama TEXT, alamat TEXT,
  wilayah TEXT REFERENCES wilayah(kode),
  status TEXT);
CREATE TABLE IF NOT EXISTS objek(
  id TEXT PRIMARY KEY,
  toko TEXT NOT NULL REFERENCES toko(kode),
  jenis TEXT NOT NULL,
  lebar_cm INTEGER, tinggi_cm INTEGER, muka INTEGER,
  teks_sumber TEXT, ukuran_nota TEXT,
  masa_awal TEXT, masa_akhir TEXT, status TEXT,
  tgl_tutup TEXT, no_surat_tutup TEXT, catatan TEXT);
CREATE TABLE IF NOT EXISTS foto(
  objek TEXT NOT NULL REFERENCES objek(id),
  nama_file TEXT NOT NULL,
  tanggal TEXT, sumber TEXT, kondisi TEXT, status TEXT,
  PRIMARY KEY(objek, nama_file));
CREATE TABLE IF NOT EXISTS spk(
  id TEXT PRIMARY KEY, tahun INTEGER, wilayah TEXT, sumber_file TEXT, sumber_sha256 TEXT);
CREATE TABLE IF NOT EXISTS pengurusan(
  id TEXT PRIMARY KEY,
  objek TEXT NOT NULL REFERENCES objek(id),
  periode TEXT, jenis TEXT NOT NULL,
  spk_id TEXT REFERENCES spk(id),
  tgl_spk_diterima TEXT, status_samping TEXT, catatan TEXT,
  no_surat TEXT, no_reg_nota TEXT, no_skpd TEXT, kode_billing TEXT);
CREATE TABLE IF NOT EXISTS bukti(
  id TEXT PRIMARY KEY, jenis TEXT NOT NULL, nomor TEXT NOT NULL,
  nominal INTEGER, tanggal TEXT, file_sha256 TEXT, path TEXT);
CREATE TABLE IF NOT EXISTS gerbang_log(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  pengurusan TEXT NOT NULL REFERENCES pengurusan(id),
  dari TEXT, ke TEXT NOT NULL, waktu TEXT NOT NULL,
  bukti_jenis TEXT, bukti_nomor TEXT, bukti_sha256 TEXT,
  disetujui_oleh TEXT, tgl_persetujuan TEXT,
  sumber TEXT NOT NULL DEFAULT 'atax');
CREATE TABLE IF NOT EXISTS run(
  id TEXT PRIMARY KEY, waktu TEXT NOT NULL, agen TEXT NOT NULL,
  verdict TEXT NOT NULL, json TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS keputusan(
  id TEXT PRIMARY KEY, waktu TEXT NOT NULL, judul TEXT NOT NULL,
  start TEXT, finish TEXT, bukti TEXT, alternatif TEXT, countermodel TEXT,
  verdict TEXT NOT NULL, disetujui_oleh TEXT, hasil_teramati TEXT);
CREATE TABLE IF NOT EXISTS pelajaran(
  id TEXT PRIMARY KEY, keputusan_id TEXT REFERENCES keputusan(id),
  observasi TEXT, bukti TEXT, lingkup TEXT, usulan_aturan TEXT,
  counterexample TEXT, kasus_regresi TEXT, status TEXT NOT NULL);
"#;

pub fn pasang(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch("PRAGMA foreign_keys=ON;")?;
    conn.execute_batch(DDL)?;
    conn.pragma_update(None, "user_version", VERSI_SKEMA)?;
    Ok(())
}
