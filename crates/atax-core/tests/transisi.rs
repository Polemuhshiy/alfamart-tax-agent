use atax_core::*;
use chrono::NaiveDate;

fn b() -> BuktiRef {
    BuktiRef { jenis: "nota".into(), nomor: "REG-1".into() }
}
fn s() -> Persetujuan {
    Persetujuan { oleh: "Managing Partner".into(), tanggal: NaiveDate::from_ymd_opt(2026, 12, 4).unwrap() }
}

#[test]
fn awal_hanya_t0() {
    assert!(periksa_transisi(None, Gerbang::T0, None, None).is_ok());
    assert!(matches!(periksa_transisi(None, Gerbang::T2, None, None), Err(TolakTransisi::Loncat { .. })));
}

#[test]
fn tidak_boleh_loncat() {
    assert!(matches!(
        periksa_transisi(Some(Gerbang::T2), Gerbang::T4, Some(&b()), None),
        Err(TolakTransisi::Loncat { .. })
    ));
}

#[test]
fn mundur_atau_diam_ditolak() {
    assert!(matches!(periksa_transisi(Some(Gerbang::T4), Gerbang::T3, Some(&b()), None), Err(TolakTransisi::Mundur)));
    assert!(matches!(periksa_transisi(Some(Gerbang::T4), Gerbang::T4, Some(&b()), None), Err(TolakTransisi::Mundur)));
}

#[test]
fn t1_t2_tanpa_bukti_boleh() {
    assert!(periksa_transisi(Some(Gerbang::T0), Gerbang::T1, None, None).is_ok());
}

#[test]
fn t3_wajib_bukti() {
    assert!(matches!(
        periksa_transisi(Some(Gerbang::T2), Gerbang::T3, None, None),
        Err(TolakTransisi::TanpaBukti(Gerbang::T3))
    ));
}

#[test]
fn bukti_kosong_tidak_dihitung() {
    let kosong = BuktiRef { jenis: "nota".into(), nomor: "  ".into() };
    assert!(matches!(
        periksa_transisi(Some(Gerbang::T3), Gerbang::T4, Some(&kosong), None),
        Err(TolakTransisi::TanpaBukti(Gerbang::T4))
    ));
}

#[test]
fn t6_wajib_persetujuan() {
    let e = periksa_transisi(Some(Gerbang::T5), Gerbang::T6, Some(&b()), None).unwrap_err();
    assert!(matches!(e, TolakTransisi::TanpaPersetujuan(Gerbang::T6)));
    assert!(e.to_string().contains("persetujuan"));
    assert!(periksa_transisi(Some(Gerbang::T5), Gerbang::T6, Some(&b()), Some(&s())).is_ok());
}
