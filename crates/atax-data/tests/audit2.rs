mod common;
use atax_core::*;
use atax_data::*;
use common::*;

fn sik(status: &str, reg: &str, skpd: &str, bill: &str) -> [&'static str; 10] {
    let l = |s: &str| -> &'static str { Box::leak(s.to_string().into_boxed_str()) };
    ["R919-PS/2026-2027", "R919-PS", "2026-2027", "PJG", "", l(reg), l(skpd), l(bill), l(status), ""]
}

#[test]
fn bukti_isian_palsu_tidak_menaikkan_gerbang() {
    let d = tempfile::tempdir().unwrap();
    let x = buat_xlsx(d.path(), "a.xlsx", &[OBJ_OK], &[sik("SKPD + billing", "-", "belum", "belum")]);
    let mut db = db_baru(d.path());
    let r = impor_base(&mut db, &x, "ALFAMART").unwrap();
    assert_eq!(db.gerbang_terakhir("R919-PS/2026-2027").unwrap(), Some(Gerbang::T2));
    assert!(r.cek.iter().any(|c| c.nama.contains("R919-PS/2026-2027") && c.verdict == Verdict::Blocked));
}

#[test]
fn id_objek_ganda_ditolak_baris_kedua() {
    let d = tempfile::tempdir().unwrap();
    let dua = ["R919-PS", "R919", "PS", "999", "999", "2", "", ""];
    let x = buat_xlsx(d.path(), "b.xlsx", &[OBJ_OK, dua], &[]);
    let mut db = db_baru(d.path());
    let r = impor_base(&mut db, &x, "ALFAMART").unwrap();
    assert!(r.cek.iter().any(|c| c.nama == "objek R919-PS" && c.verdict == Verdict::Fail && c.teramati.contains("ganda")));
    let l: i64 = db.conn().query_row("SELECT lebar_cm FROM objek WHERE id='R919-PS'", [], |x| x.get(0)).unwrap();
    assert_eq!(l, 155);
}

#[test]
fn id_siklus_ganda_ditolak() {
    let d = tempfile::tempdir().unwrap();
    let x = buat_xlsx(d.path(), "c.xlsx", &[OBJ_OK], &[sik("Surat dibuat", "", "", ""), sik("Nota terbit", "003605/SPTPD", "", "")]);
    let mut db = db_baru(d.path());
    let r = impor_base(&mut db, &x, "ALFAMART").unwrap();
    assert!(r.cek.iter().any(|c| c.nama.contains("R919-PS/2026-2027") && c.verdict == Verdict::Fail && c.teramati.contains("ganda")));
    assert_eq!(db.gerbang_terakhir("R919-PS/2026-2027").unwrap(), Some(Gerbang::T2));
}

#[test]
fn tanggal_format_indonesia_diterima_teks_asal_ditolak() {
    let d = tempfile::tempdir().unwrap();
    let a = ["R919-PS", "R919", "PS", "155", "240", "2", "31/12/2026", ""];
    let b = ["R900-PS", "R900", "PS", "155", "240", "2", "kemarin", ""];
    let x = buat_xlsx(d.path(), "d.xlsx", &[a, b], &[]);
    let mut db = db_baru(d.path());
    let r = impor_base(&mut db, &x, "ALFAMART").unwrap();
    assert_eq!(masa_akhir(&db, "R919-PS"), Some(chrono::NaiveDate::from_ymd_opt(2026, 12, 31).unwrap()));
    assert!(r.cek.iter().any(|c| c.nama == "objek R900-PS" && c.verdict == Verdict::Fail));
}

#[test]
fn muka_kosong_bersyarat() {
    let d = tempfile::tempdir().unwrap();
    let a = ["R919-PS", "R919", "PS", "155", "240", "", "", ""];
    let x = buat_xlsx(d.path(), "e.xlsx", &[a], &[]);
    let mut db = db_baru(d.path());
    let r = impor_base(&mut db, &x, "ALFAMART").unwrap();
    assert!(r.cek.iter().any(|c| c.nama == "objek R919-PS" && matches!(c.verdict, Verdict::Conditional(_))));
}

