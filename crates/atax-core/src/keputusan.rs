//! Register keputusan dan pelajaran (Tax.Core belajar dari setiap persetujuan).
use crate::Verdict;
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Keputusan {
    pub id: String,
    pub waktu: DateTime<FixedOffset>,
    pub judul: String,
    pub start: String,
    pub finish: String,
    pub bukti: String,
    pub alternatif: String,
    pub countermodel: String,
    pub verdict: Verdict,
    pub disetujui_oleh: Option<String>,
    pub hasil_teramati: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatusPelajaran {
    Usulan,
    Terverifikasi,
    Dipromosikan,
    Ditolak,
}

impl fmt::Display for StatusPelajaran {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

impl FromStr for StatusPelajaran {
    type Err = crate::ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "usulan" => Ok(Self::Usulan),
            "terverifikasi" => Ok(Self::Terverifikasi),
            "dipromosikan" => Ok(Self::Dipromosikan),
            "ditolak" => Ok(Self::Ditolak),
            x => Err(crate::ParseError(format!("status pelajaran tidak dikenal: {x:?}"))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pelajaran {
    pub id: String,
    pub keputusan_id: String,
    pub observasi: String,
    pub bukti: String,
    pub lingkup: String,
    pub usulan_aturan: String,
    pub counterexample: String,
    pub kasus_regresi: String,
    pub status: StatusPelajaran,
}
