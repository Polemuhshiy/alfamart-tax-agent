mod common;
use atax_core::*;
use atax_data::*;
use common::*;

fn json_run(db: &Db) -> String {
    db.conn().query_row("SELECT group_concat(json) FROM run", [], |x| x.get(0)).unwrap()
}

#[test]
fn pesan_galat_tidak_membocorkan_nomor() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    let x = buat_xlsx(d.path(), "1.xlsx", &[["R919-PS", "R919", "PS", "0812\t3456\t7890", "240", "2", "", ""]],
        &[["R919-PS/1", "R919-PS", "2026", "PJG\u{200b}0812345\u{200b}67890", "", "", "", "", "Surat dibuat", ""]]);
    let r = impor_base(&mut db, &x, "ALFAMART").unwrap();
    db.simpan_run(&r).unwrap();
    let j = json_run(&db);
    // Periksa hanya bagian "cek" (pesan ke pengguna). Timestamp run memakai
    // nanodetik, sehingga deret seperti "3456" bisa muncul secara kebetulan
    // (~0,1% per run) dan membuat tes merah acak — bukan kebocoran.
    let cek = j.split("\"cek\":").nth(1).expect("json run memuat cek");
    assert!(!cek.contains("3456") && !cek.contains("67890"), "{j}");
}

#[test]
fn id_objek_tidak_boleh_memuat_nomor_panjang() {
    assert!("R157-BB-812345678".parse::<ObjekId>().is_err());
    assert!("R157-BB-2".parse::<ObjekId>().is_ok());
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    let r = impor_base(&mut db, &buat_xlsx(d.path(), "1.xlsx", &[["R919-PS-812345678", "R919", "PS", "155", "240", "2", "", ""]], &[]), "ALFAMART").unwrap();
    assert_eq!(db.hitung("objek").unwrap(), 0);
    db.simpan_run(&r).unwrap();
    assert!(!json_run(&db).contains("812345678"));
}

#[test]
fn kolom_bukti_pengurusan_hanya_yang_dipakai_dan_baku() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    let x = buat_xlsx(d.path(), "1.xlsx", &[OBJ_OK],
        &[["R919-PS/2026-2027", "R919-PS", "2026-2027", "PJG", "", "003605/sptpd", "SKPD-9999", "BILL-1234", "Nota terbit", ""]]);
    impor_base(&mut db, &x, "ALFAMART").unwrap();
    let (reg, skpd, bill): (Option<String>, Option<String>, Option<String>) = db.conn().query_row(
        "SELECT no_reg_nota,no_skpd,kode_billing FROM pengurusan WHERE id='R919-PS/2026-2027'", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap();
    assert_eq!((reg.as_deref(), skpd, bill), (Some("003605/SPTPD"), None, None));
}

#[test]
fn keputusan_id_sama_tidak_menimpa() {
    let d = tempfile::tempdir().unwrap();
    let db = db_baru(d.path());
    let k = Keputusan {
        id: "K-1".into(), waktu: sekarang_wita(), judul: "pertama".into(), start: "".into(), finish: "".into(), bukti: "".into(),
        alternatif: "".into(), countermodel: "".into(), verdict: Verdict::Pass, disetujui_oleh: None, hasil_teramati: None,
    };
    db.simpan_keputusan(&k).unwrap();
    assert!(db.simpan_keputusan(&Keputusan { judul: "kedua".into(), ..k.clone() }).is_err());
    assert_eq!(db.daftar_keputusan().unwrap()[0].judul, "pertama");
}
