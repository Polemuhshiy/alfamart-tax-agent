mod common;
use atax_core::*;
use atax_data::*;
use common::*;

fn siapkan(status: &str) -> (tempfile::TempDir, Db, RunRecord) {
    let d = tempfile::tempdir().unwrap();
    let x = buat_fixture_audit(d.path(), status);
    let mut db = db_baru(d.path());
    let r = impor_base(&mut db, &x, "ALFAMART").unwrap();
    (d, db, r)
}
fn fail(v: &Verdict) -> bool { *v == Verdict::Fail }
fn blocked(v: &Verdict) -> bool { *v == Verdict::Blocked }
fn cond(v: &Verdict) -> bool { matches!(v, Verdict::Conditional(_)) }

#[test]
fn t5_dengan_bukti_lengkap_tercatat_dengan_bukti() {
    let (_d, db, _r) = siapkan("SKPD + billing");
    assert_eq!(gerbang_terakhir(&db, "R919-PS/2026-2027"), Some(Gerbang::T5));
    let nomor: String = db.conn().query_row(
        "SELECT bukti_nomor FROM gerbang_log WHERE pengurusan='R919-PS/2026-2027'", [], |r| r.get(0)).unwrap();
    assert!(nomor.contains("47311261201050050"));
    assert!(db.hitung("bukti").unwrap() >= 3);
}

#[test]
fn t5_tanpa_skpd_dibatasi_ke_t4() {
    let (_d, db, r) = siapkan("SKPD + billing");
    assert_eq!(gerbang_terakhir(&db, "R900-PS/2026-2027"), Some(Gerbang::T4));
    assert!(cek_ada(&r, "R900-PS/2026-2027", blocked));
}

#[test]
fn t6_ke_atas_tidak_bisa_lewat_impor() {
    for s in ["Dibayar", "Selesai"] {
        let (_d, db, r) = siapkan(s);
        assert_eq!(gerbang_terakhir(&db, "R919-PS/2026-2027"), Some(Gerbang::T5), "{s}");
        assert!(r.cek.iter().any(|c| c.nama.contains("R919-PS/2026-2027") && c.verdict == Verdict::Blocked && c.teramati.contains("persetujuan")), "{s}");
        assert_ne!(r.verdict_akhir(), Verdict::Pass);
    }
}

#[test]
fn objek_salah_ditolak() {
    let (_d, db, r) = siapkan("SKPD + billing");
    for id in ["R157-BB", "R375-ZZ", "R375-PS", "R375-SS", "R375-BS"] {
        assert!(cek_ada(&r, &format!("objek {id}"), fail), "{id} harus FAIL");
        let n: i64 = db.conn().query_row("SELECT COUNT(*) FROM objek WHERE id=?1", [id], |x| x.get(0)).unwrap();
        assert_eq!(n, 0, "{id} tidak boleh tersimpan");
    }
}

#[test]
fn objek_tanpa_ukuran_tersimpan_bersyarat() {
    let (_d, db, r) = siapkan("SKPD + billing");
    assert!(cek_ada(&r, "objek R919-SS", cond));
    let n: i64 = db.conn().query_row("SELECT COUNT(*) FROM objek WHERE id='R919-SS'", [], |x| x.get(0)).unwrap();
    assert_eq!(n, 1);
}

#[test]
fn baris_tanpa_id_dilaporkan() {
    let (_d, _db, r) = siapkan("SKPD + billing");
    assert!(r.cek.iter().any(|c| c.nama.contains("Siklus baris 5") && c.verdict == Verdict::Fail));
}

#[test]
fn catatan_nomor_disensor_tanggal_tetap() {
    let (_d, db, _r) = siapkan("SKPD + billing");
    let c: String = db.conn().query_row("SELECT catatan FROM objek WHERE id='R919-PS'", [], |x| x.get(0)).unwrap();
    assert!(!c.contains("3456") && !c.contains("2345"), "{c}");
    assert!(c.contains("2026-12-01"), "{c}");
}

#[test]
fn status_samping_dengan_gerbang() {
    let (_d, db, _r) = siapkan("SKPD + billing");
    let s: String = db.conn().query_row("SELECT status_samping FROM pengurusan WHERE id='R919-SS/2026-2027'", [], |x| x.get(0)).unwrap();
    assert_eq!(s, "Batal");
    assert_eq!(gerbang_terakhir(&db, "R919-SS/2026-2027"), Some(Gerbang::T2));
}

#[test]
fn status_berubah_saat_impor_ulang_dilaporkan() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    impor_base(&mut db, &buat_fixture_audit(d.path(), "Nota terbit"), "ALFAMART").unwrap();
    let r = impor_base(&mut db, &buat_fixture_audit(d.path(), "SKPD + billing"), "ALFAMART").unwrap();
    assert!(r.cek.iter().any(|c| c.nama.contains("R919-PS/2026-2027") && c.verdict == Verdict::Blocked && c.teramati.contains("berbeda")));
    assert_eq!(gerbang_terakhir(&db, "R919-PS/2026-2027"), Some(Gerbang::T4));
}

#[test]
fn ekspor_menyimpan_status_samping_dan_bukti() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    impor_base(&mut db, &buat_fixture_audit(d.path(), "SKPD + billing"), "ALFAMART").unwrap();
    let out = d.path().join("e.xlsx");
    ekspor_xlsx(&db, &out).unwrap();
    let mut db2 = db_baru(d.path());
    impor_base(&mut db2, &out, "ALFAMART").unwrap();
    for id in ["R919-PS/2026-2027", "R900-PS/2026-2027", "R919-SS/2026-2027"] {
        assert_eq!(gerbang_terakhir(&db, id), gerbang_terakhir(&db2, id), "{id}");
    }
    let s: String = db2.conn().query_row("SELECT status_samping FROM pengurusan WHERE id='R919-SS/2026-2027'", [], |x| x.get(0)).unwrap();
    assert_eq!(s, "Batal");
}

#[test]
fn pengurusan_batal_tidak_bisa_naik() {
    let (_d, mut db, _r) = siapkan("SKPD + billing");
    assert!(db.naikkan_gerbang("R919-SS/2026-2027", Gerbang::T3, Some(&BuktiRef { jenis: "surat".into(), nomor: "S1".into(), berkas: None }), None).is_err());
}
