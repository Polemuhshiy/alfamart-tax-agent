#![allow(dead_code)]
use atax_core::Gerbang;
use atax_data::Db;
use chrono::NaiveDate;
use rust_xlsxwriter::{ExcelDateTime, Format, Workbook};
use std::path::{Path, PathBuf};

pub fn db_baru(d: &Path) -> Db {
    Db::buka(&d.join(format!("{}.db", atax_core::id_baru("DB")))).unwrap()
}

/// Fixture sintetis berformat sama dengan base data asli.
pub fn buat_fixture(dir: &Path) -> PathBuf {
    let p = dir.join("fixture.xlsx");
    let mut wb = Workbook::new();
    let tgl = Format::new().set_num_format("yyyy-mm-dd");

    let ws = wb.add_worksheet().set_name("Wilayah").unwrap();
    for (c, h) in ["Kode Wilayah", "Nama", "Instansi", "Telepon", "No. Rekening Kas Daerah", "Tarif Denda per Bulan", "Maks Bulan Denda", "Batas Denda (% pokok)"].iter().enumerate() {
        ws.write(0, c as u16, *h).unwrap();
    }
    ws.write_row(1, 0, ["MKS", "Kota Makassar", "Bapenda", "0811-000", "999-000"]).unwrap();
    ws.write(1, 5, 0.01).unwrap();
    ws.write(1, 6, 24).unwrap();
    ws.write_row(2, 0, ["BRU", "Kabupaten Barru", "Bapenda", "0812-000", "126-000"]).unwrap();

    let ws = wb.add_worksheet().set_name("Toko").unwrap();
    ws.write_row(0, 0, ["Kode Toko", "Nama Toko", "Alamat", "Kode Wilayah", "Status Toko"]).unwrap();
    ws.write_row(1, 0, ["R157", "SUDIANG", "JL. A", "MKS", "aktif"]).unwrap();
    ws.write_row(2, 0, ["R375", "TELLO", "JL. B", "MKS", "aktif"]).unwrap();
    ws.write_row(3, 0, ["R511", "ANTANG", "JL. C", "MKS", "aktif"]).unwrap();

    let ws = wb.add_worksheet().set_name("Objek").unwrap();
    ws.write_row(0, 0, ["ID Objek", "Kode Toko", "Kode Jenis", "Lebar (cm)", "Tinggi (cm)", "Muka", "Luas per Muka (m²)", "Jenis Reklame (teks sumber)", "Ukuran di Nota Bapenda", "Selisih Ukuran", "Masa Berlaku Awal", "Masa Berlaku Akhir", "Bulan Jatuh Tempo", "Status Objek"]).unwrap();
    // R157-BB: tinggi float jelek, tanggal sebagai datetime
    ws.write_row(1, 0, ["R157-BB", "R157", "BB"]).unwrap();
    ws.write(1, 3, 230).unwrap();
    ws.write(1, 4, 980.0000000000001).unwrap();
    ws.write(1, 5, 1).unwrap();
    ws.write_formula(1, 6, "=D2*E2/10000").unwrap(); // rumus tanpa nilai tersimpan
    ws.write_datetime_with_format(1, 11, ExcelDateTime::from_ymd(2025, 10, 19).unwrap(), &tgl).unwrap();
    ws.write(1, 13, "aktif").unwrap();
    // R375-BB: tanggal sebagai serial Excel polos
    ws.write_row(2, 0, ["R375-BB", "R375", "BB"]).unwrap();
    ws.write(2, 3, 400).unwrap();
    ws.write(2, 4, 920).unwrap();
    ws.write(2, 5, 1).unwrap();
    ws.write(2, 11, 45949).unwrap();
    // R511-RT: tanggal sebagai teks
    ws.write_row(3, 0, ["R511-RT", "R511", "RT"]).unwrap();
    ws.write(3, 3, 155).unwrap();
    ws.write(3, 4, 240).unwrap();
    ws.write(3, 5, 1).unwrap();
    ws.write(3, 11, "2025-08-01").unwrap();
    // R999-PS: toko tidak terdaftar
    ws.write_row(4, 0, ["R999-PS", "R999", "PS"]).unwrap();
    // R511-PS: normal
    ws.write_row(5, 0, ["R511-PS", "R511", "PS"]).unwrap();
    ws.write(5, 3, 155).unwrap();
    ws.write(5, 4, 240).unwrap();
    ws.write(5, 5, 2).unwrap();

    let ws = wb.add_worksheet().set_name("Foto").unwrap();
    ws.write_row(0, 0, ["ID Objek", "Nama File", "Tanggal Foto", "Sumber", "Ukuran Terukur", "Kondisi / Catatan", "Status Foto"]).unwrap();
    ws.write_row(1, 0, ["R157-BB", "R157-BB_FOTO_2026-09-14.jpg", "2026-09-14", "lampiran", "", "resolusi rendah", "perlu diperbarui"]).unwrap();
    ws.write_row(2, 0, ["R375-BB", "R375-BB_FOTO_2026-09-14.jpg", "2026-09-14", "lampiran", "", "", "ok"]).unwrap();

    let ws = wb.add_worksheet().set_name("Siklus").unwrap();
    ws.write_row(0, 0, ["ID Siklus", "ID Objek", "No. SPK", "Periode", "Jenis Pengurusan", "No. / File Surat Permohonan", "Tgl Surat", "No. REG Nota", "Pajak Pokok (Rp)", "No. SKPD", "Kode Billing", "Tgl Ketetapan", "Jatuh Tempo", "Hari ke Jatuh Tempo", "Status Siklus", "Catatan", "Tgl SPK Diterima"]).unwrap();
    ws.write_row(1, 0, ["R157-BB/2024-2025", "R157-BB", "", "2024-2025", "PJG"]).unwrap();
    ws.write(1, 14, "Surat dibuat").unwrap();
    ws.write_row(2, 0, ["R375-BB/2024-2025", "R375-BB", "", "2024-2025", "PJG + PBR"]).unwrap();
    ws.write(2, 14, "Surat dibuat").unwrap();
    ws.write_row(3, 0, ["R511-RT/2024-2025", "R511-RT", "", "2024-2025", "PJG"]).unwrap();
    ws.write(3, 14, "Lunas?").unwrap();

    wb.save(&p).unwrap();
    p
}

pub fn hitung(db: &Db, t: &str) -> i64 {
    db.hitung(t).unwrap()
}
pub fn tinggi(db: &Db, id: &str) -> i64 {
    db.conn().query_row("SELECT tinggi_cm FROM objek WHERE id=?1", [id], |r| r.get(0)).unwrap()
}
pub fn masa_akhir(db: &Db, id: &str) -> Option<NaiveDate> {
    let s: Option<String> = db.conn().query_row("SELECT masa_akhir FROM objek WHERE id=?1", [id], |r| r.get(0)).unwrap();
    s.map(|x| NaiveDate::parse_from_str(&x, "%Y-%m-%d").unwrap())
}
pub fn gerbang_terakhir(db: &Db, id: &str) -> Option<Gerbang> {
    db.gerbang_terakhir(id).unwrap()
}
pub fn kolom_ada(db: &Db, tabel: &str, kolom: &str) -> bool {
    let mut st = db.conn().prepare(&format!("PRAGMA table_info({tabel})")).unwrap();
    let nama: Vec<String> = st.query_map([], |r| r.get(1)).unwrap().map(|x| x.unwrap()).collect();
    nama.iter().any(|n| n == kolom)
}
