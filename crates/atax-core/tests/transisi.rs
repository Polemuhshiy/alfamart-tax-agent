use atax_core::*;
use chrono::NaiveDate;

fn hari_ini() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 4).unwrap()
}
/// Bukti yang sah untuk gerbang tujuan.
fn bk(ke: Gerbang) -> BuktiRef {
    let jenis = match ke {
        Gerbang::T3 => "surat",
        Gerbang::T4 => "nota",
        Gerbang::T5 => "billing",
        Gerbang::T6 => "bukti_bayar",
        Gerbang::T7 => "sspd",
        _ => "resi",
    };
    BuktiRef { jenis: jenis.into(), nomor: "003605/SPTPD/2026".into() }
}
fn b() -> BuktiRef {
    bk(Gerbang::T4)
}
fn s() -> Persetujuan {
    Persetujuan { oleh: "Managing Partner".into(), tanggal: hari_ini() }
}

#[test]
fn awal_hanya_t0() {
    assert!(periksa_transisi(None, Gerbang::T0, None, None, hari_ini()).is_ok());
    assert!(matches!(periksa_transisi(None, Gerbang::T2, None, None, hari_ini()), Err(TolakTransisi::Loncat { .. })));
}

#[test]
fn tidak_boleh_loncat() {
    assert!(matches!(
        periksa_transisi(Some(Gerbang::T2), Gerbang::T4, Some(&b()), None, hari_ini()),
        Err(TolakTransisi::Loncat { .. })
    ));
}

#[test]
fn mundur_atau_diam_ditolak() {
    assert!(matches!(periksa_transisi(Some(Gerbang::T4), Gerbang::T3, Some(&b()), None, hari_ini()), Err(TolakTransisi::Mundur)));
    assert!(matches!(periksa_transisi(Some(Gerbang::T4), Gerbang::T4, Some(&b()), None, hari_ini()), Err(TolakTransisi::Mundur)));
}

#[test]
fn t1_t2_tanpa_bukti_boleh() {
    assert!(periksa_transisi(Some(Gerbang::T0), Gerbang::T1, None, None, hari_ini()).is_ok());
}

#[test]
fn t3_wajib_bukti() {
    assert!(matches!(
        periksa_transisi(Some(Gerbang::T2), Gerbang::T3, None, None, hari_ini()),
        Err(TolakTransisi::TanpaBukti(Gerbang::T3))
    ));
}

#[test]
fn bukti_kosong_tidak_dihitung() {
    let kosong = BuktiRef { jenis: "nota".into(), nomor: "  ".into() };
    assert!(matches!(
        periksa_transisi(Some(Gerbang::T3), Gerbang::T4, Some(&kosong), None, hari_ini()),
        Err(TolakTransisi::TanpaBukti(Gerbang::T4))
    ));
}

#[test]
fn t6_wajib_persetujuan() {
    let e = periksa_transisi(Some(Gerbang::T5), Gerbang::T6, Some(&bk(Gerbang::T6)), None, hari_ini()).unwrap_err();
    assert!(matches!(e, TolakTransisi::TanpaPersetujuan(Gerbang::T6)));
    assert!(e.to_string().contains("persetujuan"));
    assert!(periksa_transisi(Some(Gerbang::T5), Gerbang::T6, Some(&bk(Gerbang::T6)), Some(&s()), hari_ini()).is_ok());
}

#[test]
fn bukti_isian_palsu_ditolak() {
    for nomor in ["-", "belum", "?", "n/a", "tidak ada", "xx"] {
        let palsu = BuktiRef { jenis: "nota".into(), nomor: nomor.into() };
        assert!(matches!(periksa_transisi(Some(Gerbang::T3), Gerbang::T4, Some(&palsu), None, hari_ini()), Err(TolakTransisi::TanpaBukti(_))), "{nomor}");
    }
}

#[test]
fn jenis_bukti_harus_cocok_dengan_gerbang() {
    let salah = BuktiRef { jenis: "billing".into(), nomor: "47311261201050050".into() };
    assert!(matches!(periksa_transisi(Some(Gerbang::T5), Gerbang::T6, Some(&salah), Some(&s()), hari_ini()), Err(TolakTransisi::BuktiTidakCocok { .. })));
}

#[test]
fn persetujuan_palsu_ditolak() {
    let bayar = bk(Gerbang::T6);
    for (oleh, tgl) in [("-", hari_ini()), ("Tax Data Analyst", hari_ini()), ("Managing Partner", NaiveDate::from_ymd_opt(2099, 1, 1).unwrap())] {
        let p = Persetujuan { oleh: oleh.into(), tanggal: tgl };
        assert!(matches!(periksa_transisi(Some(Gerbang::T5), Gerbang::T6, Some(&bayar), Some(&p), hari_ini()), Err(TolakTransisi::TanpaPersetujuan(_))), "{oleh} {tgl}");
    }
}
