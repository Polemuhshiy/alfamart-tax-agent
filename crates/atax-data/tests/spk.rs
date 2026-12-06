//! Tes impor SPK. Fixture sintetis dibuat di sini (bukan dari data asli).
use atax_core::Verdict;
use atax_data::spk::{impor_spk, status_dari_teks, status_dari_warna, StatusSpk};
use atax_data::Db;
use rust_xlsxwriter::{Color, Format, Workbook};
use std::path::{Path, PathBuf};

fn db_baru(d: &Path) -> Db {
    let db = Db::buka(&d.join("spk.db")).unwrap();
    db.conn()
        .execute_batch(
            "INSERT INTO klien(kode,nama) VALUES('ALFAMART','Alfamart');
             INSERT INTO wilayah(kode,nama) VALUES('BRU','Kabupaten Barru');
             INSERT INTO toko(kode,klien,wilayah) VALUES('R900','ALFAMART','BRU');
             INSERT INTO toko(kode,klien,wilayah) VALUES('R918','ALFAMART','BRU');
             INSERT INTO toko(kode,klien,wilayah) VALUES('R919','ALFAMART','BRU');
             INSERT INTO objek(id,toko,jenis) VALUES('R900-PS','R900','PS');
             INSERT INTO objek(id,toko,jenis) VALUES('R918-SS','R918','SS');
             INSERT INTO objek(id,toko,jenis) VALUES('R919-PS','R919','PS');",
        )
        .unwrap();
    db
}

/// SPK sintetis: satu sheet "Barru", tiga baris berwarna + satu baris tanpa warna.
fn buat_spk(d: &Path) -> PathBuf {
    let p = d.join("spk.xlsx");
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet().set_name("Barru").unwrap();
    for (c, h) in ["Kode Toko", "Nama Toko", "Shopsign", "Polesign", "Bean Spot", "TGL Awal", "TGL Akhir"]
        .iter()
        .enumerate()
    {
        ws.write(0, c as u16, *h).unwrap();
    }
    let hijau = Format::new().set_background_color(Color::RGB(0x00B050));
    let kuning = Format::new().set_background_color(Color::RGB(0xFFFF00));
    let merah = Format::new().set_background_color(Color::RGB(0xFF0000));

    // R900: hijau (lunas), polesign terisi, PJG
    ws.write_with_format(1, 0, "R900", &hijau).unwrap();
    ws.write(1, 3, "1").unwrap();
    ws.write(1, 5, "2026-01-01").unwrap();
    // R918: kuning (bayar belum dokumen), shopsign, "GO" -> PBR
    ws.write_with_format(2, 0, "R918", &kuning).unwrap();
    ws.write(2, 2, "1").unwrap();
    ws.write(2, 5, "GO").unwrap();
    // R919: merah (tutup), polesign
    ws.write_with_format(3, 0, "R919", &merah).unwrap();
    ws.write(3, 3, "1").unwrap();
    ws.write(3, 5, "2026-01-01").unwrap();
    wb.save(&p).unwrap();
    p
}

#[test]
fn warna_dipetakan_ke_status() {
    assert_eq!(status_dari_warna(0, 176, 80), StatusSpk::Lunas);
    assert_eq!(status_dari_warna(255, 255, 0), StatusSpk::BayarBelumDokumen);
    assert_eq!(status_dari_warna(255, 0, 0), StatusSpk::Tutup);
    // warna tak dikenal -> tidak diketahui, bukan tebakan
    assert_eq!(status_dari_warna(128, 128, 128), StatusSpk::TidakDiketahui);
    assert_eq!(status_dari_warna(0, 0, 0), StatusSpk::TidakDiketahui);
}

#[test]
fn teks_status_dipetakan() {
    assert_eq!(status_dari_teks("Hijau"), StatusSpk::Lunas);
    assert_eq!(status_dari_teks("kuning"), StatusSpk::BayarBelumDokumen);
    assert_eq!(status_dari_teks("Toko Tutup"), StatusSpk::Tutup);
    assert_eq!(status_dari_teks("entah"), StatusSpk::TidakDiketahui);
}

#[test]
fn spk_impor_membaca_warna_dan_go() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    let p = buat_spk(d.path());
    let run = impor_spk(&mut db, &p, 2026).unwrap();

    // R900 hijau -> lunas, PJG
    let (periode, jenis, spk_id, samping): (String, String, String, Option<String>) = db
        .conn()
        .query_row(
            "SELECT periode,jenis,spk_id,status_samping FROM pengurusan WHERE id='R900-PS/2026'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap();
    assert_eq!((periode.as_str(), jenis.as_str(), spk_id.as_str()), ("2026", "PJG", "SPK-2026"));
    assert_eq!(samping.as_deref(), Some("lunas"));

    // R918 kuning + GO -> PBR
    let (j2, s2): (String, Option<String>) = db
        .conn()
        .query_row("SELECT jenis,status_samping FROM pengurusan WHERE id='R918-SS/2026'", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!(j2, "PBR");
    assert_eq!(s2.as_deref(), Some("bayar-belum-dokumen"));

    // R919 merah -> tutup
    let s3: Option<String> = db
        .conn()
        .query_row("SELECT status_samping FROM pengurusan WHERE id='R919-PS/2026'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(s3.as_deref(), Some("tutup"));

    // ketiga baris berhasil
    assert!(run.cek.iter().any(|c| c.nama == "sheet SPK" && c.verdict == Verdict::Pass));
    assert_eq!(db.hitung("pengurusan").unwrap(), 3);
}

#[test]
fn spk_impor_menolak_toko_tak_dikenal() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    // SPK memuat R999 yang tidak ada di data master
    let p = d.path().join("spk2.xlsx");
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet().set_name("Barru").unwrap();
    for (c, h) in ["Kode Toko", "Shopsign", "TGL Awal"].iter().enumerate() {
        ws.write(0, c as u16, *h).unwrap();
    }
    ws.write(1, 0, "R999").unwrap();
    ws.write(1, 1, "1").unwrap();
    ws.write(1, 2, "2026-01-01").unwrap();
    wb.save(&p).unwrap();

    let run = impor_spk(&mut db, &p, 2026).unwrap();
    // Tidak ada pengurusan dibuat, dan dilaporkan BLOCKED
    assert_eq!(db.hitung("pengurusan").unwrap(), 0);
    assert!(
        run.cek
            .iter()
            .any(|c| c.nama.contains("R999") && c.verdict == Verdict::Blocked),
        "R999 harus dilaporkan BLOCKED: {:?}",
        run.cek
    );
}

#[test]
fn spk_impor_idempoten() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    let p = buat_spk(d.path());
    impor_spk(&mut db, &p, 2026).unwrap();
    let n1 = db.hitung("pengurusan").unwrap();
    impor_spk(&mut db, &p, 2026).unwrap();
    let n2 = db.hitung("pengurusan").unwrap();
    assert_eq!(n1, n2, "impor ulang tidak boleh menambah baris ganda");
    assert_eq!(db.hitung("spk").unwrap(), 1);
}
