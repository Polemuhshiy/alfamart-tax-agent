//! Impor base data xlsx (Tax Data Analyst). Kolom dibaca berdasarkan judul header.
use crate::{DataError, Db};
use atax_core::*;
pub use atax_core::sensor;
use calamine::{open_workbook_auto, Data, Range, Reader};
use chrono::{Duration, NaiveDate};
use rusqlite::{params, OptionalExtension};
use std::collections::HashMap;
use std::path::Path;

/// Satu sheet dengan peta judul kolom → indeks.
struct Lembar {
    epoch_mac: bool,
    nama: &'static str,
    range: Range<Data>,
    kolom: HashMap<String, usize>,
}

fn normal(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

impl Lembar {
    fn baca(wb: &mut calamine::Sheets<std::io::BufReader<std::fs::File>>, nama: &'static str) -> Result<Lembar, DataError> {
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
        let epoch_mac = match wb {
            calamine::Sheets::Xlsx(w) => w.has_1904_epoch(),
            calamine::Sheets::Xls(w) => w.has_1904_epoch(),
            calamine::Sheets::Xlsb(w) => w.has_1904_epoch(),
            calamine::Sheets::Ods(_) => false,
        };
        Ok(Lembar { nama, range, kolom, epoch_mac })
    }

    fn wajib(&self, judul: &[&str]) -> Result<(), DataError> {
        for j in judul {
            if !self.kolom.contains_key(&normal(j)) {
                return Err(DataError::Format(format!("sheet {} tidak punya kolom {j:?}", self.nama)));
            }
        }
        Ok(())
    }

    fn baris(&self) -> impl Iterator<Item = Baris<'_>> {
        self.range.rows().skip(1).map(move |sel| Baris { sel, kolom: &self.kolom, epoch_mac: self.epoch_mac })
    }
}

struct Baris<'a> {
    epoch_mac: bool,
    sel: &'a [Data],
    kolom: &'a HashMap<String, usize>,
}

impl Baris<'_> {
    fn berisi(&self) -> bool {
        self.sel.iter().any(|c| !matches!(c, Data::Empty) && !matches!(c, Data::String(s) if s.trim().is_empty()))
    }
    /// Angka ketat: kosong = Ok(None); teks bukan angka = Err.
    fn angka_ketat(&self, judul: &str) -> Result<Option<f64>, String> {
        match self.sel(judul) {
            None | Some(Data::Empty) => Ok(None),
            Some(Data::Int(i)) => Ok(Some(*i as f64)),
            Some(Data::Float(f)) if f.is_finite() => Ok(Some(*f)),
            Some(Data::Float(f)) => Err(format!("{judul} bukan angka terhingga: {f}")),
            Some(Data::String(t)) if t.trim().is_empty() => Ok(None),
            Some(Data::String(t)) => match t.trim().parse::<f64>() {
                Ok(f) if f.is_finite() => Ok(Some(f)),
                _ => Err(format!("{judul} bukan angka: {}", kutip(t))),
            },
            Some(lain) => Err(format!("{judul} bukan angka: {}", kutip(&format!("{lain:?}")))),
        }
    }
    fn sel(&self, judul: &str) -> Option<&Data> {
        self.kolom.get(&normal(judul)).and_then(|&i| self.sel.get(i))
    }
    fn teks(&self, judul: &str) -> Option<String> {
        match self.sel(judul)? {
            Data::String(s) => Some(s.trim().to_string()).filter(|s| !s.is_empty()),
            Data::Int(i) => Some(i.to_string()),
            Data::Float(f) if f.fract() == 0.0 => Some((*f as i64).to_string()),
            Data::Float(f) => Some(f.to_string()),
            Data::DateTime(d) if d.is_datetime() => serial_ke_tanggal(d.as_f64(), self.epoch_mac).map(|t| t.to_string()),
            Data::DateTimeIso(s) => Some(s.clone()),
            _ => None,
        }
    }
    /// Teks bebas yang disimpan: selalu disensor.
    fn teks_s(&self, judul: &str) -> Option<String> {
        self.teks(judul).map(|t| sensor(&t).0)
    }
    /// Tanggal dari datetime Excel, serial Excel, atau teks YYYY-MM-DD / DD/MM/YYYY / DD-MM-YYYY.
    /// Kosong = Ok(None); isi yang tidak bisa dibaca = Err.
    fn tanggal(&self, judul: &str) -> Result<Option<NaiveDate>, String> {
        use chrono::Datelike;
        let hasil = self.tanggal_mentah(judul)?;
        match hasil {
            Some(d) if !(2000..=2100).contains(&d.year()) => Err(format!("{judul} di luar tahun 2000–2100: {d}")),
            x => Ok(x),
        }
    }
    fn tanggal_mentah(&self, judul: &str) -> Result<Option<NaiveDate>, String> {
        let salah = |x: &str| Err(format!("{judul} bukan tanggal: {}", kutip(x)));
        match self.sel(judul) {
            None | Some(Data::Empty) => Ok(None),
            Some(Data::DateTime(d)) if d.is_datetime() => serial_ke_tanggal(d.as_f64(), self.epoch_mac).map(Some).ok_or(format!("{judul} di luar rentang")),
            Some(Data::Float(f)) => serial_ke_tanggal(*f, self.epoch_mac).map(Some).ok_or(format!("{judul} di luar rentang")),
            Some(Data::Int(i)) => serial_ke_tanggal(*i as f64, self.epoch_mac).map(Some).ok_or(format!("{judul} di luar rentang")),
            Some(Data::String(t)) | Some(Data::DateTimeIso(t)) => {
                let t = t.trim();
                if t.is_empty() {
                    return Ok(None);
                }
                // seluruh teks harus tanggal; jam ISO ("2026-01-01T00:00:00") boleh
                if t.contains('T') {
                    return chrono::NaiveDateTime::parse_from_str(t, "%Y-%m-%dT%H:%M:%S%.f")
                        .map(|dt| Some(dt.date())).or_else(|_| salah(t));
                }
                for f in ["%Y-%m-%d", "%d/%m/%Y", "%d-%m-%Y"] {
                    if let Ok(d) = NaiveDate::parse_from_str(t, f) {
                        return Ok(Some(d));
                    }
                }
                salah(t)
            }
            Some(lain) => salah(&format!("{lain:?}")),
        }
    }
}

