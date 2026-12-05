//! Pemeriksaan paket mandiri; tidak membuka database praktik.
use atax_core::{sensor, sha256_file};
use pulldown_cmark::{Event, Parser, Tag};
use regex::Regex;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::{Path, PathBuf},
    process::ExitCode,
};

const SKILL: &str = "alfamart-tax-agent/SKILL.md";
type Hasil = Result<Vec<String>, String>;
type Nama = BTreeSet<String>;

fn baca(root: &Path, p: &str) -> Result<String, String> {
    fs::read_to_string(root.join(p)).map_err(|_| format!("gagal membaca {p}"))
}
fn daftar(root: &Path, rel: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(root.join(rel))? {
        let e = entry?;
        let p = rel.join(e.file_name());
        let ty = e.file_type()?;
        if ty.is_dir() {
            // Folder yang tidak pernah bagian dari paket: VCS, artefak build,
            // dan bytecode Python (dibuat ulang setiap dispatcher diuji).
            let abaikan = p == Path::new(".git") || p == Path::new("target");
            let nama = e.file_name();
            let bytecode = nama == "__pycache__";
            if !abaikan && !bytecode {
                daftar(root, &p, out)?;
            }
        } else {
            out.push(p);
        }
    }
    Ok(())
}
fn identik(values: Vec<String>, wanted: &Nama) -> bool {
    values.len() == wanted.len() && values.into_iter().collect::<Nama>() == *wanted
}
fn roles(root: &Path) -> Result<Nama, String> {
    let mut names = Nama::new();
    for e in fs::read_dir(root.join("roles")).map_err(|_| "roles tidak terbaca")? {
        let e = e.map_err(|_| "entri roles gagal")?;
        if e.file_type().map_err(|_| "tipe folder gagal")?.is_dir() {
            names.insert(
                e.file_name()
                    .into_string()
                    .map_err(|_| "nama folder tidak valid")?,
            );
        }
    }
    if names.len() != 11 {
        return Err("jumlah folder jabatan harus sebelas".into());
    }
    Ok(names)
}
fn tabel<'a>(s: &'a str, header: &str) -> Vec<Vec<&'a str>> {
    let mut lines = s.lines().skip_while(|l| {
        l.trim_start()
            .strip_prefix('|')
            .and_then(|v| v.split('|').next())
            .map(str::trim)
            != Some(header)
    });
    lines.next();
    lines.next();
    lines
        .take_while(|l| l.starts_with('|'))
        .map(|l| l.trim_matches('|').split('|').map(str::trim).collect())
        .collect()
}
fn integritas(root: &Path, files: &[PathBuf]) -> Hasil {
    let mut expected = BTreeMap::new();
    let src = baca(root, "PROVENANCE.md")?;
    for line in src.lines() {
        if let Some((hash, name)) = line.split_once("  ") {
            if hash.len() == 64
                && hash.bytes().all(|b| b.is_ascii_hexdigit())
                && expected.insert(name, hash).is_some()
            {
                return Err("entri hash ganda".into());
            }
        }
    }
    let mut errs = vec![];
    if expected.is_empty() {
        return Err("manifest hash kosong".into());
    }
    for p in files {
        let normalized = p.to_string_lossy().replace('\\', "/");
        let normalized = normalized.trim_start_matches("./");
        let Some(n) = normalized.strip_prefix("alfamart-tax-agent/references/seeds-core/") else { continue; };
        let h = expected.remove(n);
        if h.is_none()
            || root
                .join(p)
                .symlink_metadata()
                .map(|m| !m.is_file())
                .unwrap_or(true)
            || sha256_file(&root.join(p)).ok().as_deref() != h
        {
            errs.push(n.to_string());
        }
    }
    errs.extend(expected.keys().map(|s| s.to_string()));
    Ok(errs)
}
fn frontmatter(root: &Path) -> Hasil {
    let mut dirs: Vec<_> = roles(root)?
        .into_iter()
        .map(|n| (format!("roles/{n}/SKILL.md"), n))
        .collect();
    dirs.push((SKILL.into(), "alfamart-tax-agent".into()));
    let mut errs = vec![];
    for (p, name) in dirs {
        let s = baca(root, &p)?.replace("\r\n", "\n");
        let s = format!("{s}\n");
        let block = s
            .strip_prefix("---\n")
            .and_then(|s| s.split_once("\n---\n"))
            .map(|(x, _)| x);
        let valid = block
            .and_then(|s| serde_yaml::from_str::<serde_yaml::Value>(s).ok())
            .is_some_and(|v| {
                v["name"].as_str() == Some(&name)
                    && v["description"]
                        .as_str()
                        .is_some_and(|d| d.starts_with("Use") && d.chars().count() <= 1024)
            });
        if !valid {
            errs.push(p);
        }
    }
    Ok(errs)
}
fn jabatan(root: &Path) -> Hasil {
    let s = baca(root, SKILL)?;
    let rows = tabel(&s, "Jabatan");
    let names = rows
        .iter()
        .filter_map(|r| r.get(2))
        .map(|v| v.trim_matches('`').to_owned())
        .collect();
    let titles: BTreeSet<_> = rows
        .iter()
        .filter_map(|r| r.first())
        .filter(|v| !v.is_empty())
        .collect();
    if titles.len() != 11 || !identik(names, &roles(root)?) {
        return Err("tabel jabatan tidak sesuai folder".into());
    }
    Ok(vec![])
}
fn pangkat(root: &Path) -> Hasil {
    let source = baca(root, "alfamart-tax-agent/references/pangkat-skill.md")?;
    let dasar = |s: &str| s.split(" (").next().unwrap_or("").to_string();
    let ladder: Nama = tabel(&source, "Pangkat")
        .iter()
        .map(|r| dasar(r[0]))
        .collect();
    let reg = baca(root, "docs/pangkat-skill.md")?;
    let rows = tabel(&reg, "Skill");
    if !identik(
        rows.iter().map(|r| r[0].to_owned()).collect(),
        &roles(root)?,
    ) || rows
        .iter()
        .any(|r| !r.get(2).is_some_and(|p| ladder.contains(&dasar(p))))
    {
        return Err("register pangkat tidak sesuai".into());
    }
    Ok(vec![])
}
fn tautan(root: &Path, files: &[PathBuf]) -> Hasil {
    let mut errs = vec![];
    for required in ["AGENTS.md", "README.md"] {
        baca(root, required)?;
    }
    for p in files.iter().filter(|p| {
        p.file_name().is_some_and(|v| v == "SKILL.md")
            || **p == Path::new("README.md")
            || **p == Path::new("AGENTS.md")
            || (p.starts_with("docs") && p.extension().is_some_and(|v| v == "md"))
    }) {
        let s = baca(root, p.to_str().ok_or("path tidak valid")?)?;
        for e in Parser::new(&s) {
            let url = match e {
                Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) => dest_url,
                _ => continue,
            };
            let url = url.split(['#', '?']).next().unwrap_or("");
            if url.starts_with("//") || url.split('/').next().is_some_and(|s| s.contains(':')) {
                continue;
            }
            let path = percent_encoding::percent_decode_str(url)
                .decode_utf8()
                .map_err(|_| "tautan tidak valid")?;
            let target = root.join(p.parent().unwrap()).join(path.as_ref()).canonicalize();
            let inside = target.as_ref().is_ok_and(|t| {
                let clean = |x: &Path| PathBuf::from(x.to_string_lossy().trim_start_matches(r"\\?\\"));
                clean(t).starts_with(clean(root)) && t.is_file()
            });
            if path.to_lowercase().ends_with(".md") && !inside {
                errs.push(p.display().to_string());
            }
        }
    }
    Ok(errs)
}

