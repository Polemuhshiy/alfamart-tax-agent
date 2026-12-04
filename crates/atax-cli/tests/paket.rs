use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use tempfile::{tempdir, TempDir};

const CORE: &str = "alfamart-tax-agent/references/seeds-core";
fn put(root: &Path, name: &str, body: &str) {
    let p = root.join(name);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, body).unwrap();
}
fn fixture() -> TempDir {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    put(root, &format!("{CORE}/example.md"), "contoh");
    let hash = atax_core::sha256_file(&root.join(CORE).join("example.md")).unwrap();
    put(
        root,
        "PROVENANCE.md",
        &format!("```\n{hash}  example.md\n```"),
    );
    let mut core="---\nname: alfamart-tax-agent\ndescription: Use for tests\n---\n| Jabatan | Status | Skill | Dipakai untuk |\n|---|---|---|---|\n".to_owned();
    let mut register = "| Skill | Versi | Pangkat |\n|---|---|---|\n".to_owned();
    for i in 0..11 {
        let role = format!("atax-role-{i}");
        put(
            root,
            &format!("roles/{role}/SKILL.md"),
            &format!("---\nname: {role}\ndescription: Use for tests\n---"),
        );
        core.push_str(&format!("| Role {i} | uji | `{role}` | uji |\n"));
        register.push_str(&format!("| {role} | satu | Prajurit |\n"));
    }
    put(root, "alfamart-tax-agent/SKILL.md", &core);
    put(root, "docs/pangkat-skill.md", &register);
    put(
        root,
        "alfamart-tax-agent/references/pangkat-skill.md",
        "| Pangkat | Syarat |\n|---|---|\n| Prajurit (awal) | uji |",
    );
    put(root, "README.md", "contoh");
    put(root, "AGENTS.md", "[baca](README.md)");
    tmp
}
fn run(root: &Path, explicit: bool) -> Value {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_atax"));
    cmd.current_dir(root).args(["periksa", "paket"]);
    if explicit {
        cmd.arg("--root").arg(root);
    }
    let o = cmd.output().unwrap();
    let text = String::from_utf8(o.stdout).unwrap();
    assert!(
        !text.to_lowercase().contains("live") && !text.to_lowercase().contains("siap produksi")
    );
    let j: Value = serde_json::from_str(&text).expect("perintah harus menghasilkan JSON");
    let checks = j["checks"].as_array().unwrap();
    assert_eq!(checks.len(), 6);
    for row in checks {
        assert!(row["check"].is_string() && row["detail"].is_array());
    }
    let failed = checks.iter().filter(|r| r["status"] == "FAIL").count();
    assert_eq!(j["summary"]["failed"], failed);
    assert_eq!(o.status.code(), Some(i32::from(failed > 0)));
    assert!(!root.join("atax.db").exists());
    j
}
fn check(root: &Path, name: &str, status: &str) {
    assert_eq!(
        run(root, true)["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["check"] == name)
            .unwrap()["status"],
        status
    );
}
#[test]
fn k1_crlf_seed_ditolak() {
    let t = fixture();
    let p = t.path().join(CORE).join("example.md");
    std::fs::write(&p, b"contoh\r\n").unwrap();
    check(t.path(), "integritas", "FAIL");
}
#[test]
fn k1_hash_dan_daftar() {
    let t = fixture();
    let r = t.path();
    let p = r.join(CORE).join("example.md");
    check(r, "integritas", "PASS");
    fs::write(&p, "Contoh").unwrap();
    check(r, "integritas", "FAIL");
    fs::remove_file(p).unwrap();
    check(r, "integritas", "FAIL");
    put(r, &format!("{CORE}/example.md"), "contoh");
    put(r, &format!("{CORE}/extra.md"), "extra");
    check(r, "integritas", "FAIL");
}
#[test]
fn k2_frontmatter() {
    let t = fixture();
    put(t.path(), "roles/atax-role-0/SKILL.md", "rusak");
    check(t.path(), "frontmatter", "FAIL");
}
#[test]
fn k3_jabatan() {
    let t = fixture();
    let p = t.path().join("alfamart-tax-agent/SKILL.md");
    let s = fs::read_to_string(&p).unwrap();
    fs::write(
        p,
        s.lines()
            .filter(|s| !s.contains("atax-role-1`"))
            .collect::<Vec<_>>()
            .join("\n"),
    )
    .unwrap();
    check(t.path(), "jabatan", "FAIL");
}
#[test]
fn k4_pangkat() {
    let t = fixture();
    let p = t.path().join("docs/pangkat-skill.md");
    let s = fs::read_to_string(&p).unwrap();
    fs::write(p, s.replacen("Prajurit", "Asing", 1)).unwrap();
    check(t.path(), "pangkat", "FAIL");
}
#[test]
fn k5_tautan() {
    let t = fixture();
    put(t.path(), "docs/test.md", "[hilang](hilang.md#bagian)");
    check(t.path(), "tautan", "FAIL");
}
#[test]
fn k6_sensor() {
    let t = fixture();
    put(t.path(), "docs/test.md", &"1".repeat(10));
    check(t.path(), "privasi", "FAIL");
}
#[test]
fn k6_hash() {
    let t = fixture();
    put(
        t.path(),
        "PROVENANCE.md",
        &format!("checksum {}abcd", "1".repeat(60)),
    );
    check(t.path(), "privasi", "PASS");
}
#[test]
fn k6_izin() {
    let t = fixture();
    let r = t.path();
    put(r, "docs/test.md", &"1".repeat(10));
    let digest = atax_core::sha256_file(&r.join("docs/test.md")).unwrap();
    put(
        r,
        "tools/privasi-izin.txt",
        &format!("docs/test.md:1:sintetis [sha256={digest}]"),
    );
    check(r, "privasi", "PASS");
    put(r, "docs/test.md", &"2".repeat(10));
    check(r, "privasi", "FAIL");
    put(r, "docs/test.md", "bersih");
    check(r, "privasi", "FAIL");
}
#[test]
fn k6_lampiran() {
    let t = fixture();
    put(t.path(), "tests/fixtures/contoh.pdf", "uji");
    check(t.path(), "privasi", "PASS");
    put(t.path(), "tests/contoh.pdf", "uji");
    check(t.path(), "privasi", "FAIL");
}
#[test]
fn k7_bersih() {
    let t = fixture();
    assert_eq!(run(t.path(), false)["summary"]["failed"], 0);
}
#[test]
fn k7_repo() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let report = run(&root, false);
    assert_eq!(report["summary"]["failed"], 0, "{report}");
}

