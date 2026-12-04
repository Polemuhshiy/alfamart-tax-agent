//! Gerbang siklus T0–T9 dan status samping.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Gerbang {
    T0,
    T1,
    T2,
    T3,
    T4,
    T5,
    T6,
    T7,
    T8,
    T9,
}

const SEMUA: [Gerbang; 10] = [
    Gerbang::T0,
    Gerbang::T1,
    Gerbang::T2,
    Gerbang::T3,
    Gerbang::T4,
    Gerbang::T5,
    Gerbang::T6,
    Gerbang::T7,
    Gerbang::T8,
    Gerbang::T9,
];

pub(crate) fn normal(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

impl Gerbang {
    pub fn label(&self) -> &'static str {
        match self {
            Gerbang::T0 => "SPK diterima",
            Gerbang::T1 => "Dicocokkan",
            Gerbang::T2 => "Surat dibuat",
            Gerbang::T3 => "Diajukan",
            Gerbang::T4 => "Nota terbit",
            Gerbang::T5 => "SKPD + billing",
            Gerbang::T6 => "Dibayar",
            Gerbang::T7 => "SSPD diterima",
            Gerbang::T8 => "Berkas dikirim",
            Gerbang::T9 => "Selesai",
        }
    }
    pub fn indeks(&self) -> u8 {
        *self as u8
    }
    pub fn dari_indeks(i: u8) -> Option<Gerbang> {
        SEMUA.get(i as usize).copied()
    }
    /// Menerima label ("Surat dibuat") atau kode ("T2").
    pub fn dari_label(s: &str) -> Option<Gerbang> {
        let n = normal(s);
        SEMUA
            .iter()
            .copied()
            .find(|g| normal(g.label()) == n || format!("{g:?}").to_lowercase() == n)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatusSamping {
    Selisih,
    Tertahan,
    Batal,
}

impl StatusSamping {
    pub fn dari_label(s: &str) -> Option<StatusSamping> {
        match normal(s).as_str() {
            "selisih" => Some(StatusSamping::Selisih),
            "tertahan" => Some(StatusSamping::Tertahan),
            "batal" => Some(StatusSamping::Batal),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuktiRef {
    pub jenis: String,
    pub nomor: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Persetujuan {
    pub oleh: String,
    pub tanggal: chrono::NaiveDate,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TolakTransisi {
    #[error("gerbang tidak boleh melompat: dari {dari:?} ke {ke:?} (hanya naik satu langkah, awal harus T0)")]
    Loncat { dari: Option<Gerbang>, ke: Gerbang },
    #[error("gerbang tidak boleh mundur atau tetap")]
    Mundur,
    #[error("naik ke {g:?} ({l}) wajib ada bukti dokumen", g = .0, l = .0.label())]
    TanpaBukti(Gerbang),
    #[error("naik ke {g:?} ({l}) wajib ada persetujuan Managing Partner", g = .0, l = .0.label())]
    TanpaPersetujuan(Gerbang),
}

/// Aturan: awal hanya T0; naik tepat satu; ke ≥T3 wajib bukti; ke ≥T6 wajib persetujuan.
pub fn periksa_transisi(
    dari: Option<Gerbang>,
    ke: Gerbang,
    bukti: Option<&BuktiRef>,
    setuju: Option<&Persetujuan>,
) -> Result<(), TolakTransisi> {
    match dari {
        None if ke != Gerbang::T0 => return Err(TolakTransisi::Loncat { dari, ke }),
        Some(d) if ke <= d => return Err(TolakTransisi::Mundur),
        Some(d) if ke.indeks() != d.indeks() + 1 => return Err(TolakTransisi::Loncat { dari, ke }),
        _ => {}
    }
    let ada_bukti = bukti.is_some_and(|b| !b.nomor.trim().is_empty() && !b.jenis.trim().is_empty());
    if ke >= Gerbang::T3 && !ada_bukti {
        return Err(TolakTransisi::TanpaBukti(ke));
    }
    let ada_setuju = setuju.is_some_and(|s| !s.oleh.trim().is_empty());
    if ke >= Gerbang::T6 && !ada_setuju {
        return Err(TolakTransisi::TanpaPersetujuan(ke));
    }
    Ok(())
}
