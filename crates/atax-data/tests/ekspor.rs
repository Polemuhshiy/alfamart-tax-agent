mod common;
use atax_data::*;
use common::*;

fn baris_objek(db: &Db) -> Vec<String> {
    let mut st = db.conn().prepare(
        "SELECT id||'|'||toko||'|'||jenis||'|'||ifnull(lebar_cm,'')||'|'||ifnull(tinggi_cm,'')||'|'||ifnull(muka,'')||'|'||ifnull(masa_akhir,'')||'|'||ifnull(status,'') FROM objek ORDER BY id").unwrap();
    st.query_map([], |r| r.get(0)).unwrap().map(|x| x.unwrap()).collect()
}

#[test]
fn ekspor_lalu_impor_ulang_identik() {
    let d = tempfile::tempdir().unwrap();
    let x = buat_fixture(d.path());
    let mut db = db_baru(d.path());
    impor_base(&mut db, &x, "ALFAMART").unwrap();
    let out = d.path().join("ekspor.xlsx");
    let r = ekspor_xlsx(&db, &out).unwrap();
    assert_eq!(r.agen_utama, "Tax.Data");
    let mut db2 = db_baru(d.path());
    impor_base(&mut db2, &out, "ALFAMART").unwrap();
    assert_eq!(baris_objek(&db), baris_objek(&db2));
    assert_eq!(db.hitung("foto").unwrap(), db2.hitung("foto").unwrap());
    assert_eq!(db.hitung("pengurusan").unwrap(), db2.hitung("pengurusan").unwrap());
    assert_eq!(gerbang_terakhir(&db2, "R157-BB/2024-2025"), Some(atax_core::Gerbang::T2));
}
