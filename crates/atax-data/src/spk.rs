//! Impor SPK klien (Engagement Intake Associate). TDD: tes ditulis sebelum implementasi.
use crate::{kode_baku, Db, DataError};
use atax_core::*;
use calamine::{open_workbook_auto, Data, Range, Reader};
use rusqlite::params;
use std::collections::HashMap;
use std::path::Path;

/// Status baris SPK, diturunkan dari warna latar (jalur 1) atau kolom status (jalur 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusSpk {
    /// Hijau: SKPD & SSPD sudah diterima.
    Lunas,
    /// Kuning: sudah dibayar, SKPD/SSPD belum dikirim ke vendor.
    BayarBelumDokumen,
    /// Merah: toko tutup.
    Tutup,
    /// Tidak ada penanda warna maupun kolom status.
    TidakDiketahui,
}

impl StatusSpk {
    /// Gerbang yang dibuktikan status ini. `None` = belum boleh naik.
    pub fn gerbang(&self) -> Option<Gerbang> {
        match self {
            StatusSpk::Lunas => Some(Gerbang::T7),
            StatusSpk::BayarBelumDokumen => Some(Gerbang::T6),
            StatusSpk::Tutup => Some(Gerbang::T0),
            StatusSpk::TidakDiketahui => None,
        }
    }
    pub fn label(&self) -> &'static str {
        match self {
            StatusSpk::Lunas => "lunas",
            StatusSpk::BayarBelumDokumen => "bayar-belum-dokumen",
            StatusSpk::Tutup => "tutup",
            StatusSpk::TidakDiketahui => "tidak-diketahui",
        }
    }
}

/// Petakan warna RGB latar ke status. Toleransi lebar karena Excel sering menyimpan
/// variasi tema (mis. 00B050 vs 92D050). Di luar tiga kelompok itu = TidakDiketahui,
/// bukan tebakan.
pub fn status_dari_warna(r: u8, g: u8, b: u8) -> StatusSpk {
    let hijau = g > 100 && r < 120 && b < 120;
    let kuning = r > 180 && g > 180 && b < 120;
    let merah = r > 150 && g < 100 && b < 100;
    match (hijau, kuning, merah) {
        (true, false, false) => StatusSpk::Lunas,
        (false, true, false) => StatusSpk::BayarBelumDokumen,
        (false, false, true) => StatusSpk::Tutup,
        _ => StatusSpk::TidakDiketahui,
    }
}

/// Petakan teks kolom status ke status. Dipakai bila warna tidak tersedia (.xls).
pub fn status_dari_teks(t: &str) -> StatusSpk {
    match t.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase().as_str() {
        "hijau" | "lunas" | "selesai" => StatusSpk::Lunas,
        "kuning" | "sudah bayar" | "bayar" => StatusSpk::BayarBelumDokumen,
        "merah" | "tutup" | "toko tutup" => StatusSpk::Tutup,
        _ => StatusSpk::TidakDiketahui,
    }
}

struct Lembar {
    range: Range<Data>,
    kolom: HashMap<String, usize>,
}

fn normal(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

impl Lembar {
    fn baca(wb: &mut calamine::Sheets<std::io::BufReader<std::fs::File>>, nama: &str) -> Result<Lembar, DataError> {
        let range = wb
            .worksheet_range(nama)
            .map_err(|_| DataError::Format(format!("sheet {nama:?} tidak ada di file")))?;
        let mut kolom = HashMap::new();
        if let Some(h) = range.rows().next() {
            for (i, c) in h.iter().enumerate() {
                if let Data::String(s) = c {
                    kolom.insert(normal(s), i);
                }
            }
        }
        Ok(Lembar { range, kolom })
    }

    fn sel<'a>(&self, baris: &'a [Data], judul: &str) -> Option<&'a Data> {
        self.kolom.get(&normal(judul)).and_then(|&i| baris.get(i))
    }

    fn teks(&self, baris: &[Data], judul: &str) -> Option<String> {
        match self.sel(baris, judul)? {
            Data::String(s) => Some(s.trim().to_string()).filter(|s| !s.is_empty()),
            Data::Int(i) => Some(i.to_string()),
            Data::Float(f) if f.fract() == 0.0 => Some((*f as i64).to_string()),
            _ => None,
        }
    }
}

/// Hasil satu baris SPK yang berhasil dipetakan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BarisSpk {
    pub kode_toko: String,
    pub wilayah: String,
    pub status: StatusSpk,
    /// Jenis reklame yang terisi di baris ini (satu toko bisa >1 objek).
    pub jenis: Vec<Jenis>,
    /// Jenis pengurusan yang disimpulkan ("GO" = PBR baru, selebihnya PJG).
    pub pengurusan: JenisPengurusan,
}

