use atax_core::*;

fn cek(v: Verdict) -> Cek {
    Cek { nama: "uji".into(), diharapkan: "x".into(), teramati: "x".into(), verdict: v }
}

#[test]
fn verdict_akhir_urutan() {
    let mut r = RunRecord::baru("Tax.Data");
    assert_eq!(r.verdict_akhir(), Verdict::NotRun);
    r.cek.push(cek(Verdict::Pass));
    assert_eq!(r.verdict_akhir(), Verdict::Pass);
    r.cek.push(cek(Verdict::NA("bukan wilayah ini".into())));
    assert_eq!(r.verdict_akhir(), Verdict::Pass);
    r.cek.push(cek(Verdict::NotRun));
    assert_eq!(r.verdict_akhir(), Verdict::NotRun);
    r.cek.push(cek(Verdict::Blocked));
    assert_eq!(r.verdict_akhir(), Verdict::Blocked);
    r.cek.push(cek(Verdict::Fail));
    assert_eq!(r.verdict_akhir(), Verdict::Fail);
}

#[test]
fn conditional_bertahan_bila_tak_ada_yang_lebih_buruk() {
    let mut r = RunRecord::baru("Tax.Core");
    r.cek.push(cek(Verdict::Pass));
    r.cek.push(cek(Verdict::Conditional("menunggu konfirmasi".into())));
    assert!(matches!(r.verdict_akhir(), Verdict::Conditional(_)));
}

#[test]
fn waktu_wita() {
    assert_eq!(sekarang_wita().offset().local_minus_utc(), 8 * 3600);
}

#[test]
fn id_run_unik_dan_berformat() {
    let a = RunRecord::baru("Tax.Core");
    let b = RunRecord::baru("Tax.Core");
    assert!(a.id.starts_with("RUN-"));
    assert_ne!(a.id, b.id);
}

#[test]
fn ringkasan_memuat_agen_dan_verdict() {
    let mut r = RunRecord::baru("Tax.Data");
    r.cek.push(cek(Verdict::Pass));
    let t = r.ringkasan();
    assert!(t.contains("Tax.Data") && t.contains("PASS") && t.contains("WITA"));
}

#[test]
fn sha256_file_hex() {
    let d = std::env::temp_dir().join("atax_sha_uji.txt");
    std::fs::write(&d, b"abc").unwrap();
    assert_eq!(
        sha256_file(&d).unwrap(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