type Lokasi = (String, usize);
fn izin(root: &Path) -> Result<BTreeMap<Lokasi, Option<String>>, String> {
    let path = root.join("tools/privasi-izin.txt");
    let body = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(_) => return Err("izin tidak terbaca".into()),
    };
    let mut out = BTreeMap::new();
    for line in body
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
    {
        let mut parts = line.splitn(3, ':');
        let name = parts.next().unwrap();
        let num = parts
            .next()
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|i| *i > 0)
            .ok_or("nomor baris izin tidak valid")?;
        let reason = parts
            .next()
            .filter(|s| !s.trim().is_empty())
            .ok_or("izin tanpa alasan")?;
        let hash = if let Some((why, h)) = reason.rsplit_once("[sha256=") {
            let h = h
                .strip_suffix(']')
                .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
                .ok_or("sidik izin rusak")?;
            if why.trim().is_empty() {
                return Err("izin tanpa alasan".into());
            }
            Some(h.to_lowercase())
        } else {
            None
        };
        if out.insert((name.to_owned(), num), hash).is_some() {
            return Err("izin ganda".into());
        }
    }
    Ok(out)
}
fn teks(bytes: &[u8]) -> Result<Option<String>, String> {
    if bytes.starts_with(&[255, 254]) || bytes.starts_with(&[254, 255]) {
        if bytes.len() % 2 == 1 {
            return Err("UTF-16 rusak".into());
        }
        let units: Vec<_> = bytes[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|v| {
                if bytes[0] == 255 {
                    u16::from_le_bytes([v[0], v[1]])
                } else {
                    u16::from_be_bytes([v[0], v[1]])
                }
            })
            .collect();
        return String::from_utf16(&units)
            .map(Some)
            .map_err(|_| "UTF-16 rusak".into());
    }
    match std::str::from_utf8(bytes) {
        Ok(s) if s.contains('\0') => Err("teks mengandung NUL".into()),
        Ok(s) => Ok(Some(s.to_owned())),
        Err(_) => Err("encoding teks tidak didukung".into()),
    }
}
fn privasi(root: &Path, files: &[PathBuf]) -> Hasil {
    let mut allowed = izin(root)?;
    let mut errs = vec![];
    let token = Regex::new(r"\w+").unwrap();
    for p in files {
        let name = p.to_str().ok_or("path tidak valid")?.replace('\\', "/");
        let parts: Vec<_> = name.split('/').collect();
        let ext = p
            .extension()
            .and_then(|v| v.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if ["xlsx", "xls", "pdf", "jpg", "png", "db", "docx", "doc", "xlsm", "pptx", "csv", "zip", "rar", "7z"].contains(&ext.as_str()) {
            if !parts[..parts.len() - 1]
                .windows(2)
                .any(|v| v == ["tests", "fixtures"])
            {
                errs.push(format!("{name}: lampiran di luar fixture"));
            }
            continue;
        }
        if name.starts_with("alfamart-tax-agent/references/seeds-core/")
            || name == "Cargo.lock"
            || name.starts_with("tests/")
            || (name.starts_with("crates/") && parts[..parts.len() - 1].contains(&"tests"))
        {
            continue;
        }
        let bytes = fs::read(root.join(p)).map_err(|_| format!("{name}: gagal membaca"))?;
        let Some(body) = teks(&bytes)? else { continue };
        for (i, line) in body.lines().enumerate() {
            let filtered = token.replace_all(line, |c: &regex::Captures<'_>| {
                let s = &c[0];
                if s.len() >= 32 && s.bytes().all(|b| b.is_ascii_hexdigit()) && s.bytes().any(|b| matches!(b, b'a'..=b'f' | b'A'..=b'F')) {
                    "HASH".to_string()
                } else {
                    s.to_owned()
                }
            });
            if sensor(&filtered).1 {
                let key = (name.clone(), i + 1);
                match allowed.remove(&key) {
                    Some(None) => {}
                    Some(Some(h)) if h == format!("{:x}", Sha256::digest(line.as_bytes())) => {}
                    _ => errs.push(format!("{name}:{}: temuan tanpa izin yang cocok", i + 1)),
                }
            }
        }
    }
    errs.extend(
        allowed
            .into_keys()
            .map(|(n, i)| format!("{n}:{i}: izin basi")),
    );
    Ok(errs)
}
pub fn jalankan(root: &Path) -> ExitCode {
    let mut files = vec![];
    let inventory = root
        .canonicalize()
        .map_err(|_| "root tidak tersedia".to_owned())
        .and_then(|root| {
            daftar(&root, Path::new(""), &mut files)
                .map_err(|_| "gagal membaca pohon paket".to_owned())?;
            for f in &files {
                if !root.join(f).symlink_metadata().is_ok_and(|m| m.is_file()) {
                    return Err("paket memuat berkas khusus atau symlink".into());
                }
            }
            files.sort();
            Ok(root)
        });
    let mut checks = vec![];
    let mut failed = 0;
    for key in [
        "integritas",
        "frontmatter",
        "jabatan",
        "pangkat",
        "tautan",
        "privasi",
    ] {
        let result = inventory
            .as_ref()
            .map_err(Clone::clone)
            .and_then(|root| match key {
                "integritas" => integritas(root, &files),
                "frontmatter" => frontmatter(root),
                "jabatan" => jabatan(root),
                "pangkat" => pangkat(root),
                "tautan" => tautan(root, &files),
                _ => privasi(root, &files),
            });
        let mut detail = result.unwrap_or_else(|e| vec![e]);
        detail.sort();
        detail.dedup();
        for msg in &mut detail {
            let lower = msg.to_lowercase();
            if lower.contains("live") || lower.contains("siap produksi") || sensor(msg).1 {
                *msg = "lokasi disamarkan".into();
            }
        }
        let status = if detail.is_empty() {
            "PASS"
        } else {
            failed += 1;
            "FAIL"
        };
        checks.push(json!({"check":key,"status":status,"detail":detail}));
    }
    println!(
        "{}",
        json!({"checks":checks,"summary":{"passed":checks.len()-failed,"failed":failed}})
    );
    ExitCode::from(u8::from(failed != 0))
}
