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

/// Fixture untuk temuan audit: data salah dan gerbang tinggi.
pub fn buat_fixture_audit(dir: &Path, status_r919: &str) -> PathBuf {
    let p = dir.join(format!("audit-{}.xlsx", status_r919.replace(' ', "_").replace('+', "")));
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet().set_name("Wilayah").unwrap();
    ws.write_row(0, 0, ["Kode Wilayah", "Nama"]).unwrap();
    ws.write_row(1, 0, ["BRU", "Kabupaten Barru"]).unwrap();
    let ws = wb.add_worksheet().set_name("Toko").unwrap();
    ws.write_row(0, 0, ["Kode Toko", "Nama Toko", "Alamat", "Kode Wilayah", "Status Toko"]).unwrap();
    for (i, k) in ["R157", "R375", "R919", "R900"].iter().enumerate() {
        ws.write_row(i as u32 + 1, 0, [*k, "TOKO", "JL", "BRU", "aktif"]).unwrap();
    }
    let ws = wb.add_worksheet().set_name("Objek").unwrap();
    ws.write_row(0, 0, ["ID Objek", "Kode Toko", "Kode Jenis", "Lebar (cm)", "Tinggi (cm)", "Muka", "Status Objek", "Catatan"]).unwrap();
    let baris: [(&str, &str, &str, &str, &str, &str, &str); 8] = [
        ("R157-BB", "R375", "BB", "230", "980", "1", ""),          // toko tidak cocok dengan ID
        ("R375-ZZ", "R375", "ZZ", "100", "100", "1", ""),          // jenis tidak dikenal
        ("R375-PS", "R375", "PS", "230 cm", "240", "2", ""),       // ukuran bukan angka
        ("R375-SS", "R375", "SS", "80", "-5", "1", ""),            // ukuran negatif
        ("R375-BS", "R375", "BS", "50", "50", "1.5", ""),          // muka bukan bulat
        ("R919-PS", "R919", "PS", "155", "240", "2", "hub Pak Ujeddin 0812-3456-7890, rek kas 126-001-2345, tanda terima 2026-12-01"),
        ("R919-SS", "R919", "SS", "", "", "1", ""),                // ukuran belum ada
        ("R900-PS", "R900", "PS", "155", "240", "2", ""),
    ];
    for (i, b) in baris.iter().enumerate() {
        let r = i as u32 + 1;
        ws.write_row(r, 0, [b.0, b.1, b.2]).unwrap();
        for (c, v) in [(3u16, b.3), (4, b.4), (5, b.5)] {
            match v.parse::<f64>() {
                Ok(f) => { ws.write(r, c, f).unwrap(); }
                Err(_) if !v.is_empty() => { ws.write(r, c, v).unwrap(); }
                _ => {}
            }
        }
        ws.write(r, 6, "aktif").unwrap();
        if !b.6.is_empty() { ws.write(r, 7, b.6).unwrap(); }
    }
    let ws = wb.add_worksheet().set_name("Foto").unwrap();
    ws.write_row(0, 0, ["ID Objek", "Nama File"]).unwrap();
    let ws = wb.add_worksheet().set_name("Siklus").unwrap();
    ws.write_row(0, 0, ["ID Siklus", "ID Objek", "Periode", "Jenis Pengurusan", "No. / File Surat Permohonan", "No. REG Nota", "No. SKPD", "Kode Billing", "Status Siklus", "Gerbang"]).unwrap();
    ws.write_row(1, 0, ["R919-PS/2026-2027", "R919-PS", "2026-2027", "PJG", "SURAT_BRU_1", "003605/SPTPD", "003759/SKPD", "47311261201050050", status_r919]).unwrap();
    ws.write_row(2, 0, ["R900-PS/2026-2027", "R900-PS", "2026-2027", "PJG", "SURAT_BRU_1", "003578/SPTPD", "", "", "SKPD + billing"]).unwrap();
    ws.write_row(3, 0, ["R919-SS/2026-2027", "R919-SS", "2026-2027", "PJG", "", "", "", "", "Batal", "T2"]).unwrap();
    ws.write_row(4, 0, ["", "R900-PS", "2026-2027", "PJG", "", "", "", "", "Dibayar"]).unwrap(); // tanpa ID
    wb.save(&p).unwrap();
    p
}

pub fn cek_ada(r: &atax_core::RunRecord, nama_mengandung: &str, v: fn(&atax_core::Verdict) -> bool) -> bool {
    r.cek.iter().any(|c| c.nama.contains(nama_mengandung) && v(&c.verdict))
}

