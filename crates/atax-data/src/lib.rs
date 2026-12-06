pub mod skema;
pub mod ekspor;
pub mod impor;
pub mod simpan;
pub mod spk;

pub use ekspor::ekspor_xlsx;
pub use atax_core::{kutip, sensor};
pub use impor::{impor_base, kode_baku, periksa_berkas};
pub use simpan::Db;
pub use spk::{impor_spk, status_dari_teks, status_dari_warna, BarisSpk, StatusSpk};

#[derive(Debug, thiserror::Error)]
pub enum DataError {
    #[error("database: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("file: {0}")]
    Io(#[from] std::io::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("{0}")]
    Transisi(#[from] atax_core::TolakTransisi),
    #[error("tidak ditemukan: {0}")]
    TidakDitemukan(String),
    #[error("format: {0}")]
    Format(String),
}
