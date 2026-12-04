mod common;
use atax_core::*;
use atax_data::*;
use chrono::NaiveDate;
use common::*;
use std::path::Path;

fn siapkan() -> (tempfile::TempDir, Db, std::path::PathBuf) {
    let d = tempfile::tempdir().unwrap();
    let x = buat_fixture(d.path());
    let db = db_baru(d.path());
    (d, db, x)
}

#[test]
fn impor_sintetis() {
    let (_d, mut db, x) = siapkan();
    let r = impor_base(&mut db, &x, "ALFAMART").unwrap();
    assert_eq!(hitung(&db, "wilayah"), 2);
    assert_eq!(hitung(&db, "toko"), 3);
    assert_eq!(hitung(&db, "objek"), 4);
    assert_eq!(hitung(&db, "foto"), 2);
    assert_eq!(tinggi(&db, "R157-BB"), 980);
    assert!(r.cek.iter().any(|c| c.nama == "objek R999-PS" && c.verdict == Verdict::Fail));
    assert!(r.cek.iter().any(|c| c.teramati.contains("Lunas?") && c.verdict == Verdict::Blocked));
    assert!(r.cek.iter().any(|c| c.teramati.contains("PJG + PBR") && c.verdict == Verdict::Blocked));
    assert_eq!(gerbang_terakhir(&db, "R157-BB/2024-2025"), Some(Gerbang::T2));
    assert_eq!(r.agen_utama, "Tax.Data");
    assert_eq!(r.input.len(), 1);
    assert_eq!(r.verdict_akhir(), Verdict::Fail);
    // tanggal datetime, serial Excel dan teks terbaca sama
    assert_eq!(masa_akhir(&db, "R157-BB"), Some(NaiveDate::from_ymd_opt(2025, 10, 19).unwrap()));
    assert_eq!(masa_akhir(&db, "R375-BB"), Some(NaiveDate::from_ymd_opt(2025, 10, 19).unwrap()));
    assert_eq!(masa_akhir(&db, "R511-RT"), Some(NaiveDate::from_ymd_opt(2025, 8, 1).unwrap()));
}

#[test]
fn impor_ulang_tanpa_duplikat() {
    let (_d, mut db, x) = siapkan();
    impor_base(&mut db, &x, "ALFAMART").unwrap();
    impor_base(&mut db, &x, "ALFAMART").unwrap();
    assert_eq!(hitung(&db, "objek"), 4);
    assert_eq!(hitung(&db, "foto"), 2);
    assert_eq!(hitung(&db, "gerbang_log"), 1);
}

#[test]
fn kontak_tidak_diimpor() {
    let (_d, mut db, x) = siapkan();
    impor_base(&mut db, &x, "ALFAMART").unwrap();
    for k in ["telepon", "no_rekening", "rekening"] {
        assert!(!kolom_ada(&db, "wilayah", k));
    }
    let dump: String = db.conn().query_row("SELECT group_concat(kode||nama||ifnull(provinsi,'')) FROM wilayah", [], |r| r.get(0)).unwrap();
    assert!(!dump.contains("0811") && !dump.contains("126-000"));
}

#[test]
fn sheet_hilang_ditolak_dengan_pesan() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("kosong.xlsx");
    let mut wb = rust_xlsxwriter::Workbook::new();
    wb.add_worksheet().set_name("Lain").unwrap();
    wb.save(&p).unwrap();
    let mut db = db_baru(d.path());
    let e = impor_base(&mut db, &p, "ALFAMART").unwrap_err();
    assert!(e.to_string().contains("Toko"));
}

#[test]
#[ignore]
fn impor_data_asli() {
    let p = std::env::var("ATAX_BASE_XLSX").expect("set ATAX_BASE_XLSX");
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    let r = impor_base(&mut db, Path::new(&p), "ALFAMART").unwrap();
    println!("{}", r.ringkasan());
    assert_eq!(hitung(&db, "toko"), 83);
    assert_eq!(hitung(&db, "objek"), 226);
    assert_eq!(hitung(&db, "foto"), 155);
    assert_eq!(hitung(&db, "wilayah"), 14);
    assert_eq!(hitung(&db, "pengurusan"), 219);
    let sebaran = |g: &str| -> i64 {
        db.conn().query_row(
            "SELECT COUNT(*) FROM pengurusan p WHERE (SELECT ke FROM gerbang_log g WHERE g.pengurusan=p.id ORDER BY id DESC LIMIT 1)=?1",
            [g], |x| x.get(0)).unwrap()
    };
    assert_eq!((sebaran("T2"), sebaran("T4"), sebaran("T5")), (209, 1, 9));
    // setiap gerbang >= T3 hasil impor punya bukti
    let tanpa_bukti: i64 = db.conn().query_row(
        "SELECT COUNT(*) FROM gerbang_log WHERE ke IN ('T3','T4','T5','T6','T7','T8','T9') AND (bukti_nomor IS NULL OR bukti_nomor='')",
        [], |x| x.get(0)).unwrap();
    assert_eq!(tanpa_bukti, 0);
    // 9 objek tanpa ukuran dilaporkan bersyarat, bukan PASS diam-diam
    assert_eq!(r.cek.iter().filter(|c| c.teramati == "tersimpan tanpa ukuran").count(), 9);
    assert!(matches!(r.verdict_akhir(), Verdict::Conditional(_)));
}
