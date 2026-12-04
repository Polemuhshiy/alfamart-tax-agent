use atax_core::nomor_bukti_sah;

#[test]
fn k3_nomor_bukti_tidak_menerima_nomor_hp() {
    assert!(!nomor_bukti_sah("081234567890"));
    assert!(!nomor_bukti_sah("+6281234567890"));
    assert!(nomor_bukti_sah("123456789012345678"));
}
