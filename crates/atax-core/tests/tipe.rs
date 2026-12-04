use atax_core::*;

#[test]
fn objek_id_bolak_balik() {
    for s in ["R157-BB", "R511-PS-2", "X-BRU-01-SS"] {
        assert_eq!(s.parse::<ObjekId>().unwrap().to_string(), s);
    }
    assert_eq!("R157-BB".parse::<ObjekId>().unwrap().toko, "R157");
    assert_eq!("X-BRU-01-SS".parse::<ObjekId>().unwrap().toko, "X-BRU-01");
    assert_eq!("R511-PS-2".parse::<ObjekId>().unwrap().urut, Some(2));
    assert!("R157-ZZ".parse::<ObjekId>().is_err());
    assert!("".parse::<ObjekId>().is_err());
}

#[test]
fn label_gerbang() {
    assert_eq!(Gerbang::dari_label("surat  dibuat"), Some(Gerbang::T2));
    assert_eq!(Gerbang::dari_label("SKPD + billing"), Some(Gerbang::T5));
    assert_eq!(Gerbang::dari_label(" Selesai "), Some(Gerbang::T9));
    assert_eq!(Gerbang::dari_label("Lunas?"), None);
    assert_eq!(Gerbang::T5.label(), "SKPD + billing");
    assert_eq!(Gerbang::T7.indeks(), 7);
    assert_eq!(StatusSamping::dari_label("Selisih"), Some(StatusSamping::Selisih));
}

#[test]
fn pengurusan_kombinasi_ditolak() {
    assert_eq!("PJG".parse::<JenisPengurusan>().unwrap(), JenisPengurusan::PJG);
    assert!("PJG + PBR".parse::<JenisPengurusan>().is_err());
}

#[test]
fn verdict_teks() {
    assert_eq!(Verdict::NotRun.to_string(), "NOT RUN");
    assert_eq!(Verdict::NA("bukan Makassar".into()).to_string(), "N/A: bukan Makassar");
    assert_eq!(Verdict::Pass.to_string(), "PASS");
}
