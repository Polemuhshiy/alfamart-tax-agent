mod common;
use atax_core::*;
use atax_data::*;
use common::*;

#[test]
fn sensor_tidak_diputus_huruf_non_ascii() {
    for t in ["HP 0812\u{3164}3456\u{3164}7890", "0812\u{02bc}3456\u{02bc}7890", "0812\u{30fc}3456\u{30fc}7890", "0812\u{0640}3456\u{0640}7890"] {
        assert!(sensor(t).1, "{t:?}");
    }
    assert!(!sensor("BILLBOARD 9.8 M X 2.3 M X 1 MUKA").1);
}

#[test]
fn klien_harus_kode_baku() {
    let d = tempfile::tempdir().unwrap();
    let x = buat_xlsx(d.path(), "1.xlsx", &[OBJ_OK], &[]);
    for k in ["budi 081234567890", "BUDI081234567890", "-", ""] {
        let mut db = db_baru(d.path());
        assert!(impor_base(&mut db, &x, k).is_err(), "{k:?}");
    }
}

#[test]
fn kode_tidak_baku_ditolak() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    let x = buat_xlsx(d.path(), "1.xlsx", &[OBJ_OK], &[["sik 1", "R919-PS", "2026", "PJG", "", "", "", "", "Surat dibuat", ""]]);
    let r = impor_base(&mut db, &x, "ALFAMART").unwrap();
    assert!(r.cek.iter().any(|c| c.nama.contains("sik 1") && c.verdict == Verdict::Fail));
    assert!(!kode_baku("-") && !kode_baku("bru x") && !kode_baku("--PS") && kode_baku("X-BRU-01") && kode_baku("R919-PS/2026-2027"));
}

#[test]
fn bukti_impor_baku_dan_hanya_sampai_gerbang_dicapai() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    let x = buat_xlsx(d.path(), "1.xlsx", &[OBJ_OK],
        &[["R919-PS/2026-2027", "R919-PS", "2026-2027", "PJG", "surat-1234", "003605/SPTPD", "003759/SKPD", "47311261201050050", "Diajukan", ""]]);
    impor_base(&mut db, &x, "ALFAMART").unwrap();
    let ids: Vec<String> = db.conn().prepare("SELECT id FROM bukti ORDER BY id").unwrap()
        .query_map([], |r| r.get(0)).unwrap().map(|x| x.unwrap()).collect();
    assert_eq!(ids, vec!["surat:SURAT-1234".to_string()]);
}

#[test]
fn kolom_gerbang_tak_cocok_ditolak() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    let x = buat_xlsx(d.path(), "1.xlsx", &[OBJ_OK], &[["R919-PS/1", "R919-PS", "2026", "PJG", "", "", "", "", "Surat dibuat", "T99"]]);
    let r = impor_base(&mut db, &x, "ALFAMART").unwrap();
    assert!(r.cek.iter().any(|c| c.nama.contains("R919-PS/1") && c.verdict == Verdict::Fail));
}

#[test]
fn muka_dan_tanggal_aneh_ditolak() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    let r = impor_base(&mut db, &buat_xlsx(d.path(), "1.xlsx", &[
        ["R919-PS", "R919", "PS", "155", "240", "9999", "", ""],
        ["R900-PS", "R900", "PS", "155", "240", "2", "2026-01-01T", ""],
    ], &[]), "ALFAMART").unwrap();
    for id in ["R919-PS", "R900-PS"] {
        assert!(r.cek.iter().any(|c| c.nama == format!("objek {id}") && c.verdict == Verdict::Fail), "{id}");
    }
}
