use atax_core::*;
use atax_data::Db;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn atax(db: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_atax")).arg("--db").arg(db).args(args).output().unwrap()
}
fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).to_string()
}
fn tmpdb() -> (tempfile::TempDir, PathBuf) {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("atax.db");
    (d, p)
}
fn siap_db_t5() -> (tempfile::TempDir, PathBuf) {
    let (d, p) = tmpdb();
    let mut db = Db::buka(&p).unwrap();
    db.conn().execute_batch(
        "INSERT INTO klien(kode,nama) VALUES('ALFAMART','Alfamart');
         INSERT INTO toko(kode,klien) VALUES('R919','ALFAMART');
         INSERT INTO objek(id,toko,jenis) VALUES('R919-PS','R919','PS');
         INSERT INTO pengurusan(id,objek,jenis) VALUES('P1','R919-PS','PJG');").unwrap();
    for g in [Gerbang::T0, Gerbang::T1, Gerbang::T2, Gerbang::T3, Gerbang::T4, Gerbang::T5] {
        let b = BuktiRef { jenis: g.jenis_bukti().first().copied().unwrap_or("").into(), nomor: "003605/2026".into(), berkas: None };
        db.naikkan_gerbang("P1", g, Some(&b), None).unwrap();
    }
    (d, p)
}

#[test]
fn naik_tanpa_persetujuan_keluar_1() {
    let (d, p) = siap_db_t5();
    let f = d.path().join("bukti.pdf");
    std::fs::write(&f, { let mut v = b"%PDF-1.7\n1 0 obj\nxref\n".to_vec(); v.resize(2048, b'0'); v.extend_from_slice(b"%%EOF"); v }).unwrap();
    let o = atax(&p, &["siklus", "naik", "P1", "T6", "--bukti-jenis", "bukti_bayar", "--bukti-nomor", "TRF-20261204-0001", "--bukti-file", f.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(1));
    assert!(out(&o).contains("persetujuan"));
}

#[test]
fn naik_dengan_persetujuan_berhasil() {
    let (d, p) = siap_db_t5();
    let f = d.path().join("bukti.pdf");
    std::fs::write(&f, { let mut v = b"%PDF-1.7\n1 0 obj\nxref\n".to_vec(); v.resize(2048, b'0'); v.extend_from_slice(b"%%EOF"); v }).unwrap();
    let o = atax(&p, &["siklus", "naik", "P1", "T6", "--bukti-jenis", "bukti_bayar", "--bukti-nomor", "TRF-20261204-0001", "--bukti-file", f.to_str().unwrap(),
        "--disetujui-oleh", "Managing Partner", "--tanggal", "2026-12-04"]);
    assert_eq!(o.status.code(), Some(0), "{}", out(&o));
    assert_eq!(Db::buka(&p).unwrap().gerbang_terakhir("P1").unwrap(), Some(Gerbang::T6));
}

#[test]
fn putuskan_tercatat() {
    let (_d, p) = tmpdb();
    assert!(atax(&p, &["data", "init"]).status.success());
    let o = atax(&p, &["core", "putuskan", "--judul", "Uji", "--start", "a", "--finish", "b", "--bukti", "c",
        "--alternatif", "d", "--countermodel", "e", "--verdict", "PASS", "--disetujui-oleh", "Managing Partner"]);
    assert!(o.status.success(), "{}", out(&o));
    assert!(out(&atax(&p, &["core", "keputusan"])).contains("Uji"));
}

#[test]
fn verdict_conditional_tanpa_alasan_ditolak() {
    let (_d, p) = tmpdb();
    let o = atax(&p, &["core", "putuskan", "--judul", "X", "--start", "a", "--finish", "b", "--bukti", "c",
        "--alternatif", "d", "--countermodel", "e", "--verdict", "CONDITIONAL"]);
    assert_eq!(o.status.code(), Some(1));
}

#[test]
fn json_valid_dan_run_tersimpan() {
    let (_d, p) = tmpdb();
    let o = atax(&p, &["--json", "data", "init"]);
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["agen_utama"], "Tax.Data");
    assert_eq!(Db::buka(&p).unwrap().hitung("run").unwrap(), 1);
}

#[test]
fn impor_file_tidak_ada_keluar_1() {
    let (_d, p) = tmpdb();
    let o = atax(&p, &["data", "impor", "/tidak/ada.xlsx"]);
    assert_eq!(o.status.code(), Some(1));
}

#[test]
fn argumen_salah_keluar_1_bukan_2() {
    let (_d, p) = tmpdb();
    let o = atax(&p, &["siklus", "naik"]);
    assert_eq!(o.status.code(), Some(1));
    let h = atax(&p, &["--help"]);
    assert_eq!(h.status.code(), Some(0));
}

#[test]
fn naik_t6_dengan_isian_palsu_ditolak() {
    for args in [
        ["siklus", "naik", "P1", "T6", "--bukti-jenis", "bukti_bayar", "--bukti-nomor", "-", "--disetujui-oleh", "Managing Partner", "--tanggal", "2026-12-04"],
        ["siklus", "naik", "P1", "T6", "--bukti-jenis", "bukti_bayar", "--bukti-nomor", "TRF-20261204-0001", "--disetujui-oleh", "-", "--tanggal", "2026-12-04"],
        ["siklus", "naik", "P1", "T6", "--bukti-jenis", "bukti_bayar", "--bukti-nomor", "TRF-20261204-0001", "--disetujui-oleh", "Managing Partner", "--tanggal", "2099-01-01"],
        ["siklus", "naik", "P1", "T6", "--bukti-jenis", "billing", "--bukti-nomor", "47311261201050050", "--disetujui-oleh", "Managing Partner", "--tanggal", "2026-12-04"],
    ] {
        let (_d, p) = siap_db_t5();
        let o = atax(&p, &args);
        assert_eq!(o.status.code(), Some(1), "{args:?}\n{}", out(&o));
        assert_eq!(Db::buka(&p).unwrap().gerbang_terakhir("P1").unwrap(), Some(Gerbang::T5));
    }
}

#[test]
fn naik_t6_tanpa_berkas_ditolak() {
    let (_d, p) = siap_db_t5();
    let o = atax(&p, &["siklus", "naik", "P1", "T6", "--bukti-jenis", "bukti_bayar", "--bukti-nomor", "TRF-20261204-0001",
        "--disetujui-oleh", "Managing Partner", "--tanggal", "2026-12-04"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(out(&o).contains("berkas"));
}

#[test]
fn naik_t6_berkas_kosong_atau_bukan_dokumen_ditolak() {
    let (d, p) = siap_db_t5();
    let f = d.path().join("kosong.pdf");
    std::fs::write(&f, b"").unwrap();
    let o = atax(&p, &["siklus", "naik", "P1", "T6", "--bukti-jenis", "bukti_bayar", "--bukti-nomor", "TRF-20261204-0001",
        "--bukti-file", f.to_str().unwrap(), "--disetujui-oleh", "Managing Partner", "--tanggal", "2026-12-04"]);
    assert_eq!(o.status.code(), Some(1));
    assert_eq!(Db::buka(&p).unwrap().gerbang_terakhir("P1").unwrap(), Some(Gerbang::T5));
}

#[test]
fn audit9_verdict_bertitik_dua_wajib_alasan() {
    let (_d, p) = tmpdb();
    for verdict in ["CONDITIONAL:", "N/A:   "] {
        let hasil = atax(&p, &["core", "putuskan", "--judul", "Uji", "--start", "a", "--finish", "b",
            "--bukti", "c", "--alternatif", "d", "--countermodel", "e", "--verdict", verdict]);
        assert_eq!(hasil.status.code(), Some(1), "{verdict}");
    }
    assert!(Db::buka(&p).unwrap().daftar_keputusan().unwrap().is_empty());
}
