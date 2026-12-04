use atax_core::nomor_bukti_sah;

#[test]
fn k3_nomor_bukti_tidak_menerima_nomor_hp() {
    assert!(!nomor_bukti_sah("081234567890"));
    assert!(!nomor_bukti_sah("+6281234567890"));
    assert!(nomor_bukti_sah("123456789012345678"));
}

#[test]
fn k3_nomor_hp_awalan_62_tanpa_plus_ditolak() {
    let nomor = format!("628{}", "0".repeat(9));
    let berkelompok = format!("62-8-{}-{}", "0".repeat(4), "0".repeat(5));
    assert!(!nomor_bukti_sah(&nomor));
    assert!(!nomor_bukti_sah(&berkelompok));
    assert!(nomor_bukti_sah(&format!("628{}", "0".repeat(13))));
}
