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

#[test]
fn k3_nomor_hp_awalan_0062_ditolak() {
    // Bentuk internasional tanpa plus: 0062 812...
    assert!(!nomor_bukti_sah("00628123456789"));
    assert!(!nomor_bukti_sah("00-62-812-3456-7890"));
    // Nomor bukti sah yang panjang tetap diterima.
    assert!(nomor_bukti_sah("123456789012345678"));
}