/// Kode/ID baku: huruf besar ASCII, angka, '-' atau '/'; diawali dan diakhiri huruf/angka;
/// tanpa '--' atau '//'; tidak memuat nomor panjang (deret ≥9 digit menurut aturan sensor, mis. HP).
pub fn kode_baku(k: &str) -> bool {
    let ok_char = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-' || c == '/';
    let ujung = |c: Option<char>| c.is_some_and(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
    !k.is_empty()
        && k.chars().all(ok_char)
        && ujung(k.chars().next())
        && ujung(k.chars().last())
        && !k.contains("--")
        && !k.contains("//")
        && !k.split(|c: char| !c.is_ascii_digit()).any(|d| d.len() >= 9)
        // tiap bagian yang dipisah '/' diperiksa sendiri: "R802-BS-2/2024-2025" sah, "0812-3456-7890" tidak
        && !k.split('/').any(|bagian| sensor(bagian).1)
}

/// Berkas bukti (≥T6) harus dokumen nyata: PDF, JPEG atau PNG, minimal 1 KB. Mengembalikan sha256.
pub fn periksa_berkas(path: &Path) -> Result<String, DataError> {
    let meta = std::fs::metadata(path)?;
    if !meta.is_file() {
        return Err(DataError::Format(format!("{} bukan file biasa", kutip(&path.display().to_string()))));
    }
    let isi = std::fs::read(path)?;
    if isi.len() < 1024 {
        return Err(DataError::Format(format!("berkas {} terlalu kecil ({} byte)", kutip(&path.display().to_string()), isi.len())));
    }
    let valid_pdf = if isi.starts_with(b"%PDF") {
        let awal = &isi[..isi.len().min(1024)];
        let akhir = &isi[isi.len().saturating_sub(1024)..];
        akhir.windows(5).any(|w| w == b"%%EOF")
            && (awal.windows(3).any(|w| w == b"obj")
                || awal.windows(4).any(|w| w == b"xref")
                || isi.windows(9).any(|w| w == b"startxref"))
    } else { false };
    let valid_png = if isi.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
        isi.len() >= 24 && &isi[12..16] == b"IHDR"
            && u32::from_be_bytes(isi[16..20].try_into().unwrap()) > 0
            && u32::from_be_bytes(isi[20..24].try_into().unwrap()) > 0
    } else { false };
    let valid_jpeg = if isi.starts_with(&[0xff, 0xd8, 0xff]) {
        let mut i = 2usize;
        let mut found = false;
        while i + 9 < isi.len() {
            if isi[i] != 0xff { i += 1; continue; }
            while i < isi.len() && isi[i] == 0xff { i += 1; }
            if i >= isi.len() { break; }
            let marker = isi[i]; i += 1;
            if marker == 0xd9 || marker == 0xda { break; }
            if marker == 0x01 || (0xd0..=0xd7).contains(&marker) { continue; }
            if i + 2 > isi.len() { break; }
            let len = u16::from_be_bytes([isi[i], isi[i + 1]]) as usize;
            if len < 2 || i + len > isi.len() { break; }
            let sof = matches!(marker, 0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf);
            if sof && len >= 7 {
                let h = u16::from_be_bytes([isi[i + 3], isi[i + 4]]);
                let w = u16::from_be_bytes([isi[i + 5], isi[i + 6]]);
                found = w > 0 && h > 0;
                break;
            }
            i += len;
        }
        found
    } else { false };
    if !(valid_pdf || valid_png || valid_jpeg) {
        return Err(DataError::Format(format!("berkas {} bukan PDF/JPEG/PNG valid", kutip(&path.display().to_string()))));
    }
    use sha2::{Digest, Sha256};
    Ok(Sha256::digest(&isi).iter().map(|b| format!("{b:02x}")).collect())
}

