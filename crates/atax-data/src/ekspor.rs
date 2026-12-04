//! Ekspor xlsx untuk dibaca manusia. Judul kolom sama dengan impor agar bisa diimpor ulang.
use crate::{DataError, Db};
use atax_core::*;
use rust_xlsxwriter::{Format, Workbook, Worksheet};
use std::path::Path;

fn xl(e: rust_xlsxwriter::XlsxError) -> DataError {
    DataError::Format(format!("xlsx: {e}"))
}

/// Tulis satu sheet dari query; setiap kolom ditulis sebagai teks atau angka apa adanya.
fn tulis(ws: &mut Worksheet, judul: &[&str], baris: Vec<Vec<rusqlite::types::Value>>) -> Result<usize, DataError> {
    use rusqlite::types::Value;
    let tebal = Format::new().set_bold();
    for (c, j) in judul.iter().enumerate() {
        ws.write_with_format(0, c as u16, *j, &tebal).map_err(xl)?;
    }
    for (r, b) in baris.iter().enumerate() {
        for (c, v) in b.iter().enumerate() {
            let (r, c) = (r as u32 + 1, c as u16);
            match v {
                Value::Integer(i) => {
                    ws.write(r, c, *i as f64).map_err(xl)?;
                }
                Value::Real(f) => {
                    ws.write(r, c, *f).map_err(xl)?;
                }
                Value::Text(s) => {
                    ws.write(r, c, s.as_str()).map_err(xl)?;
                }
                _ => {}
            }
        }
    }
    ws.autofit();
    Ok(baris.len())
}

fn ambil(db: &Db, sql: &str) -> Result<Vec<Vec<rusqlite::types::Value>>, DataError> {
    let mut st = db.conn().prepare(sql)?;
    let n = st.column_count();
    let rows = st.query_map([], |r| (0..n).map(|i| r.get::<_, rusqlite::types::Value>(i)).collect())?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn ekspor_xlsx(db: &Db, path: &Path) -> Result<RunRecord, DataError> {
    // ekspor tidak pernah menimpa file apa pun (termasuk database itu sendiri)
    if path.symlink_metadata().is_ok() {
        return Err(DataError::Format(format!(
            "file tujuan {} sudah ada; ekspor tidak menimpa — pilih nama baru",
            kutip(&path.display().to_string())
        )));
    }
    let mut run = RunRecord::baru("Tax.Data");
    let mut wb = Workbook::new();

    let lembar: [(&str, &[&str], &str); 6] = [
        (
            "Wilayah",
            &["Kode Wilayah", "Nama", "Tarif Denda per Bulan", "Maks Bulan Denda", "Batas Denda (% pokok)"],
            "SELECT kode,nama,tarif_denda_bulan,maks_bulan_denda,batas_denda_persen FROM wilayah ORDER BY kode",
        ),
        (
            "Toko",
            &["Kode Toko", "Nama Toko", "Alamat", "Kode Wilayah", "Status Toko", "Klien"],
            "SELECT kode,nama,alamat,wilayah,status,klien FROM toko ORDER BY kode",
        ),
        (
            "Objek",
            &[
                "ID Objek", "Kode Toko", "Kode Jenis", "Lebar (cm)", "Tinggi (cm)", "Muka", "Luas per Muka (m²)",
                "Jenis Reklame (teks sumber)", "Ukuran di Nota Bapenda", "Masa Berlaku Awal", "Masa Berlaku Akhir",
                "Status Objek", "Tgl Penutupan", "No. Surat Penutupan", "Catatan",
            ],
            "SELECT id,toko,jenis,lebar_cm,tinggi_cm,muka,
                    CASE WHEN lebar_cm IS NOT NULL AND tinggi_cm IS NOT NULL
                         THEN printf('%.2f', lebar_cm*tinggi_cm/10000.0) END,
                    teks_sumber,ukuran_nota,masa_awal,masa_akhir,status,tgl_tutup,no_surat_tutup,catatan
             FROM objek ORDER BY id",
        ),
        (
            "Foto",
            &["ID Objek", "Nama File", "Tanggal Foto", "Sumber", "Kondisi / Catatan", "Status Foto"],
            "SELECT objek,nama_file,tanggal,sumber,kondisi,status FROM foto ORDER BY objek,nama_file",
        ),
        (
            "Siklus",
            &[
                "ID Siklus", "ID Objek", "Periode", "Jenis Pengurusan", "Status Siklus", "Gerbang", "Tgl SPK Diterima",
                "No. / File Surat Permohonan", "No. REG Nota", "No. SKPD", "Kode Billing", "Catatan",
            ],
            "SELECT p.id,p.objek,p.periode,p.jenis,
                    coalesce(p.status_samping,(SELECT ke FROM gerbang_log g WHERE g.pengurusan=p.id ORDER BY g.id DESC LIMIT 1)),
                    (SELECT ke FROM gerbang_log g WHERE g.pengurusan=p.id ORDER BY g.id DESC LIMIT 1),
                    p.tgl_spk_diterima,p.no_surat,p.no_reg_nota,p.no_skpd,p.kode_billing,p.catatan
             FROM pengurusan p ORDER BY p.id",
        ),
        (
            "Keputusan",
            &["ID", "Waktu", "Judul", "Start", "Finish", "Bukti", "Alternatif", "Countermodel", "Verdict", "Disetujui Oleh", "Hasil Teramati"],
            "SELECT id,waktu,judul,start,finish,bukti,alternatif,countermodel,verdict,disetujui_oleh,hasil_teramati FROM keputusan ORDER BY waktu,id",
        ),
    ];

    for (nama, judul, sql) in lembar {
        let mut baris = ambil(db, sql)?;
        if nama == "Siklus" {
            // kolom Status Siklus memakai label Indonesia agar bisa diimpor ulang
            for b in baris.iter_mut() {
                if let rusqlite::types::Value::Text(k) = &b[4] {
                    if let Some(g) = Gerbang::dari_label(k) {
                        b[4] = rusqlite::types::Value::Text(g.label().to_string());
                    }
                }
            }
        }
        let ws = wb.add_worksheet().set_name(nama).map_err(xl)?;
        let n = tulis(ws, judul, baris)?;
        run.tambah(&format!("sheet {nama}"), "semua baris tabel", &format!("{n} baris"), Verdict::Pass);
    }
    let berkas = std::fs::File::create_new(path)?;
    wb.save_to_writer(&berkas).map_err(xl)?;
    berkas.sync_all()?;
    run.input.push((path.display().to_string(), sha256_file(path)?));
    Ok(run)
}
