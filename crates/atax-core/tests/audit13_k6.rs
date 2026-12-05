use atax_core::Verdict;
use std::str::FromStr;

#[test]
fn k6_alasan_kosong_ditolak() {
    for s in ["CONDITIONAL::", "N/A: .", "N/A: --"] {
        assert!(Verdict::from_str(s).is_err(), "{s}");
    }
}
