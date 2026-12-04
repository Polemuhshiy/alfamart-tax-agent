use atax_data::periksa_berkas;
use std::fs;

#[test]
fn k1_pdf_palsu_ditolak() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("palsu.pdf");
    let mut b = b"%PDF-1.4\nteks\n".to_vec();
    b.extend(std::iter::repeat(0u8).take(3000));
    fs::write(&p, b).unwrap();
    assert!(periksa_berkas(&p).is_err());
}
