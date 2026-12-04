mod common;
use atax_core::*;
use atax_data::*;
use common::*;

fn db_dua_t5(d: &std::path::Path) -> Db {
    let mut db = db_baru(d);
    db.conn().execute_batch(
        "INSERT INTO klien(kode,nama) VALUES('A','A'); INSERT INTO toko(kode,klien) VALUES('R1','A');
         INSERT INTO objek(id,toko,jenis) VALUES('R1-PS','R1','PS');
         INSERT INTO pengurusan(id,objek,jenis) VALUES('P1','R1-PS','PJG'); INSERT INTO pengurusan(id,objek,jenis) VALUES('P2','R1-PS','PJG');
         INSERT INTO pengurusan(id,objek,jenis) VALUES('P3','R1-PS','PJG');").unwrap();
    for p in ["P1", "P2"] {
        for g in [Gerbang::T0, Gerbang::T1, Gerbang::T2, Gerbang::T3, Gerbang::T4, Gerbang::T5] {
            let b = BuktiRef { jenis: g.jenis_bukti().first().copied().unwrap_or("").into(), nomor: format!("{p}/2026/0001"), berkas: None };
            db.naikkan_gerbang(p, g, Some(&b), None).unwrap();
        }
    }
    db
}
fn setuju() -> Persetujuan {
    Persetujuan { oleh: "Managing Partner".into(), tanggal: sekarang_wita().date_naive() }
}

#[test]
fn bukti_dipakai_ulang_beda_huruf_ditolak() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_dua_t5(d.path());
    let b1 = BuktiRef { jenis: "bukti_bayar".into(), nomor: "BB-7777".into(), berkas: Some("a".repeat(64)) };
    db.naikkan_gerbang("P1", Gerbang::T6, Some(&b1), Some(&setuju())).unwrap();
    let b2 = BuktiRef { jenis: "BUKTI_BAYAR".into(), nomor: "bb-7777".into(), berkas: Some("b".repeat(64)) };
    assert!(db.naikkan_gerbang("P2", Gerbang::T6, Some(&b2), Some(&setuju())).is_err());
}

#[test]
fn bukti_di_gerbang_awal_tidak_disimpan() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_dua_t5(d.path());
    let isian = BuktiRef { jenis: "catatan".into(), nomor: "Telp Budi 0812 3456 7890".into(), berkas: None };
    db.naikkan_gerbang("P3", Gerbang::T0, Some(&isian), None).unwrap();
    let n: i64 = db.conn().query_row("SELECT COUNT(*) FROM bukti WHERE nomor LIKE '%3456%'", [], |x| x.get(0)).unwrap();
    let m: i64 = db.conn().query_row("SELECT COUNT(*) FROM gerbang_log WHERE bukti_nomor LIKE '%3456%'", [], |x| x.get(0)).unwrap();
    assert_eq!((n, m), (0, 0));
}

#[test]
fn bukti_tanpa_berkas_lalu_dua_berkas_beda_ditolak() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_dua_t5(d.path());
    let tanpa = BuktiRef { jenis: "bukti_bayar".into(), nomor: "PAY-9999".into(), berkas: None };
    db.naikkan_gerbang("P3", Gerbang::T0, Some(&tanpa), None).unwrap();
    let a = BuktiRef { jenis: "bukti_bayar".into(), nomor: "PAY-9999".into(), berkas: Some("a".repeat(64)) };
    db.naikkan_gerbang("P1", Gerbang::T6, Some(&a), Some(&setuju())).unwrap();
    let b = BuktiRef { berkas: Some("b".repeat(64)), ..a.clone() };
    assert!(db.naikkan_gerbang("P2", Gerbang::T6, Some(&b), Some(&setuju())).is_err());
}

#[test]
fn angka_tak_hingga_dan_nan_ditolak() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    let r = impor_base(&mut db, &buat_xlsx(d.path(), "1.xlsx", &[
        ["R919-PS", "R919", "PS", "inf", "240", "2", "", ""],
        ["R919-SS", "R919", "SS", "80", "NaN", "1", "", ""],
        ["R900-PS", "R900", "PS", "99999", "240", "2", "", ""],
    ], &[]), "ALFAMART").unwrap();
    for id in ["R919-PS", "R919-SS", "R900-PS"] {
        assert!(r.cek.iter().any(|c| c.nama == format!("objek {id}") && c.verdict == Verdict::Fail), "{id}");
    }
    assert_eq!(db.hitung("objek").unwrap(), 0);
}

#[test]
fn tanggal_parsial_ditolak() {
    for (i, t) in ["2026", "26-1-1", "1-1-26", "2026-13-01"].iter().enumerate() {
        let d = tempfile::tempdir().unwrap();
        let mut db = db_baru(d.path());
        let r = impor_base(&mut db, &buat_xlsx(d.path(), &format!("{i}.xlsx"), &[["R919-PS", "R919", "PS", "155", "240", "2", t, ""]], &[]), "ALFAMART").unwrap();
        assert!(r.cek.iter().any(|c| c.nama == "objek R919-PS" && c.verdict == Verdict::Fail), "{t}");
    }
}

#[test]
fn id_harus_bentuk_baku() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    let r = impor_base(&mut db, &buat_xlsx(d.path(), "1.xlsx", &[OBJ_OK, ["R919-ps", "R919", "PS", "155", "240", "2", "", ""]], &[]), "ALFAMART").unwrap();
    assert!(r.cek.iter().any(|c| c.nama == "objek R919-ps" && c.verdict == Verdict::Fail));
    assert_eq!(db.hitung("objek").unwrap(), 1);
}

#[test]
fn path_input_tersensor_di_run() {
    let d = tempfile::tempdir().unwrap();
    let db = db_baru(d.path());
    let mut r = RunRecord::baru("Tax.Core");
    r.input.push(("/tmp/KTP_7371012345678901.pdf".into(), "a".repeat(64)));
    db.simpan_run(&r).unwrap();
    let j: String = db.conn().query_row("SELECT json FROM run", [], |x| x.get(0)).unwrap();
    assert!(!j.contains("7371012345678901") && j.contains(&"a".repeat(64)), "{j}");
}
