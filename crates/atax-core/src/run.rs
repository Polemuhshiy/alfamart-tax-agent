//! Catatan run sesuai run contract Seeds.
use crate::Verdict;
use chrono::{DateTime, FixedOffset, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{self, Read};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

pub fn wita() -> FixedOffset {
    FixedOffset::east_opt(8 * 3600).expect("offset WITA valid")
}

pub fn sekarang_wita() -> DateTime<FixedOffset> {
    Utc::now().with_timezone(&wita())
}

static PENCACAH: AtomicU64 = AtomicU64::new(0);

/// ID unik: `<awalan>-YYYYMMDDTHHMMSS-<8 huruf>`.
pub fn id_baru(awalan: &str) -> String {
    let t = sekarang_wita();
    let n = PENCACAH.fetch_add(1, Ordering::Relaxed);
    let mut h = Sha256::new();
    h.update(t.timestamp_nanos_opt().unwrap_or_default().to_le_bytes());
    h.update(n.to_le_bytes());
    h.update(std::process::id().to_le_bytes());
    let d = h.finalize();
    // akhiran 8 huruf a–z: tidak ada deret angka ≥9 sehingga ID tidak terkena sensor
    let akhiran: String = d[..8].iter().map(|b| (b'a' + b % 26) as char).collect();
    format!("{awalan}-{}T{}-{akhiran}", t.format("%Y%m%d"), t.format("%H%M%S"))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cek {
    pub nama: String,
    pub diharapkan: String,
    pub teramati: String,
    pub verdict: Verdict,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunRecord {
    pub id: String,
    pub waktu: DateTime<FixedOffset>,
    pub agen_utama: String,
    pub agen_pendukung: Vec<String>,
    /// (path, sha256)
    pub input: Vec<(String, String)>,
    pub cek: Vec<Cek>,
    pub langkah_berikut: String,
    pub pemilik_langkah: String,
}

impl RunRecord {
    pub fn baru(agen_utama: &str) -> RunRecord {
        RunRecord {
            id: id_baru("RUN"),
            waktu: sekarang_wita(),
            agen_utama: agen_utama.to_string(),
            agen_pendukung: vec![],
            input: vec![],
            cek: vec![],
            langkah_berikut: String::new(),
            pemilik_langkah: String::new(),
        }
    }

    pub fn tambah(&mut self, nama: &str, diharapkan: &str, teramati: &str, verdict: Verdict) {
        self.cek.push(Cek {
            nama: nama.into(),
            diharapkan: diharapkan.into(),
            teramati: teramati.into(),
            verdict,
        });
    }

    /// FAIL > BLOCKED > NOT RUN > CONDITIONAL > PASS; N/A diabaikan; tanpa cek = NOT RUN.
    pub fn verdict_akhir(&self) -> Verdict {
        let ada = |f: fn(&Verdict) -> bool| self.cek.iter().any(|c| f(&c.verdict));
        if self.cek.is_empty() {
            return Verdict::NotRun;
        }
        if ada(|v| *v == Verdict::Fail) {
            return Verdict::Fail;
        }
        if ada(|v| *v == Verdict::Blocked) {
            return Verdict::Blocked;
        }
        if ada(|v| *v == Verdict::NotRun) {
            return Verdict::NotRun;
        }
        if let Some(c) = self.cek.iter().find(|c| matches!(c.verdict, Verdict::Conditional(_))) {
            return c.verdict.clone();
        }
        if self.cek.iter().all(|c| matches!(c.verdict, Verdict::NA(_))) {
            return Verdict::NA("semua cek N/A".into());
        }
        Verdict::Pass
    }

    pub fn ringkasan(&self) -> String {
        let mut s = format!(
            "{} · {} WITA · {}\nVerdict: {}\n",
            self.id,
            self.waktu.format("%Y-%m-%d %H:%M"),
            self.agen_utama,
            self.verdict_akhir()
        );
        for c in &self.cek {
            s.push_str(&format!("- [{}] {}: {}", c.verdict, c.nama, c.teramati));
            if !c.diharapkan.is_empty() && c.diharapkan != c.teramati {
                s.push_str(&format!(" (diharapkan: {})", c.diharapkan));
            }
            s.push('\n');
        }
        if !self.langkah_berikut.is_empty() {
            s.push_str(&format!("Langkah berikutnya: {} — {}\n", self.langkah_berikut, self.pemilik_langkah));
        }
        s
    }
}

pub fn sha256_file(path: &Path) -> io::Result<String> {
    let mut f = std::fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}
