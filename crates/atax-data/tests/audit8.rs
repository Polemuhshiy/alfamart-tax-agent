mod common;
use atax_core::*;
use atax_data::*;
use common::*;

#[test]
fn ekspor_tidak_menimpa_file_yang_ada() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("atax.db");
    let db = Db::buka(&p).unwrap();
    assert!(ekspor_xlsx(&db, &p).is_err());
    assert!(Db::buka(&p).unwrap().hitung("toko").is_ok());
}

#[test]
fn berkas_dibaca_sekali_dan_harus_file_biasa() {
    let d = tempfile::tempdir().unwrap();
    let pdf = d.path().join("a.pdf");
    let mut isi = b"%PDF-1.7\n1 0 obj\nxref\n".to_vec();
    isi.resize(2048, b'1');
    isi.extend_from_slice(b"%%EOF");
    std::fs::write(&pdf, &isi).unwrap();
    let h = periksa_berkas(&pdf).unwrap();
    assert_eq!(h, sha256_file(&pdf).unwrap());
    assert!(periksa_berkas(d.path()).is_err(), "direktori bukan berkas");
}

#[test]
fn id_baru_tidak_tersensor() {
    for _ in 0..200 {
        let id = id_baru("K");
        assert!(!sensor(&id).1, "{id}");
    }
}

#[test]
fn kode_berpola_nomor_hp_ditolak() {
    assert!(!kode_baku("0812-3456-7890"));
    assert!(kode_baku("R919-PS/2026-2027") && kode_baku("X-BRU-01") && kode_baku("R802-BS-2/2024-2025"));
}

#[test]
fn bukti_t5_impor_baku_di_log() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    let x = buat_xlsx(d.path(), "1.xlsx", &[OBJ_OK],
        &[["R919-PS/2026-2027", "R919-PS", "2026-2027", "PJG", "", "003605/SPTPD", "SKPD-9012", "bill-3456", "SKPD + billing", ""]]);
    impor_base(&mut db, &x, "ALFAMART").unwrap();
    let (j, n): (String, String) = db.conn().query_row(
        "SELECT bukti_jenis,bukti_nomor FROM gerbang_log WHERE pengurusan='R919-PS/2026-2027'", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
    assert_eq!((j.as_str(), n.as_str()), ("billing", "BILL-3456"));
    assert!(nomor_bukti_sah(&n));
}

#[test]
fn penanda_dipecah_huruf_ditolak() {
    for n in ["N-A-1234", "T-B-A-1234", "T.B.D/2026/0001"] {
        assert!(!nomor_bukti_sah(n), "{n}");
    }
}

#[test]
fn pipa_ditolak() {
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("pipa");
    assert!(std::process::Command::new("mkfifo").arg(&f).status().unwrap().success());
    assert!(periksa_berkas(&f).is_err());
}
