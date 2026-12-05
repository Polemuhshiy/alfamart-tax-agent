//! Tipe dasar: jenis reklame, jenis pengurusan, ID objek, verdict.
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("{0}")]
pub struct ParseError(pub String);

macro_rules! kode_enum {
    ($nama:ident, $apa:literal, [$($v:ident),+]) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum $nama { $($v),+ }
        impl FromStr for $nama {
            type Err = ParseError;
            fn from_str(s: &str) -> Result<Self, ParseError> {
                match s.trim().to_ascii_uppercase().as_str() {
                    $(stringify!($v) => Ok(Self::$v),)+
                    lain => Err(ParseError(format!("{} tidak dikenal: {}", $apa, crate::kutip(lain)))),
                }
            }
        }
        impl fmt::Display for $nama {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                match self { $(Self::$v => f.write_str(stringify!($v)),)+ }
            }
        }
    };
}

kode_enum!(Jenis, "jenis reklame", [PS, SS, BS, BB, RT, NP]);
kode_enum!(JenisPengurusan, "jenis pengurusan", [PJG, PBR, PDH, TTP, TTK, DND]);

/// `KodeToko-Jenis[-urut]`, contoh `R157-BB`, `R511-PS-2`, `X-BRU-01-SS`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ObjekId {
    pub toko: String,
    pub jenis: Jenis,
    pub urut: Option<u32>,
}

impl FromStr for ObjekId {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, ParseError> {
        let bagian: Vec<&str> = s.trim().split('-').collect();
        let salah = || ParseError(format!("ID objek tidak valid: {}", crate::kutip(s)));
        // cari posisi jenis dari belakang: ...-JENIS atau ...-JENIS-urut
        let (idx_jenis, urut) = match bagian.last().filter(|x| x.len() <= 2).and_then(|x| x.parse::<u32>().ok()) {
            Some(n) if bagian.len() >= 3 => (bagian.len() - 2, Some(n)),
            _ => (bagian.len().checked_sub(1).ok_or_else(salah)?, None),
        };
        if idx_jenis == 0 {
            return Err(salah());
        }
        let jenis = bagian[idx_jenis].parse::<Jenis>().map_err(|_| salah())?;
        let toko = bagian[..idx_jenis].join("-");
        if toko.is_empty() {
            return Err(salah());
        }
        Ok(ObjekId { toko, jenis, urut })
    }
}

impl fmt::Display for ObjekId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", self.toko, self.jenis)?;
        if let Some(n) = self.urut {
            write!(f, "-{n}")?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Verdict {
    Pass,
    Fail,
    Blocked,
    NotRun,
    Conditional(String),
    NA(String),
}

impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Verdict::Pass => f.write_str("PASS"),
            Verdict::Fail => f.write_str("FAIL"),
            Verdict::Blocked => f.write_str("BLOCKED"),
            Verdict::NotRun => f.write_str("NOT RUN"),
            Verdict::Conditional(s) => write!(f, "CONDITIONAL: {s}"),
            Verdict::NA(s) => write!(f, "N/A: {s}"),
        }
    }
}

impl FromStr for Verdict {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, ParseError> {
        let t = s.trim();
        let up = t.to_ascii_uppercase();
        let alasan_valid = |x: &str| x.chars().filter(|c| c.is_alphanumeric()).count() >= 3;
        Ok(match up.as_str() {
            "PASS" => Verdict::Pass,
            "FAIL" => Verdict::Fail,
            "BLOCKED" => Verdict::Blocked,
            "NOT RUN" | "NOT_RUN" | "NOTRUN" => Verdict::NotRun,
            _ if up.starts_with("CONDITIONAL:") && alasan_valid(&t[12..]) => Verdict::Conditional(t[12..].trim().to_string()),
            _ if up.starts_with("N/A:") && alasan_valid(&t[4..]) => Verdict::NA(t[4..].trim().to_string()),
            _ => return Err(ParseError(format!("verdict tidak dikenal: {} (CONDITIONAL dan N/A wajib alasan)", crate::kutip(t)))),
        })
    }
}