/// Impor SPK: baca semua sheet, petakan baris ke objek, tulis ke tabel `spk` + `pengurusan`.
/// Hanya menambah; tidak pernah menimpa. Baris bermasalah dilaporkan, tidak disimpan.
pub fn impor_spk(db: &mut Db, path: &Path, tahun: i32) -> Result<RunRecord, DataError> {
    let mut run = RunRecord::baru("Tax.SPK");
    run.input.push((path.display().to_string(), sha256_file(path)?));

    let mut wb = open_workbook_auto(path).map_err(|e| DataError::Format(format!("tidak bisa membuka SPK: {e}")))?;
    let sheets: Vec<String> = wb.sheet_names().to_vec();
    if sheets.is_empty() {
        return Err(DataError::Format("file SPK tanpa sheet".into()));
    }

    // Warna hanya tersedia untuk xlsx; untuk format lain jalur warna dilewati.
    let gaya: HashMap<String, calamine::StyleRange> = {
        let mut m = HashMap::new();
        for n in &sheets {
            if let Ok(s) = wb.worksheet_style(n) {
                m.insert(n.clone(), s);
            }
        }
        m
    };

    let id_spk = format!("SPK-{tahun}");
    let mut semua: Vec<BarisSpk> = vec![];
    let mut gagal = 0usize;

    for nama in &sheets {
        let l = Lembar::baca(&mut wb, nama)?;
        let mut baris_ke = 0usize;
        for sel in l.range.rows().skip(1) {
            baris_ke += 1;
            if sel.iter().all(|c| matches!(c, Data::Empty)) {
                continue;
            }
            let nama_baris = format!("{nama} baris {}", baris_ke + 1);
            let Some(kode) = l.teks(sel, "Kode Toko") else {
                run.tambah(&nama_baris, "Kode Toko terisi", "baris berisi tanpa kode toko", Verdict::Fail);
                gagal += 1;
                continue;
            };
            if !kode_baku(&kode) {
                run.tambah(&nama_baris, "kode toko baku", &format!("kode tidak baku: {}", kutip(&kode)), Verdict::Fail);
                gagal += 1;
                continue;
            }

            // Jalur 1: warna. Jalur 2: kolom status. Tidak ada keduanya -> TidakDiketahui (bukan tebakan).
            let status_warna = gaya.get(nama).and_then(|s| {
                s.get((baris_ke as u32, 0)).and_then(|st| {
                    st.fill.as_ref().and_then(|f| f.foreground_color).map(|c| status_dari_warna(c.red, c.green, c.blue))
                })
            });
            let status_teks = l.teks(sel, "Status Warna").or_else(|| l.teks(sel, "Status")).map(|t| status_dari_teks(&t));
            let status = match (status_warna, status_teks) {
                (Some(w), _) if w != StatusSpk::TidakDiketahui => w,
                (_, Some(t)) if t != StatusSpk::TidakDiketahui => t,
                _ => StatusSpk::TidakDiketahui,
            };

            let mut jenis = vec![];
            for (judul, j) in [
                ("Shopsign", Jenis::SS),
                ("Polesign", Jenis::PS),
                ("Bean Spot", Jenis::BS),
                ("Billboard", Jenis::BB),
                ("Retribusi Lahan", Jenis::RT),
            ] {
                if l.teks(sel, judul).is_some() {
                    jenis.push(j);
                }
            }
            if jenis.is_empty() {
                run.tambah(&nama_baris, "minimal satu jenis reklame", "tidak ada kolom jenis yang terisi", Verdict::Blocked);
                gagal += 1;
                continue;
            }

            let tgl_awal = l.teks(sel, "TGL Awal").unwrap_or_default();
            let pengurusan = if tgl_awal.trim().eq_ignore_ascii_case("GO") {
                JenisPengurusan::PBR
            } else {
                JenisPengurusan::PJG
            };

            semua.push(BarisSpk { kode_toko: kode, wilayah: nama.clone(), status, jenis, pengurusan });
        }
    }

    // Tulis ke database: hanya menambah.
    let tx = db.conn_mut().transaction()?;
    tx.execute(
        "INSERT INTO spk(id,tahun,sumber_file,sumber_sha256) VALUES(?1,?2,?3,?4) ON CONFLICT(id) DO NOTHING",
        params![id_spk, tahun, path.display().to_string(), sha256_file(path)?],
    )?;
    let mut n_baris = 0usize;
    let mut n_pengurusan = 0usize;
    for b in &semua {
        // Toko harus sudah ada di data master; SPK tidak membuat toko baru.
        let ada = tx
            .query_row("SELECT 1 FROM toko WHERE kode=?1", [&b.kode_toko], |_| Ok(()))
            .optional()?
            .is_some();
        if !ada {
            run.tambah(
                &format!("{} ({})", b.kode_toko, b.wilayah),
                "toko terdaftar di data master",
                "SPK memuat toko yang belum ada di data master",
                Verdict::Blocked,
            );
            continue;
        }
        for j in &b.jenis {
            let oid = format!("{}-{}", b.kode_toko, j);
            let ada_objek = tx
                .query_row("SELECT 1 FROM objek WHERE id=?1", [&oid], |_| Ok(()))
                .optional()?
                .is_some();
            if !ada_objek {
                run.tambah(&oid, "objek terdaftar", "objek SPK tanpa data master", Verdict::Blocked);
                continue;
            }
            let pid = format!("{oid}/{tahun}");
            tx.execute(
                "INSERT INTO pengurusan(id,objek,periode,jenis,spk_id,status_samping) VALUES(?1,?2,?3,?4,?5,?6)
                 ON CONFLICT(id) DO NOTHING",
                params![pid, oid, tahun.to_string(), b.pengurusan.to_string(), id_spk, b.status.label()],
            )?;
            n_pengurusan += 1;
        }
        n_baris += 1;
    }
    tx.commit()?;

    run.tambah("sheet SPK", "semua baris terbaca", &format!("{n_baris} baris, {n_pengurusan} pengurusan, {gagal} gagal"), Verdict::Pass);
    run.langkah_berikut = "Periksa baris BLOCKED/FAIL dengan sumber SPK".into();
    run.pemilik_langkah = "Engagement Intake Associate".into();
    Ok(run)
}

use rusqlite::OptionalExtension;
