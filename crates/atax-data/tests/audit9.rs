mod common;
use atax_core::{BuktiRef, Gerbang, Persetujuan, Verdict};
use atax_data::{impor_base, DataError, Db};
#[cfg(unix)]
use atax_data::ekspor_xlsx;
use common::db_baru;
use std::path::Path;

fn periksa_tanggal(id: &str, valid: bool) {
    let dir = tempfile::tempdir().unwrap();
    let mut db = db_baru(dir.path());
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/audit9-mac.xlsx");
    let run = impor_base(&mut db, &path, "CONTOH").unwrap();
    if valid {
        assert_eq!(common::masa_akhir(&db, id).unwrap().to_string(), "2026-01-01");
    } else {
        assert!(run.cek.iter().any(|c| c.nama.contains(id) && c.verdict == Verdict::Fail));
        let count: i64 = db.conn().query_row("SELECT count(*) FROM objek WHERE id=?1", [id], |r| r.get(0)).unwrap();
        assert_eq!(count, 0);
    }
}
#[test]
fn epoch_mac_sel_tanggal() { periksa_tanggal("R919-PS-1", true); }
#[test]
fn epoch_mac_serial_polos() { periksa_tanggal("R919-PS-2", true); }
#[test]
fn durasi_bukan_tanggal() { periksa_tanggal("R919-PS-3", false); }
#[test]
fn jam_iso_rusak_ditolak() { periksa_tanggal("R919-PS-4", false); }

fn siklus(db: &Db) {
    db.conn().execute_batch("INSERT INTO klien(kode,nama) VALUES('UJI','Contoh');
      INSERT INTO toko(kode,klien) VALUES('R919','UJI');
      INSERT INTO objek(id,toko,jenis) VALUES('R919-PS','R919','PS');
      INSERT INTO pengurusan(id,objek,jenis) VALUES('P1','R919-PS','PJG');").unwrap();
}
#[test]
fn persetujuan_dini_diabaikan() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    siklus(&db);
    let klaim = Persetujuan { oleh: "Contoh".into(), tanggal: "2026-01-01".parse().unwrap() };
    db.naikkan_gerbang("P1", Gerbang::T0, None, Some(&klaim)).unwrap();
    let kosong: bool = db.conn().query_row("SELECT disetujui_oleh IS NULL AND tgl_persetujuan IS NULL FROM gerbang_log", [], |r| r.get(0)).unwrap();
    assert!(kosong);
}
#[test]
fn bukti_tanpa_hash_tetap_immutabel() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    siklus(&db);
    let mut nota = BuktiRef { jenis: "nota".into(), nomor: "UJI-1234".into(), berkas: None };
    for gate in [Gerbang::T0, Gerbang::T1, Gerbang::T2, Gerbang::T3] {
        db.naikkan_gerbang("P1", gate, Some(&nota), None).unwrap();
    }
    nota.berkas = Some("a".repeat(64));
    assert!(db.naikkan_gerbang("P1", Gerbang::T4, Some(&nota), None).is_err());
    assert_eq!(db.gerbang_terakhir("P1").unwrap(), Some(Gerbang::T3));
    assert!(db.conn().query_row("SELECT file_sha256 IS NULL FROM bukti", [], |r| r.get::<_,bool>(0)).unwrap());
}
#[test]
#[cfg(unix)]
fn ekspor_menolak_symlink_rusak() {
    let d = tempfile::tempdir().unwrap();
    let db = db_baru(d.path());
    let link = d.path().join("ekspor.xlsx");
    let target = d.path().join("belum-ada.xlsx");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    assert!(ekspor_xlsx(&db, &link).is_err());
    assert!(!target.exists());
}

#[test]
fn k2_sha256_hanya_satu_gerbang_dengan_persetujuan() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    siklus(&db);
    for (gate, jenis, nomor) in [
        (Gerbang::T0, "", ""), (Gerbang::T1, "", ""), (Gerbang::T2, "", ""),
        (Gerbang::T3, "surat", "S-1234"), (Gerbang::T4, "nota", "N-1234"),
        (Gerbang::T5, "skpd", "K-1234"),
    ] {
        let b = if jenis.is_empty() {
            None
        } else {
            Some(BuktiRef { jenis: jenis.into(), nomor: nomor.into(), berkas: None })
        };
        db.naikkan_gerbang("P1", gate, b.as_ref(), None).unwrap();
    }
    let persetujuan = Persetujuan {
        oleh: "Managing Partner".into(),
        tanggal: "2026-12-04".parse().unwrap(),
    };
    let sha = "a".repeat(64);
    let t6 = BuktiRef { jenis: "bukti_bayar".into(), nomor: "B-1234".into(), berkas: Some(sha.clone()) };
    db.naikkan_gerbang("P1", Gerbang::T6, Some(&t6), Some(&persetujuan)).unwrap();

    let t7 = BuktiRef { jenis: "sspd".into(), nomor: "S-5678".into(), berkas: Some(sha) };
    let err = db.naikkan_gerbang("P1", Gerbang::T7, Some(&t7), Some(&persetujuan))
        .expect_err("sha sama harus ditolak oleh aturan sha, bukan persetujuan");
    assert!(matches!(err, DataError::Format(ref msg) if msg.contains("satu sha256")));
    assert_eq!(db.gerbang_terakhir("P1").unwrap(), Some(Gerbang::T6));
}
