use atax_core::*;
use atax_data::*;
use chrono::NaiveDate;

fn db_baru() -> (tempfile::TempDir, Db) {
    let d = tempfile::tempdir().unwrap();
    let db = Db::buka(&d.path().join("atax.db")).unwrap();
    (d, db)
}

fn isi_satu_pengurusan(db: &mut Db) {
    db.conn().execute_batch(
        "INSERT INTO klien(kode,nama) VALUES('ALFAMART','Alfamart');
         INSERT INTO wilayah(kode,nama) VALUES('BRU','Kabupaten Barru');
         INSERT INTO toko(kode,klien,nama,wilayah,status) VALUES('R919','ALFAMART','Tuwung','BRU','aktif');
         INSERT INTO objek(id,toko,jenis) VALUES('R919-PS','R919','PS');
         INSERT INTO pengurusan(id,objek,periode,jenis) VALUES('P1','R919-PS','2026-2027','PJG');").unwrap();
    db.naikkan_gerbang("P1", Gerbang::T0, None, None).unwrap();
}

fn jumlah_log(db: &Db, id: &str) -> i64 {
    db.conn().query_row("SELECT COUNT(*) FROM gerbang_log WHERE pengurusan=?1", [id], |r| r.get(0)).unwrap()
}

#[test]
fn buka_dua_kali_aman() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("atax.db");
    Db::buka(&p).unwrap();
    Db::buka(&p).unwrap();
}

#[test]
fn objek_tanpa_toko_ditolak() {
    let (_d, db) = db_baru();
    assert!(db.conn().execute("INSERT INTO objek(id,toko,jenis) VALUES('R999-PS','R999','PS')", []).is_err());
}

#[test]
fn gerbang_loncat_ditolak_dan_tidak_tercatat() {
    let (_d, mut db) = db_baru();
    isi_satu_pengurusan(&mut db);
    assert!(db.naikkan_gerbang("P1", Gerbang::T2, None, None).is_err());
    assert_eq!(jumlah_log(&db, "P1"), 1);
    db.naikkan_gerbang("P1", Gerbang::T1, None, None).unwrap();
    assert_eq!(db.gerbang_terakhir("P1").unwrap(), Some(Gerbang::T1));
}

#[test]
fn gerbang_t6_butuh_persetujuan_tercatat() {
    let (_d, mut db) = db_baru();
    isi_satu_pengurusan(&mut db);
    for g in [Gerbang::T1, Gerbang::T2, Gerbang::T3, Gerbang::T4, Gerbang::T5] {
        let b = BuktiRef { jenis: g.jenis_bukti().first().copied().unwrap_or("").into(), nomor: "003605/2026".into(), berkas: None };
        db.naikkan_gerbang("P1", g, Some(&b), None).unwrap();
    }
    let b = BuktiRef { jenis: "bukti_bayar".into(), nomor: "TRF-20261204-0001".into(), berkas: Some("a".repeat(64)) };
    assert!(db.naikkan_gerbang("P1", Gerbang::T6, Some(&b), None).is_err());
    let s = Persetujuan { oleh: "Managing Partner".into(), tanggal: NaiveDate::from_ymd_opt(2026, 12, 4).unwrap() };
    db.naikkan_gerbang("P1", Gerbang::T6, Some(&b), Some(&s)).unwrap();
    let oleh: String = db.conn().query_row(
        "SELECT disetujui_oleh FROM gerbang_log WHERE pengurusan='P1' AND ke='T6'", [], |r| r.get(0)).unwrap();
    assert_eq!(oleh, "Managing Partner");
}

#[test]
fn pengurusan_tak_dikenal_ditolak() {
    let (_d, mut db) = db_baru();
    assert!(db.naikkan_gerbang("TIDAK-ADA", Gerbang::T0, None, None).is_err());
}

#[test]
fn keputusan_dan_run_tersimpan() {
    let (_d, db) = db_baru();
    let k = Keputusan {
        id: id_baru("K"), waktu: sekarang_wita(), judul: "Uji".into(), start: "a".into(), finish: "b".into(),
        bukti: "c".into(), alternatif: "d".into(), countermodel: "e".into(), verdict: Verdict::Pass,
        disetujui_oleh: Some("Managing Partner".into()), hasil_teramati: None,
    };
    db.simpan_keputusan(&k).unwrap();
    let daftar = db.daftar_keputusan().unwrap();
    assert_eq!(daftar.len(), 1);
    assert_eq!(daftar[0], k);
    let mut r = RunRecord::baru("Tax.Core");
    r.tambah("uji", "1", "1", Verdict::Pass);
    db.simpan_run(&r).unwrap();
    let n: i64 = db.conn().query_row("SELECT COUNT(*) FROM run", [], |x| x.get(0)).unwrap();
    assert_eq!(n, 1);
}
