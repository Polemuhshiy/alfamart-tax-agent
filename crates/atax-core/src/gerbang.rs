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

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuktiRef {
    pub jenis: String,
    pub nomor: String,
    /// sha256 berkas dokumen (scan/foto). Wajib untuk gerbang ≥T6.
    pub berkas: Option<String>,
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
    #[error("naik ke {g:?} ({l}) wajib ada bukti dokumen bernomor (bukan isian seperti '-' atau 'belum')", g = .0, l = .0.label())]
    TanpaBukti(Gerbang),
    #[error("bukti {j} tidak cocok untuk {ke:?}; yang diterima: {diterima}", j = crate::kutip(jenis))]
    BuktiTidakCocok { ke: Gerbang, jenis: String, diterima: String },
    #[error("naik ke {g:?} ({l}) wajib melampirkan berkas dokumen bukti (scan/foto), bukan hanya nomor", g = .0, l = .0.label())]
    TanpaBerkas(Gerbang),
    #[error("naik ke {g:?} ({l}) wajib ada persetujuan Managing Partner dengan tanggal yang sudah lewat atau hari ini", g = .0, l = .0.label())]
    TanpaPersetujuan(Gerbang),
}

impl Gerbang {
    /// Jenis bukti yang sah untuk naik ke gerbang ini (kosong = tidak wajib bukti).
    pub fn jenis_bukti(&self) -> &'static [&'static str] {
        match self {
            Gerbang::T0 | Gerbang::T1 | Gerbang::T2 => &[],
            Gerbang::T3 => &["surat", "tanda_terima", "nota"],
            Gerbang::T4 => &["nota"],
            Gerbang::T5 => &["skpd", "billing", "skpd+billing"],
            Gerbang::T6 => &["bukti_bayar"],
            Gerbang::T7 => &["sspd"],
            Gerbang::T8 => &["resi"],
            Gerbang::T9 => &["resi", "konfirmasi"],
        }
    }
}

/// Nomor bukti sah (daftar putih): hanya huruf/angka ASCII dan pemisah kode dokumen `/ . _ - |`,
/// tanpa spasi; minimal 4 digit dan tidak semuanya nol; tidak memuat token penanda
/// (NA, TBA, TBD, PENDING, BELUM, MENYUSUL, …). Bukti tetap klaim teks; untuk ≥T6 berkas wajib.
pub fn nomor_bukti_sah(nomor: &str) -> bool {
    let n = nomor.trim();
    let compact: String = n.chars().filter(|c| !matches!(c, '/' | '.' | '_' | '-' | '|' | ' ')).collect();
    let phone = |s: &str| {
        let rest = s.strip_prefix("08")
            .or_else(|| s.strip_prefix("628"))
            .or_else(|| s.strip_prefix("+628"))
            .or_else(|| s.strip_prefix("00628"));
        rest.is_some_and(|r| (7..=12).contains(&r.len()) && r.chars().all(|c| c.is_ascii_digit()))
    };
    if phone(&compact) {
        return false;
    }
    if n.is_empty() || !n.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '_' | '-' | '|')) {
        return false;
    }
    let digit: Vec<char> = n.chars().filter(|c| c.is_ascii_digit()).collect();
    if digit.len() < 4 || digit.iter().all(|c| *c == '0') {
        return false;
    }
    const PENANDA: [&str; 22] = [
        "NA", "TBA", "TBD", "PENDING", "BELUM", "MENUNGGU", "MENYUSUL", "NANTI", "KOSONG", "TIDAK", "DUMMY", "CONTOH",
        "TEST", "TODO", "XXX", "PROSES", "SEGERA", "NONE", "NULL", "NIHIL", "SEMENTARA", "UNKNOWN",
    ];
    // pecah di pemisah dan di batas huruf/angka: "TBA5678" -> ["TBA", "5678"]
    let mut token = String::new();
    let mut semua = vec![];
    let mut jenis_lalu = None;
    for c in n.chars() {
        let j = if c.is_ascii_alphabetic() { Some(true) } else if c.is_ascii_digit() { Some(false) } else { None };
        if (j.is_none() || (jenis_lalu.is_some() && j != jenis_lalu)) && !token.is_empty() {
            semua.push(std::mem::take(&mut token));
        }
        if j.is_some() {
            token.push(c.to_ascii_uppercase());
        }
        jenis_lalu = j;
    }
    if !token.is_empty() {
        semua.push(token);
    }
    // gabungkan huruf tunggal berurutan: "N-A" -> "NA", "T.B.D" -> "TBD"
    let mut gabung = vec![];
    let mut tunggal = String::new();
    for t in &semua {
        if t.len() == 1 && t.chars().all(|c| c.is_ascii_alphabetic()) {
            tunggal.push_str(t);
        } else {
            if !tunggal.is_empty() {
                gabung.push(std::mem::take(&mut tunggal));
            }
            gabung.push(t.clone());
        }
    }
    if !tunggal.is_empty() {
        gabung.push(tunggal);
    }
    !semua.iter().chain(gabung.iter()).any(|t| PENANDA.contains(&t.as_str()))
}

/// Penyetuju yang sah untuk gerbang ≥T6. Identitas belum diautentikasi: ini klaim teks yang tercatat.
pub fn penyetuju_sah(oleh: &str) -> bool {
    let o = normal(oleh);
    o == "managing partner" || o.starts_with("managing partner ")
}

/// Aturan: awal hanya T0; naik tepat satu; ke ≥T3 wajib bukti bernomor dengan jenis yang cocok;
/// ke ≥T6 wajib persetujuan Managing Partner bertanggal tidak di masa depan.
pub fn periksa_transisi(
    dari: Option<Gerbang>,
    ke: Gerbang,
    bukti: Option<&BuktiRef>,
    setuju: Option<&Persetujuan>,
    hari_ini: chrono::NaiveDate,
) -> Result<(), TolakTransisi> {
    match dari {
        None if ke != Gerbang::T0 => return Err(TolakTransisi::Loncat { dari, ke }),
        Some(d) if ke <= d => return Err(TolakTransisi::Mundur),
        Some(d) if ke.indeks() != d.indeks() + 1 => return Err(TolakTransisi::Loncat { dari, ke }),
        _ => {}
    }
    let diterima = ke.jenis_bukti();
    if !diterima.is_empty() {
        let Some(b) = bukti.filter(|b| nomor_bukti_sah(&b.nomor)) else {
            return Err(TolakTransisi::TanpaBukti(ke));
        };
        let jenis = normal(&b.jenis);
        if !diterima.contains(&jenis.as_str()) {
            return Err(TolakTransisi::BuktiTidakCocok { ke, jenis: b.jenis.clone(), diterima: diterima.join(", ") });
        }
        let berkas_sah = b.berkas.as_deref().is_some_and(|h| h.len() == 64 && h.chars().all(|c| c.is_ascii_hexdigit()));
        if ke >= Gerbang::T6 && !berkas_sah {
            return Err(TolakTransisi::TanpaBerkas(ke));
        }
    }
    if ke >= Gerbang::T6 {
        let paling_awal = chrono::NaiveDate::from_ymd_opt(2020, 1, 1).expect("tanggal valid");
        let sah = setuju.is_some_and(|s| penyetuju_sah(&s.oleh) && s.tanggal <= hari_ini && s.tanggal >= paling_awal);
        if !sah {
            return Err(TolakTransisi::TanpaPersetujuan(ke));
        }
    }
    Ok(())
}