use rusqlite::types::Value;

fn vt(x: Option<String>) -> Value {
    x.map(Value::Text).unwrap_or(Value::Null)
}
fn vi(x: Option<i64>) -> Value {
    x.map(Value::Integer).unwrap_or(Value::Null)
}
fn vf(x: Option<f64>) -> Value {
    x.map(Value::Real).unwrap_or(Value::Null)
}

enum Hasil {
    Baru,
    Sama,
    Beda(Vec<String>),
}

/// Impor hanya menambah: baris baru ditulis; baris yang sudah ada dibandingkan dan TIDAK ditimpa.
fn tambah_atau_bandingkan(
    tx: &rusqlite::Transaction,
    tabel: &str,
    kunci: &[(&str, Value)],
    kolom: &[(&str, Value)],
) -> Result<Hasil, DataError> {
    let syarat: Vec<String> = kunci.iter().enumerate().map(|(i, (k, _))| format!("{k}=?{}", i + 1)).collect();
    let pilih: Vec<&str> = kolom.iter().map(|(k, _)| *k).collect();
    let sql = format!("SELECT {} FROM {tabel} WHERE {}", if pilih.is_empty() { "1".to_string() } else { pilih.join(",") }, syarat.join(" AND "));
    let nilai_kunci: Vec<&Value> = kunci.iter().map(|(_, v)| v).collect();
    let lama: Option<Vec<Value>> = tx
        .query_row(&sql, rusqlite::params_from_iter(nilai_kunci.iter()), |r| {
            (0..pilih.len().max(1)).map(|i| r.get::<_, Value>(i)).collect()
        })
        .optional()?;
    match lama {
        None => {
            let semua: Vec<&(&str, Value)> = kunci.iter().chain(kolom.iter()).collect();
            let nama: Vec<&str> = semua.iter().map(|(k, _)| *k).collect();
            let tanda: Vec<String> = (1..=semua.len()).map(|i| format!("?{i}")).collect();
            tx.execute(
                &format!("INSERT INTO {tabel}({}) VALUES({})", nama.join(","), tanda.join(",")),
                rusqlite::params_from_iter(semua.iter().map(|(_, v)| v)),
            )?;
            Ok(Hasil::Baru)
        }
        Some(l) => {
            let beda: Vec<String> = kolom
                .iter()
                .zip(l.iter())
                .filter(|((_, baru), lama)| baru != *lama)
                .map(|((k, baru), lama)| format!("{k}: {} → {}", kutip(&teks_nilai(lama)), kutip(&teks_nilai(baru))))
                .collect();
            Ok(if beda.is_empty() { Hasil::Sama } else { Hasil::Beda(beda) })
        }
    }
}

fn teks_nilai(v: &Value) -> String {
    match v {
        Value::Null => "kosong".into(),
        Value::Integer(i) => i.to_string(),
        Value::Real(f) => f.to_string(),
        Value::Text(t) => t.clone(),
        Value::Blob(_) => "<blob>".into(),
    }
}

fn lapor_beda(run: &mut RunRecord, nama: &str, beda: Vec<String>) {
    run.tambah(
        nama,
        "sama dengan database",
        &format!("xlsx berbeda dengan database ({}); tidak diubah — perubahan harus lewat keputusan Head of Tax Operations", beda.join("; ")),
        Verdict::Blocked,
    );
}


fn serial_ke_tanggal(f: f64, epoch_mac: bool) -> Option<NaiveDate> {
    if !(1.0..=2_958_465.0).contains(&f) {
        return None;
    }
    let epoch = if epoch_mac { NaiveDate::from_ymd_opt(1904, 1, 1)? } else { NaiveDate::from_ymd_opt(1899, 12, 30)? };
    epoch.checked_add_signed(Duration::days(f.floor() as i64))
}