#[test]
fn k6_izin_baris_tanpa_sidik() {
    let t = fixture();
    put(t.path(), "docs/test.md", &"1".repeat(10));
    put(
        t.path(),
        "tools/privasi-izin.txt",
        "docs/test.md:1:contoh sintetis",
    );
    check(t.path(), "privasi", "PASS");
    put(t.path(), "docs/test.md", "bersih");
    check(t.path(), "privasi", "FAIL");
}

#[test]
fn k6_lingkup_k014() {
    let t = fixture();
    for path in [
        "Cargo.lock",
        "tests/sintetis.md",
        "crates/contoh/tests/inline.rs",
    ] {
        put(t.path(), path, &"1".repeat(10));
    }
    check(t.path(), "privasi", "PASS");
    put(t.path(), "crates/contoh/src/inline.rs", &"1".repeat(10));
    check(t.path(), "privasi", "FAIL");
}

#[test]
fn cetak_hash_laporan() {
    let d = tempdir().unwrap();
    let mut out = String::new();
    for (n, s) in [("k8", "| K8 | PASS | Run [47362088865](https://github.com/Polemuhshiy/alfamart-tax-agent/actions/runs/47362088865): ubuntu-latest dan windows-latest hijau; cargo test, clippy, dan validator selesai |"), ("blocked", "Belum beres / BLOCKED / NOT RUN: tidak ada; verifikasi lokal dan CI sudah hijau; menunggu audit Hermes."), ("next", "Langkah berikutnya: audit Hermes – pemilik Codex, auditor Hermes.")] {
        let p = d.path().join(n);
        fs::write(&p, s).unwrap();
        out.push_str(&format!("HASH {n} {}\\n", atax_core::sha256_file(&p).unwrap()));
    }
    panic!("{out}");
}