/// Builder umum: Objek kolom [ID, Toko, Jenis, Lebar, Tinggi, Muka, Masa Akhir, Catatan],
/// Siklus kolom [ID, Objek, Periode, Jenis, Surat, REG, SKPD, Billing, Status, Gerbang]. Angka ditulis sebagai angka.
pub fn buat_xlsx(dir: &Path, nama: &str, objek: &[[&str; 8]], siklus: &[[&str; 10]]) -> PathBuf {
    let p = dir.join(nama);
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet().set_name("Wilayah").unwrap();
    ws.write_row(0, 0, ["Kode Wilayah", "Nama"]).unwrap();
    ws.write_row(1, 0, ["BRU", "Kabupaten Barru"]).unwrap();
    let ws = wb.add_worksheet().set_name("Toko").unwrap();
    ws.write_row(0, 0, ["Kode Toko", "Nama Toko", "Alamat", "Kode Wilayah", "Status Toko"]).unwrap();
    for (i, k) in ["R900", "R919"].iter().enumerate() {
        ws.write_row(i as u32 + 1, 0, [*k, "TOKO", "JL", "BRU", "aktif"]).unwrap();
    }
    let ws = wb.add_worksheet().set_name("Objek").unwrap();
    ws.write_row(0, 0, ["ID Objek", "Kode Toko", "Kode Jenis", "Lebar (cm)", "Tinggi (cm)", "Muka", "Masa Berlaku Akhir", "Catatan"]).unwrap();
    for (r, b) in objek.iter().enumerate() {
        for (c, v) in b.iter().enumerate() {
            if v.is_empty() { continue; }
            let (r, c) = (r as u32 + 1, c as u16);
            if (3..=5).contains(&c) { if let Ok(f) = v.parse::<f64>() { ws.write(r, c, f).unwrap(); continue; } }
            ws.write(r, c, *v).unwrap();
        }
    }
    let ws = wb.add_worksheet().set_name("Foto").unwrap();
    ws.write_row(0, 0, ["ID Objek", "Nama File"]).unwrap();
    let ws = wb.add_worksheet().set_name("Siklus").unwrap();
    ws.write_row(0, 0, ["ID Siklus", "ID Objek", "Periode", "Jenis Pengurusan", "No. / File Surat Permohonan", "No. REG Nota", "No. SKPD", "Kode Billing", "Status Siklus", "Gerbang"]).unwrap();
    for (r, b) in siklus.iter().enumerate() {
        for (c, v) in b.iter().enumerate() {
            if !v.is_empty() { ws.write(r as u32 + 1, c as u16, *v).unwrap(); }
        }
    }
    wb.save(&p).unwrap();
    p
}

pub const OBJ_OK: [&str; 8] = ["R919-PS", "R919", "PS", "155", "240", "2", "2027-10-25", ""];

/// Salin xlsx lalu isi satu kolom (ditambahkan bila belum ada) di semua baris data satu sheet.
pub fn tambah_kolom(src: &Path, sheet: &str, judul: &str, nilai: &str) -> PathBuf {
    use calamine::{open_workbook_auto, Reader, Data};
    let mut wb_in = open_workbook_auto(src).unwrap();
    let nama: Vec<String> = wb_in.sheet_names().to_vec();
    let out = src.with_file_name(format!("{}-{}.xlsx", src.file_stem().unwrap().to_string_lossy(), judul.len()));
    let mut wb = Workbook::new();
    for n in nama {
        let r = wb_in.worksheet_range(&n).unwrap();
        let ws = wb.add_worksheet().set_name(&n).unwrap();
        let lebar = r.width();
        let mut kol_baru = None;
        for (i, row) in r.rows().enumerate() {
            for (c, v) in row.iter().enumerate() {
                match v {
                    Data::String(s) => { ws.write(i as u32, c as u16, s.as_str()).unwrap(); }
                    Data::Float(f) => { ws.write(i as u32, c as u16, *f).unwrap(); }
                    Data::Int(x) => { ws.write(i as u32, c as u16, *x as f64).unwrap(); }
                    _ => {}
                }
                if i == 0 && n == sheet && matches!(v, Data::String(s) if s == judul) { kol_baru = Some(c); }
            }
            if n == sheet {
                let c = *kol_baru.get_or_insert(lebar);
                if i == 0 { ws.write(0, c as u16, judul).unwrap(); } else { ws.write(i as u32, c as u16, nilai).unwrap(); }
            }
        }
    }
    wb.save(&out).unwrap();
    out
}