#[test]
fn impor_ulang_berbeda_tidak_mengubah_baris_pengurusan() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    let x1 = buat_xlsx(d.path(), "f1.xlsx", &[OBJ_OK], &[sik("SKPD + billing", "003605/SPTPD", "003759/SKPD", "47311261201050050")]);
    impor_base(&mut db, &x1, "ALFAMART").unwrap();
    let x2 = buat_xlsx(d.path(), "f2.xlsx", &[OBJ_OK], &[sik("Nota terbit", "003605/SPTPD", "", "")]);
    let r = impor_base(&mut db, &x2, "ALFAMART").unwrap();
    assert!(r.cek.iter().any(|c| c.nama.contains("R919-PS/2026-2027") && c.verdict == Verdict::Blocked && c.teramati.contains("berbeda")));
    let skpd: Option<String> = db.conn().query_row("SELECT no_skpd FROM pengurusan WHERE id='R919-PS/2026-2027'", [], |x| x.get(0)).unwrap();
    assert_eq!(skpd.as_deref(), Some("003759/SKPD"));
}

#[test]
fn batal_tidak_bisa_dibuka_lewat_impor_ulang() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    let mut batal = sik("Batal", "", "", "");
    batal[9] = "T2";
    impor_base(&mut db, &buat_xlsx(d.path(), "g1.xlsx", &[OBJ_OK], &[batal]), "ALFAMART").unwrap();
    let r = impor_base(&mut db, &buat_xlsx(d.path(), "g2.xlsx", &[OBJ_OK], &[sik("Surat dibuat", "", "", "")]), "ALFAMART").unwrap();
    assert!(r.cek.iter().any(|c| c.nama.contains("R919-PS/2026-2027") && c.verdict == Verdict::Blocked));
    let s: String = db.conn().query_row("SELECT status_samping FROM pengurusan WHERE id='R919-PS/2026-2027'", [], |x| x.get(0)).unwrap();
    assert_eq!(s, "Batal");
}

#[test]
fn k5_impor_status_samping_mempertahankan_gerbang_berbukti() {
    let sid = "R919-PS/2026-2027";
    for status in ["Batal", "Tertahan"] {
        let d = tempfile::tempdir().unwrap();
        let mut db = db_baru(d.path());
        let mut baris = sik(status, "NOTA-1234", "", "");
        baris[9] = "T4";
        let xlsx = buat_xlsx(d.path(), "samping.xlsx", &[OBJ_OK], &[baris]);
        impor_base(&mut db, &xlsx, "ALFAMART").unwrap();

        let catatan: (String, Option<String>, String, String, String, String) = db.conn().query_row(
            "SELECT p.status_samping, l.dari, l.ke, l.sumber, l.bukti_jenis, l.bukti_nomor
             FROM pengurusan p JOIN gerbang_log l ON l.pengurusan=p.id WHERE p.id=?1",
            [sid],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
        ).unwrap();
        assert_eq!(
            catatan,
            (status.into(), Some("T0".into()), "T4".into(), "impor".into(), "nota".into(), "NOTA-1234".into()),
        );

        let bukti = BuktiRef { jenis: "billing".into(), nomor: "BILL-5678".into(), berkas: None };
        let galat = db.naikkan_gerbang(sid, Gerbang::T5, Some(&bukti), None).unwrap_err();
        assert!(matches!(galat, DataError::Format(pesan) if pesan.contains(status)));
        assert_eq!(db.gerbang_terakhir(sid).unwrap(), Some(Gerbang::T4));
    }
}

#[test]
fn sensor_berbagai_format() {
    for t in ["HP081234567890", "norek 1234567890", "No.Rek:9876543210", "BRI a/n Budi 0123456789", "wa +62 812 3456 7890", "0812-3456-7890"] {
        let (s, kena) = sensor(t);
        assert!(kena, "{t} -> {s}");
        assert!(s.chars().filter(|c| c.is_ascii_digit()).count() < 6, "{t} -> {s}");
    }
    for t in ["tanda terima 2026-12-01", "JL. MANURUKI 2 NO.87", "BILLBOARD 9.8 M X 2.3 M", "Perwali 23/2024"] {
        assert_eq!(sensor(t), (t.to_string(), false), "{t}");
    }
}
