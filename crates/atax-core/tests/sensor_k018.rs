use atax_core::sensor;

#[test]
fn k4_k018_examples() {
    for s in ["0812,3456,7890", "0812x3456x7890", "0812 3456 7890"] {
        assert!(sensor(s).1, "{s} harus disensor");
    }
    for s in [
        "2026-12-04 20:55",
        "20261204T194300",
        "Rp 1.250.000.000",
        "Rp1,250,000,000",
        "?1, ?2, ?3",
    ] {
        assert!(!sensor(s).1, "{s} harus utuh");
    }
}

#[test]
fn k4_slash_requires_three_digit_groups() {
    assert!(!sensor("R802-BS-2/2024-2025").1);
    assert!(!sensor("974/123/Bapenda/2026").1);
}