/// Impor base data. Baris bermasalah tidak disimpan dan dilaporkan sebagai cek per baris.
pub fn impor_base(db: &mut Db, path: &Path, klien: &str) -> Result<RunRecord, DataError> {
    if !kode_baku(klien) || klien.contains('/') {
        return Err(DataError::Format(format!("kode klien tidak baku: {} (huruf besar, angka, '-')", kutip(klien))));
    }
    let mut run = RunRecord::baru("Tax.Data");
    run.input.push((path.display().to_string(), sha256_file(path)?));

    let mut wb = open_workbook_auto(path).map_err(|e| DataError::Format(format!("tidak bisa membuka xlsx: {e}")))?;
    let ada: Vec<String> = wb.sheet_names().to_vec();
    let hilang: Vec<&str> = ["Wilayah", "Toko", "Objek", "Foto", "Siklus"]
        .into_iter()
        .filter(|s| !ada.iter().any(|a| a == s))
        .collect();
    if !hilang.is_empty() {
        return Err(DataError::Format(format!("sheet tidak ada di file: {}", hilang.join(", "))));
    }
    let wilayah = Lembar::baca(&mut wb, "Wilayah")?;
    let toko = Lembar::baca(&mut wb, "Toko")?;
    let objek = Lembar::baca(&mut wb, "Objek")?;
    let foto = Lembar::baca(&mut wb, "Foto")?;
    let siklus = Lembar::baca(&mut wb, "Siklus")?;
    wilayah.wajib(&["Kode Wilayah", "Nama"])?;
    toko.wajib(&["Kode Toko", "Nama Toko", "Kode Wilayah"])?;
    objek.wajib(&["ID Objek", "Kode Toko", "Kode Jenis", "Lebar (cm)", "Tinggi (cm)", "Muka"])?;
    foto.wajib(&["ID Objek", "Nama File"])?;
    siklus.wajib(&["ID Siklus", "ID Objek", "Jenis Pengurusan", "Status Siklus"])?;

    let tx = db.conn_mut().transaction()?;
    tx.execute(
        "INSERT INTO klien(kode,nama) VALUES(?1,?1) ON CONFLICT(kode) DO NOTHING",
        [klien],
    )?;

    // Wilayah — kontak, telepon, rekening sengaja tidak dibaca.
    let mut n_wil = 0;
    for (i, b) in wilayah.baris().enumerate() {
        let Some(kode) = b.teks("Kode Wilayah") else {
            if b.berisi() {
                run.tambah(&format!("Wilayah baris {}", i + 2), "Kode Wilayah terisi", "baris berisi tanpa kode", Verdict::Fail);
            }
            continue;
        };
        let nama_w = format!("wilayah {kode}");
        if !kode_baku(&kode) || kode.contains('/') {
            run.tambah(&nama_w, "kode wilayah baku", "kode wilayah tidak baku", Verdict::Fail);
            continue;
        }
        let rentang = |judul: &str, min: f64, maks: f64, bulat: bool| -> Result<Option<f64>, String> {
            match b.angka_ketat(judul)? {
                Some(f) if f < min || f > maks => Err(format!("{judul} di luar rentang {min}–{maks}: {f}")),
                Some(f) if bulat && f.fract() != 0.0 => Err(format!("{judul} harus bilangan bulat: {f}")),
                x => Ok(x),
            }
        };
        let angka = (|| Ok::<_, String>((rentang("Tarif Denda per Bulan", 0.0, 0.1, false)?, rentang("Maks Bulan Denda", 0.0, 60.0, true)?, rentang("Batas Denda (% pokok)", 0.0, 100.0, false)?)))();
        let (tarif, maks, batas) = match angka {
            Ok(x) => x,
            Err(e) => {
                run.tambah(&nama_w, "angka denda valid", &e, Verdict::Fail);
                continue;
            }
        };
        match tambah_atau_bandingkan(
            &tx,
            "wilayah",
            &[("kode", Value::Text(kode.clone()))],
            &[
                ("nama", vt(b.teks_s("Nama"))),
                ("tarif_denda_bulan", vf(tarif)),
                ("maks_bulan_denda", vi(maks.map(|m| m as i64))),
                ("batas_denda_persen", vf(batas)),
            ],
        )? {
            Hasil::Beda(d) => {
                lapor_beda(&mut run, &format!("wilayah {kode}"), d);
                continue;
            }
            Hasil::Baru | Hasil::Sama => {}
        }
        n_wil += 1;
    }
    run.tambah("sheet Wilayah", "semua baris berkode", &format!("{n_wil} wilayah"), Verdict::Pass);

    let mut n_toko = 0;
    for (i, b) in toko.baris().enumerate() {
        let Some(kode) = b.teks("Kode Toko") else {
            if b.berisi() {
                run.tambah(&format!("Toko baris {}", i + 2), "Kode Toko terisi", "baris berisi tanpa kode", Verdict::Fail);
            }
            continue;
        };
        if !kode_baku(&kode) || kode.contains('/') {
            run.tambah(&format!("toko {kode}"), "kode toko huruf besar/angka/-", "kode toko tidak baku", Verdict::Fail);
            continue;
        }
        let wil = b.teks("Kode Wilayah");
        let wil_ada = match &wil {
            Some(w) => tx.query_row("SELECT 1 FROM wilayah WHERE kode=?1", [w], |_| Ok(())).optional()?.is_some(),
            None => false,
        };
        if !wil_ada {
            run.tambah(&format!("toko {kode}"), "wilayah terdaftar", &format!("wilayah {} tidak ada", wil.unwrap_or_default()), Verdict::Fail);
            continue;
        }
        match tambah_atau_bandingkan(
            &tx,
            "toko",
            &[("kode", Value::Text(kode.clone()))],
            &[
                ("klien", Value::Text(klien.to_string())),
                ("nama", vt(b.teks_s("Nama Toko"))),
                ("alamat", vt(b.teks_s("Alamat"))),
                ("wilayah", vt(wil.clone())),
                ("status", vt(b.teks_s("Status Toko"))),
            ],
        )? {
            Hasil::Beda(d) => {
                lapor_beda(&mut run, &format!("toko {kode}"), d);
                continue;
            }
            Hasil::Baru | Hasil::Sama => {}
        }
        n_toko += 1;
    }
    run.tambah("sheet Toko", "semua baris berkode", &format!("{n_toko} toko"), Verdict::Pass);

    let mut n_obj = 0;
    let mut sudah_obj = std::collections::HashSet::new();
    for (i, b) in objek.baris().enumerate() {
        let Some(id) = b.teks("ID Objek") else {
            if b.berisi() {
                run.tambah(&format!("Objek baris {}", i + 2), "ID Objek terisi", "baris berisi tanpa ID Objek", Verdict::Fail);
            }
            continue;
        };
        let nama = format!("objek {id}");
        if !sudah_obj.insert(id.clone()) {
            run.tambah(&nama, "ID unik", &format!("ID ganda di baris {}; baris ini diabaikan", i + 2), Verdict::Fail);
            continue;
        }
        let oid = match id.parse::<ObjekId>() {
            Ok(o) => o,
            Err(e) => {
                run.tambah(&nama, "ID KodeToko-Jenis", &e.0, Verdict::Fail);
                continue;
            }
        };
        if id != oid.to_string() || !kode_baku(&id) {
            run.tambah(&nama, "ID bentuk baku", &format!("tulis sebagai {oid}"), Verdict::Fail);
            continue;
        }
        let kode_toko = b.teks("Kode Toko").unwrap_or_default();
        if oid.toko != kode_toko {
            run.tambah(&nama, "kode toko di ID = Kode Toko", &format!("ID menyebut {} tetapi Kode Toko {kode_toko}", oid.toko), Verdict::Fail);
            continue;
        }
        let jenis_teks = b.teks("Kode Jenis").unwrap_or_default();
        match jenis_teks.parse::<Jenis>() {
            Ok(j) if j == oid.jenis => {}
            Ok(j) => {
                run.tambah(&nama, "jenis di ID = Kode Jenis", &format!("ID {} tetapi Kode Jenis {j}", oid.jenis), Verdict::Fail);
                continue;
            }
            Err(e) => {
                run.tambah(&nama, "Kode Jenis dikenal", &e.0, Verdict::Fail);
                continue;
            }
        }
        let ada = tx.query_row("SELECT 1 FROM toko WHERE kode=?1", [&kode_toko], |_| Ok(())).optional()?.is_some();
        if !ada {
            run.tambah(&nama, "toko terdaftar", &format!("toko {kode_toko} tidak ada"), Verdict::Fail);
            continue;
        }
        let mut ukuran = [None, None, None];
        let mut salah = None;
        for (k, judul) in ["Lebar (cm)", "Tinggi (cm)", "Muka"].iter().enumerate() {
            match b.angka_ketat(judul) {
                Ok(Some(f)) if f < 1.0 => salah = Some(format!("{judul} harus ≥ 1: {f}")),
                Ok(Some(f)) if f > 10_000.0 => salah = Some(format!("{judul} tidak masuk akal (> 10.000): {f}")),
                Ok(Some(f)) if k == 2 && f.fract() != 0.0 => salah = Some(format!("Muka harus bilangan bulat: {f}")),
                Ok(Some(f)) if k == 2 && f > 20.0 => salah = Some(format!("Muka tidak masuk akal (> 20): {f}")),
                Ok(Some(f)) if (f - f.round()).abs() > 0.01 => salah = Some(format!("{judul} bukan cm bulat: {f}")),
                Ok(Some(f)) => ukuran[k] = Some(f.round() as i64),
                Ok(None) => {}
                Err(e) => salah = Some(e),
            }
        }
        if let Some(e) = salah {
            run.tambah(&nama, "ukuran angka positif", &e, Verdict::Fail);
            continue;
        }
        let tgl = (|| -> Result<_, String> {
            Ok((b.tanggal("Masa Berlaku Awal")?, b.tanggal("Masa Berlaku Akhir")?, b.tanggal("Tgl Penutupan")?))
        })();
        let (masa_awal, masa_akhir, tgl_tutup) = match tgl {
            Ok(t) => t,
            Err(e) => {
                run.tambah(&nama, "tanggal terbaca", &e, Verdict::Fail);
                continue;
            }
        };
        let (catatan, disensor) = match b.teks("Catatan") {
            Some(c) => {
                let (t, k) = sensor(&c);
                (Some(t), k)
            }
            None => (None, false),
        };
        if let (Some(aw), Some(ak)) = (masa_awal, masa_akhir) {
            if aw > ak {
                run.tambah(&nama, "masa awal ≤ masa akhir", &format!("masa awal {aw} setelah masa akhir {ak}"), Verdict::Fail);
                continue;
            }
        }
        match tambah_atau_bandingkan(
            &tx,
            "objek",
            &[("id", Value::Text(id.clone()))],
            &[
                ("toko", Value::Text(kode_toko.clone())),
                ("jenis", Value::Text(oid.jenis.to_string())),
                ("lebar_cm", vi(ukuran[0])),
                ("tinggi_cm", vi(ukuran[1])),
                ("muka", vi(ukuran[2])),
                ("teks_sumber", vt(b.teks_s("Jenis Reklame (teks sumber)"))),
                ("ukuran_nota", vt(b.teks_s("Ukuran di Nota Bapenda"))),
                ("masa_awal", vt(masa_awal.map(|t| t.to_string()))),
                ("masa_akhir", vt(masa_akhir.map(|t| t.to_string()))),
                ("status", vt(b.teks_s("Status Objek"))),
                ("tgl_tutup", vt(tgl_tutup.map(|t| t.to_string()))),
                ("no_surat_tutup", vt(b.teks_s("No. Surat Penutupan"))),
                ("catatan", vt(catatan)),
            ],
        )? {
            Hasil::Beda(d) => {
                lapor_beda(&mut run, &nama, d);
                continue;
            }
            Hasil::Baru | Hasil::Sama => {}
        }
        if ukuran.iter().any(|u| u.is_none()) {
            run.tambah(&nama, "ukuran lengkap", "tersimpan tanpa ukuran", Verdict::Conditional("ukuran perlu diukur".into()));
        }
        if disensor {
            run.tambah(&nama, "catatan tanpa nomor pribadi", "nomor HP/rekening disensor dari catatan", Verdict::Conditional("periksa catatan asli".into()));
        }
        n_obj += 1;
    }
    run.tambah("sheet Objek", "objek valid dengan toko terdaftar", &format!("{n_obj} objek"), Verdict::Pass);

    let mut n_foto = 0;
    let mut sudah_foto = std::collections::HashSet::new();
    for (i, b) in foto.baris().enumerate() {
        let (Some(id), Some(file)) = (b.teks("ID Objek"), b.teks("Nama File")) else {
            if b.berisi() {
                run.tambah(&format!("Foto baris {}", i + 2), "ID Objek dan Nama File terisi", "baris berisi tanpa kunci", Verdict::Fail);
            }
            continue;
        };
        if sensor(&file).1 {
            run.tambah(&format!("foto baris {}", i + 2), "nama file tanpa nomor panjang", "nama file memuat nomor ≥9 digit; ganti nama file", Verdict::Fail);
            continue;
        }
        let tgl_foto = match b.tanggal("Tanggal Foto") {
            Ok(t) => t,
            Err(e) => {
                run.tambah(&format!("foto {file}"), "tanggal terbaca", &e, Verdict::Fail);
                continue;
            }
        };
        if !sudah_foto.insert((id.clone(), file.clone())) {
            run.tambah(&format!("foto {file}"), "baris unik", &format!("baris ganda {}", i + 2), Verdict::Fail);
            continue;
        }
        let ada = tx.query_row("SELECT 1 FROM objek WHERE id=?1", [&id], |_| Ok(())).optional()?.is_some();
        if !ada {
            run.tambah(&format!("foto {file}"), "objek terdaftar", &format!("objek {id} tidak ada"), Verdict::Fail);
            continue;
        }
        let kondisi = b.teks_s("Kondisi / Catatan");
        match tambah_atau_bandingkan(
            &tx,
            "foto",
            &[("objek", Value::Text(id.clone())), ("nama_file", Value::Text(file.clone()))],
            &[
                ("tanggal", vt(tgl_foto.map(|t| t.to_string()))),
                ("sumber", vt(b.teks_s("Sumber"))),
                ("kondisi", vt(kondisi)),
                ("status", vt(b.teks_s("Status Foto"))),
            ],
        )? {
            Hasil::Beda(d) => {
                lapor_beda(&mut run, &format!("foto {file}"), d);
                continue;
            }
            Hasil::Baru | Hasil::Sama => {}
        }
        n_foto += 1;
    }
    run.tambah("sheet Foto", "foto dengan objek terdaftar", &format!("{n_foto} foto"), Verdict::Pass);

    let mut n_sik = 0;
    let mut sudah_sik = std::collections::HashSet::new();
    for (i, b) in siklus.baris().enumerate() {
        let Some(sid) = b.teks("ID Siklus") else {
            if b.berisi() {
                run.tambah(&format!("Siklus baris {}", i + 2), "ID Siklus terisi", "baris berisi tanpa ID Siklus", Verdict::Fail);
            }
            continue;
        };
        let nama = format!("siklus {sid}");
        if !kode_baku(&sid) {
            run.tambah(&nama, "ID siklus baku", "ID siklus tidak baku (huruf besar, angka, '-', '/')", Verdict::Fail);
            continue;
        }
        if !sudah_sik.insert(sid.clone()) {
            run.tambah(&nama, "ID unik", &format!("ID ganda di baris {}; baris ini diabaikan", i + 2), Verdict::Fail);
            continue;
        }
        let oid = b.teks("ID Objek").unwrap_or_default();
        let jenis_teks = b.teks("Jenis Pengurusan").unwrap_or_default();
        let status_teks = b.teks("Status Siklus").unwrap_or_default();
        let Ok(jenis) = jenis_teks.parse::<JenisPengurusan>() else {
            run.tambah(&nama, "satu jenis pengurusan", &format!("jenis {} tidak dikenal/kombinasi", kutip(&jenis_teks)), Verdict::Blocked);
            continue;
        };
        // Status Siklus berisi gerbang ATAU status samping; untuk status samping, gerbang dari kolom "Gerbang".
        let samping = StatusSamping::dari_label(&status_teks);
        let gerbang_kolom = b.teks("Gerbang");
        let status_gerbang = Gerbang::dari_label(&status_teks);
        if let (Some(gk), Some(sg)) = (gerbang_kolom.as_deref().and_then(Gerbang::dari_label), status_gerbang) {
            if gk != sg {
                run.tambah(&nama, "kolom Gerbang = Status Siklus", &format!("Gerbang {gk:?} tidak cocok dengan status {}", sg.label()), Verdict::Fail);
                continue;
            }
        }
        if gerbang_kolom.as_deref().is_some_and(|g| Gerbang::dari_label(g).is_none()) {
            run.tambah(&nama, "kolom Gerbang T0–T9", &format!("gerbang {} tidak dikenal", kutip(&gerbang_kolom.unwrap_or_default())), Verdict::Fail);
            continue;
        }
        let diminta = if samping.is_some() {
            gerbang_kolom.and_then(|g| Gerbang::dari_label(&g))
        } else {
            Gerbang::dari_label(&status_teks)
        };
        if diminta.is_none() && samping.is_none() {
            run.tambah(&nama, "status gerbang dikenal", &format!("status {} tidak dikenal", kutip(&status_teks)), Verdict::Blocked);
            continue;
        }
        if !tx.query_row("SELECT 1 FROM objek WHERE id=?1", [&oid], |_| Ok(())).optional()?.is_some() {
            run.tambah(&nama, "objek terdaftar", &format!("objek {oid} tidak ada"), Verdict::Blocked);
            continue;
        }
        let tgl_spk = match b.tanggal("Tgl SPK Diterima") {
            Ok(t) => t,
            Err(e) => {
                run.tambah(&nama, "tanggal terbaca", &e, Verdict::Fail);
                continue;
            }
        };

        // Bukti per gerbang: hanya nomor yang sah (bukan '-', 'belum', dsb.).
        let sah = |judul: &str| b.teks(judul).filter(|n| nomor_bukti_sah(n));
        let surat = sah("No. / File Surat Permohonan");
        let reg = sah("No. REG Nota");
        let skpd = sah("No. SKPD");
        let billing = sah("Kode Billing");
        let bukti_untuk = |g: Gerbang| -> Option<(Option<String>, Option<String>)> {
            match g {
                Gerbang::T0 | Gerbang::T1 | Gerbang::T2 => Some((None, None)),
                Gerbang::T3 => surat.clone().map(|n| (Some("surat".to_string()), Some(n))),
                Gerbang::T4 => reg.clone().map(|n| (Some("nota".to_string()), Some(n))),
                Gerbang::T5 => match (&skpd, &billing) {
                    (Some(_), Some(k)) => Some((Some("billing".to_string()), Some(k.clone()))),
                    _ => None,
                },
                _ => None,
            }
        };
        let mut dicapai = None;
        let mut alasan = String::new();
        if let Some(diminta) = diminta {
            for idx in 0..=diminta.indeks() {
                let g = Gerbang::dari_indeks(idx).expect("indeks valid");
                if g >= Gerbang::T6 {
                    alasan = format!("{} butuh bukti bayar dan persetujuan Managing Partner; naikkan lewat `atax siklus naik`", g.label());
                    break;
                }
                // T3 boleh dilewati tanpa nomor surat bila ada REG nota Bapenda (nota membuktikan pengajuan)
                match bukti_untuk(g) {
                    Some(_) => dicapai = Some(g),
                    None if g == Gerbang::T3 && reg.is_some() => dicapai = Some(g),
                    None => {
                        alasan = format!("bukti sah untuk {} tidak ada di xlsx", g.label());
                        break;
                    }
                }
            }
            if let Some(dc) = dicapai.filter(|dc| *dc < diminta) {
                run.tambah(&nama, diminta.label(), &format!("dicatat sampai {} — {alasan}", dc.label()), Verdict::Blocked);
            } else if dicapai.is_none() {
                run.tambah(&nama, diminta.label(), &format!("tidak dicatat — {alasan}"), Verdict::Blocked);
            }
        }
        let samping_teks = samping.map(|s| format!("{s:?}"));

        if tgl_spk.is_some_and(|t| t > sekarang_wita().date_naive()) {
            run.tambah(&nama, "Tgl SPK tidak di masa depan", &format!("Tgl SPK {}", tgl_spk.unwrap_or_default()), Verdict::Fail);
            continue;
        }
        // Bukti yang benar-benar dipakai sampai gerbang yang dicapai, dalam bentuk baku (huruf besar).
        let baku = |x: &Option<String>| x.as_ref().map(|n| n.trim().to_uppercase());
        let (surat_p, reg_p, skpd_p, bill_p) = match dicapai {
            Some(dc) => {
                let lewat_nota = surat.is_none();
                (
                    if dc >= Gerbang::T3 && !lewat_nota { baku(&surat) } else { None },
                    if dc >= Gerbang::T4 || (dc == Gerbang::T3 && lewat_nota) { baku(&reg) } else { None },
                    if dc >= Gerbang::T5 { baku(&skpd) } else { None },
                    if dc >= Gerbang::T5 { baku(&billing) } else { None },
                )
            }
            None => (None, None, None, None),
        };
        // Konflik dengan database dicek SEBELUM menulis apa pun; impor tidak pernah menimpa.
        let gerbang_lama: Option<Gerbang> = tx
            .query_row("SELECT ke FROM gerbang_log WHERE pengurusan=?1 ORDER BY id DESC LIMIT 1", [&sid], |r| r.get::<_, String>(0))
            .optional()?
            .and_then(|k| Gerbang::dari_label(&k));
        let sudah_ada = tx.query_row("SELECT 1 FROM pengurusan WHERE id=?1", [&sid], |_| Ok(())).optional()?.is_some();
        if sudah_ada && gerbang_lama != dicapai {
            lapor_beda(
                &mut run,
                &nama,
                vec![format!(
                    "gerbang {} → {}",
                    gerbang_lama.map(|g| g.label()).unwrap_or("-"),
                    dicapai.map(|g| g.label()).unwrap_or("-")
                )],
            );
            continue;
        }
        match tambah_atau_bandingkan(
            &tx,
            "pengurusan",
            &[("id", Value::Text(sid.clone()))],
            &[
                ("objek", Value::Text(oid.clone())),
                ("periode", vt(b.teks_s("Periode"))),
                ("jenis", Value::Text(jenis.to_string())),
                ("tgl_spk_diterima", vt(tgl_spk.map(|t| t.to_string()))),
                ("status_samping", vt(samping_teks.clone())),
                ("catatan", vt(b.teks_s("Catatan"))),
                ("no_surat", vt(surat_p.clone())),
                ("no_reg_nota", vt(reg_p.clone())),
                ("no_skpd", vt(skpd_p.clone())),
                ("kode_billing", vt(bill_p.clone())),
            ],
        )? {
            Hasil::Beda(d) => {
                lapor_beda(&mut run, &nama, d);
                continue;
            }
            Hasil::Baru | Hasil::Sama => {}
        }
        n_sik += 1;
        if let (Some(dc), None) = (dicapai, gerbang_lama) {
            for (jenis_b, no) in [("surat", &surat_p), ("nota", &reg_p), ("skpd", &skpd_p), ("billing", &bill_p)] {
                if let Some(n) = no {
                    tx.execute(
                        "INSERT INTO bukti(id,jenis,nomor) VALUES(?1,?2,?3) ON CONFLICT(id) DO NOTHING",
                        params![format!("{jenis_b}:{n}"), jenis_b, n],
                    )?;
                }
            }
            let (bj, bn) = bukti_untuk(dc).unwrap_or((None, None));
            let (bj, bn) = if bj.is_none() && dc == Gerbang::T3 { (Some("nota".to_string()), reg.clone()) } else { (bj, bn) };
            let bn = bn.map(|n| n.trim().to_uppercase());
            tx.execute(
                "INSERT INTO gerbang_log(pengurusan,dari,ke,waktu,bukti_jenis,bukti_nomor,sumber) VALUES(?1,'T0',?2,?3,?4,?5,'impor')",
                params![sid, format!("{dc:?}"), sekarang_wita().to_rfc3339(), bj, bn],
            )?;
        }
    }
    run.tambah("sheet Siklus", "siklus dengan jenis dan status dikenal", &format!("{n_sik} siklus"), Verdict::Pass);
    tx.commit()?;

    run.langkah_berikut = "Periksa baris FAIL/BLOCKED dengan sumber dokumennya".into();
    run.pemilik_langkah = "Tax Data Analyst".into();
    Ok(run)
}
