mod common;
use atax_core::*;
use atax_data::*;
use common::*;

fn sik(status: &str, reg: &str, skpd: &str, bill: &str) -> [&'static str; 10] {
    let l = |s: &str| -> &'static str { Box::leak(s.to_string().into_boxed_str()) };
    ["R919-PS/2026-2027", "R919-PS", "2026-2027", "PJG", "", l(reg), l(skpd), l(bill), l(status), ""]
}

#[test]
fn impor_ulang_tidak_menimpa_objek_dan_toko() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    impor_base(&mut db, &buat_xlsx(d.path(), "1.xlsx", &[OBJ_OK], &[]), "ALFAMART").unwrap();
    let ubah = ["R919-PS", "R919", "PS", "1", "1", "9", "", ""];
    let r = impor_base(&mut db, &buat_xlsx(d.path(), "2.xlsx", &[ubah], &[]), "ALFAMART").unwrap();
    assert!(r.cek.iter().any(|c| c.nama == "objek R919-PS" && c.verdict == Verdict::Blocked && c.teramati.contains("berbeda")));
    let (l, m): (i64, i64) = db.conn().query_row("SELECT lebar_cm, muka FROM objek WHERE id='R919-PS'", [], |x| Ok((x.get(0)?, x.get(1)?))).unwrap();
    assert_eq!((l, m), (155, 2));
    assert_ne!(r.verdict_akhir(), Verdict::Pass);
}

#[test]
fn impor_ulang_tidak_mengubah_jenis_pengurusan() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    impor_base(&mut db, &buat_xlsx(d.path(), "1.xlsx", &[OBJ_OK], &[sik("Surat dibuat", "", "", "")]), "ALFAMART").unwrap();
    let mut pbr = sik("Surat dibuat", "", "", "");
    pbr[3] = "PBR";
    let r = impor_base(&mut db, &buat_xlsx(d.path(), "2.xlsx", &[OBJ_OK], &[pbr]), "ALFAMART").unwrap();
    assert!(r.cek.iter().any(|c| c.nama.contains("R919-PS/2026-2027") && c.verdict == Verdict::Blocked));
    let j: String = db.conn().query_row("SELECT jenis FROM pengurusan WHERE id='R919-PS/2026-2027'", [], |x| x.get(0)).unwrap();
    assert_eq!(j, "PJG");
}

#[test]
fn impor_ulang_file_sama_tetap_pass() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    let x = buat_xlsx(d.path(), "1.xlsx", &[OBJ_OK], &[sik("Surat dibuat", "", "", "")]);
    impor_base(&mut db, &x, "ALFAMART").unwrap();
    let r = impor_base(&mut db, &x, "ALFAMART").unwrap();
    assert_eq!(r.verdict_akhir(), Verdict::Pass, "{}", r.ringkasan());
}

#[test]
fn bukti_berkata_belum_ditolak() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    let x = buat_xlsx(d.path(), "1.xlsx", &[OBJ_OK], &[sik("SKPD + billing", "003605/SPTPD/2026", "SKPD menunggu 2026", "billing tbd 2026")]);
    impor_base(&mut db, &x, "ALFAMART").unwrap();
    assert_eq!(db.gerbang_terakhir("R919-PS/2026-2027").unwrap(), Some(Gerbang::T4));
}

#[test]
fn tanggal_tidak_masuk_akal_ditolak() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    // masa awal > masa akhir: builder hanya punya kolom akhir, jadi uji lewat Tgl SPK masa depan + awal>akhir di fixture khusus
    let mut s = sik("Surat dibuat", "", "", "");
    s[0] = "R919-PS/2099";
    let x = buat_xlsx(d.path(), "1.xlsx", &[OBJ_OK], &[s]);
    // Tgl SPK diisi lewat fixture tambahan
    let x2 = tambah_kolom(&x, "Siklus", "Tgl SPK Diterima", "2099-01-01");
    let r = impor_base(&mut db, &x2, "ALFAMART").unwrap();
    assert!(r.cek.iter().any(|c| c.nama.contains("R919-PS/2099") && c.verdict == Verdict::Fail));
    let x3 = tambah_kolom(&buat_xlsx(d.path(), "3.xlsx", &[["R900-PS", "R900", "PS", "155", "240", "2", "2025-01-01", ""]], &[]), "Objek", "Masa Berlaku Awal", "2026-06-01");
    let r = impor_base(&mut db, &x3, "ALFAMART").unwrap();
    assert!(r.cek.iter().any(|c| c.nama == "objek R900-PS" && c.verdict == Verdict::Fail));
}

#[test]
fn sensor_format_lain_dan_semua_kolom_teks() {
    for t in ["(0812) 3456-7890", "0812/3456/7890", "0812_3456_7890", "123/456/789/0"] {
        assert!(sensor(t).1, "{t}");
    }
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    let x = tambah_kolom(&buat_xlsx(d.path(), "1.xlsx", &[OBJ_OK], &[]), "Objek", "Ukuran di Nota Bapenda", "hub 0812/3456/7890");
    impor_base(&mut db, &x, "ALFAMART").unwrap();
    let u: String = db.conn().query_row("SELECT ukuran_nota FROM objek WHERE id='R919-PS'", [], |x| x.get(0)).unwrap();
    assert!(!u.contains("3456"), "{u}");
}

#[test]
fn keputusan_tersensor_saat_disimpan() {
    let d = tempfile::tempdir().unwrap();
    let db = db_baru(d.path());
    let k = Keputusan {
        id: "K-1".into(), waktu: sekarang_wita(), judul: "transfer ke rek 1234567890123".into(), start: "".into(),
        finish: "".into(), bukti: "".into(), alternatif: "".into(), countermodel: "".into(), verdict: Verdict::Pass,
        disetujui_oleh: Some("Managing Partner 081234567890".into()), hasil_teramati: None,
    };
    db.simpan_keputusan(&k).unwrap();
    let k2 = &db.daftar_keputusan().unwrap()[0];
    assert!(!k2.judul.contains("4567890123") && !k2.disetujui_oleh.as_deref().unwrap().contains("34567890"));
}
