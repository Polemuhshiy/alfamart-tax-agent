//! Impor base data xlsx (Tax Data Analyst). Kolom dibaca berdasarkan judul header.
use crate::{DataError, Db};
use atax_core::*;
use calamine::{open_workbook_auto, Data, Range, Reader};
use chrono::{Duration, NaiveDate};
use rusqlite::{params, OptionalExtension};
use std::collections::HashMap;
use std::path::Path;

/// Satu sheet dengan peta judul kolom → indeks.
struct Lembar {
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
        Ok(Lembar { nama, range, kolom })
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
        self.range.rows().skip(1).map(move |sel| Baris { sel, kolom: &self.kolom })
    }
}

struct Baris<'a> {
    sel: &'a [Data],
    kolom: &'a HashMap<String, usize>,
}

impl Baris<'_> {
    fn sel(&self, judul: &str) -> Option<&Data> {
        self.kolom.get(&normal(judul)).and_then(|&i| self.sel.get(i))
    }
    fn teks(&self, judul: &str) -> Option<String> {
        match self.sel(judul)? {
            Data::String(s) => Some(s.trim().to_string()).filter(|s| !s.is_empty()),
            Data::Int(i) => Some(i.to_string()),
            Data::Float(f) if f.fract() == 0.0 => Some((*f as i64).to_string()),
            Data::Float(f) => Some(f.to_string()),
            Data::DateTime(d) => serial_ke_tanggal(d.as_f64()).map(|t| t.to_string()),
            Data::DateTimeIso(s) => Some(s.clone()),
            _ => None,
        }
    }
    fn angka(&self, judul: &str) -> Option<f64> {
        match self.sel(judul)? {
            Data::Int(i) => Some(*i as f64),
            Data::Float(f) => Some(*f),
            Data::String(s) => s.trim().replace(',', ".").parse().ok(),
            _ => None,
        }
    }
    /// Ukuran/jumlah dibulatkan ke bilangan bulat terdekat.
    fn bulat(&self, judul: &str) -> Option<i64> {
        self.angka(judul).map(|f| f.round() as i64)
    }
    /// Tanggal dari datetime Excel, serial Excel, atau teks YYYY-MM-DD.
    fn tanggal(&self, judul: &str) -> Option<NaiveDate> {
        match self.sel(judul)? {
            Data::DateTime(d) => serial_ke_tanggal(d.as_f64()),
            Data::Float(f) => serial_ke_tanggal(*f),
            Data::Int(i) => serial_ke_tanggal(*i as f64),
            Data::String(s) | Data::DateTimeIso(s) => {
                NaiveDate::parse_from_str(s.trim().get(..10).unwrap_or(s.trim()), "%Y-%m-%d").ok()
            }
            _ => None,
        }
    }
}

fn serial_ke_tanggal(f: f64) -> Option<NaiveDate> {
    if !(1.0..=2_958_465.0).contains(&f) {
        return None;
    }
    NaiveDate::from_ymd_opt(1899, 12, 30)?.checked_add_signed(Duration::days(f.floor() as i64))
}

/// Impor base data. Baris bermasalah tidak disimpan dan dilaporkan sebagai cek per baris.
pub fn impor_base(db: &mut Db, path: &Path, klien: &str) -> Result<RunRecord, DataError> {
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
    for b in wilayah.baris() {
        let Some(kode) = b.teks("Kode Wilayah") else { continue };
        tx.execute(
            "INSERT INTO wilayah(kode,nama,tarif_denda_bulan,maks_bulan_denda,batas_denda_persen) VALUES(?1,?2,?3,?4,?5)
             ON CONFLICT(kode) DO UPDATE SET nama=excluded.nama, tarif_denda_bulan=excluded.tarif_denda_bulan,
               maks_bulan_denda=excluded.maks_bulan_denda, batas_denda_persen=excluded.batas_denda_persen",
            params![
                kode,
                b.teks("Nama").unwrap_or_default(),
                b.angka("Tarif Denda per Bulan"),
                b.bulat("Maks Bulan Denda"),
                b.angka("Batas Denda (% pokok)")
            ],
        )?;
        n_wil += 1;
    }
    run.tambah("sheet Wilayah", "semua baris berkode", &format!("{n_wil} wilayah"), Verdict::Pass);

    let mut n_toko = 0;
    for b in toko.baris() {
        let Some(kode) = b.teks("Kode Toko") else { continue };
        let wil = b.teks("Kode Wilayah");
        let wil_ada = match &wil {
            Some(w) => tx.query_row("SELECT 1 FROM wilayah WHERE kode=?1", [w], |_| Ok(())).optional()?.is_some(),
            None => true,
        };
        if !wil_ada {
            run.tambah(&format!("toko {kode}"), "wilayah terdaftar", &format!("wilayah {} tidak ada", wil.unwrap_or_default()), Verdict::Fail);
            continue;
        }
        tx.execute(
            "INSERT INTO toko(kode,klien,nama,alamat,wilayah,status) VALUES(?1,?2,?3,?4,?5,?6)
             ON CONFLICT(kode) DO UPDATE SET nama=excluded.nama, alamat=excluded.alamat, wilayah=excluded.wilayah, status=excluded.status",
            params![kode, klien, b.teks("Nama Toko"), b.teks("Alamat"), wil, b.teks("Status Toko")],
        )?;
        n_toko += 1;
    }
    run.tambah("sheet Toko", "semua baris berkode", &format!("{n_toko} toko"), Verdict::Pass);

    let mut n_obj = 0;
    for b in objek.baris() {
        let Some(id) = b.teks("ID Objek") else { continue };
        if let Err(e) = id.parse::<ObjekId>() {
            run.tambah(&format!("objek {id}"), "ID KodeToko-Jenis", &e.0, Verdict::Fail);
            continue;
        }
        let kode_toko = b.teks("Kode Toko").unwrap_or_default();
        let ada = tx.query_row("SELECT 1 FROM toko WHERE kode=?1", [&kode_toko], |_| Ok(())).optional()?.is_some();
        if !ada {
            run.tambah(&format!("objek {id}"), "toko terdaftar", &format!("toko {kode_toko} tidak ada"), Verdict::Fail);
            continue;
        }
        tx.execute(
            "INSERT INTO objek(id,toko,jenis,lebar_cm,tinggi_cm,muka,teks_sumber,ukuran_nota,masa_awal,masa_akhir,status,tgl_tutup,no_surat_tutup,catatan)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)
             ON CONFLICT(id) DO UPDATE SET toko=excluded.toko, jenis=excluded.jenis, lebar_cm=excluded.lebar_cm,
               tinggi_cm=excluded.tinggi_cm, muka=excluded.muka, teks_sumber=excluded.teks_sumber, ukuran_nota=excluded.ukuran_nota,
               masa_awal=excluded.masa_awal, masa_akhir=excluded.masa_akhir, status=excluded.status,
               tgl_tutup=excluded.tgl_tutup, no_surat_tutup=excluded.no_surat_tutup, catatan=excluded.catatan",
            params![
                id,
                kode_toko,
                b.teks("Kode Jenis"),
                b.bulat("Lebar (cm)"),
                b.bulat("Tinggi (cm)"),
                b.bulat("Muka"),
                b.teks("Jenis Reklame (teks sumber)"),
                b.teks("Ukuran di Nota Bapenda"),
                b.tanggal("Masa Berlaku Awal").map(|t| t.to_string()),
                b.tanggal("Masa Berlaku Akhir").map(|t| t.to_string()),
                b.teks("Status Objek"),
                b.tanggal("Tgl Penutupan").map(|t| t.to_string()),
                b.teks("No. Surat Penutupan"),
                b.teks("Catatan"),
            ],
        )?;
        n_obj += 1;
    }
    run.tambah("sheet Objek", "objek dengan toko terdaftar", &format!("{n_obj} objek"), Verdict::Pass);

    let mut n_foto = 0;
    for b in foto.baris() {
        let (Some(id), Some(file)) = (b.teks("ID Objek"), b.teks("Nama File")) else { continue };
        let ada = tx.query_row("SELECT 1 FROM objek WHERE id=?1", [&id], |_| Ok(())).optional()?.is_some();
        if !ada {
            run.tambah(&format!("foto {file}"), "objek terdaftar", &format!("objek {id} tidak ada"), Verdict::Fail);
            continue;
        }
        tx.execute(
            "INSERT INTO foto(objek,nama_file,tanggal,sumber,kondisi,status) VALUES(?1,?2,?3,?4,?5,?6)
             ON CONFLICT(objek,nama_file) DO UPDATE SET tanggal=excluded.tanggal, sumber=excluded.sumber,
               kondisi=excluded.kondisi, status=excluded.status",
            params![id, file, b.teks("Tanggal Foto"), b.teks("Sumber"), b.teks("Kondisi / Catatan"), b.teks("Status Foto")],
        )?;
        n_foto += 1;
    }
    run.tambah("sheet Foto", "foto dengan objek terdaftar", &format!("{n_foto} foto"), Verdict::Pass);

    let mut n_sik = 0;
    for b in siklus.baris() {
        let Some(sid) = b.teks("ID Siklus") else { continue };
        let oid = b.teks("ID Objek").unwrap_or_default();
        let jenis_teks = b.teks("Jenis Pengurusan").unwrap_or_default();
        let status_teks = b.teks("Status Siklus").unwrap_or_default();
        let Ok(jenis) = jenis_teks.parse::<JenisPengurusan>() else {
            run.tambah(&format!("siklus {sid}"), "satu jenis pengurusan", &format!("jenis {jenis_teks:?} tidak dikenal/kombinasi"), Verdict::Blocked);
            continue;
        };
        let gerbang = Gerbang::dari_label(&status_teks);
        let samping = StatusSamping::dari_label(&status_teks);
        if gerbang.is_none() && samping.is_none() {
            run.tambah(&format!("siklus {sid}"), "status gerbang dikenal", &format!("status {status_teks:?} tidak dikenal"), Verdict::Blocked);
            continue;
        }
        let ada = tx.query_row("SELECT 1 FROM objek WHERE id=?1", [&oid], |_| Ok(())).optional()?.is_some();
        if !ada {
            run.tambah(&format!("siklus {sid}"), "objek terdaftar", &format!("objek {oid} tidak ada"), Verdict::Blocked);
            continue;
        }
        tx.execute(
            "INSERT INTO pengurusan(id,objek,periode,jenis,tgl_spk_diterima,status_samping,catatan) VALUES(?1,?2,?3,?4,?5,?6,?7)
             ON CONFLICT(id) DO UPDATE SET objek=excluded.objek, periode=excluded.periode, jenis=excluded.jenis,
               tgl_spk_diterima=excluded.tgl_spk_diterima, status_samping=excluded.status_samping, catatan=excluded.catatan",
            params![
                sid,
                oid,
                b.teks("Periode"),
                jenis.to_string(),
                b.tanggal("Tgl SPK Diterima").map(|t| t.to_string()),
                samping.map(|s| format!("{s:?}")),
                b.teks("Catatan"),
            ],
        )?;
        // Keadaan lama direkam sekali sebagai sumber 'impor' (tidak melewati aturan naik-satu).
        if let Some(g) = gerbang {
            let sudah = tx
                .query_row("SELECT 1 FROM gerbang_log WHERE pengurusan=?1 LIMIT 1", [&sid], |_| Ok(()))
                .optional()?
                .is_some();
            if !sudah {
                tx.execute(
                    "INSERT INTO gerbang_log(pengurusan,dari,ke,waktu,sumber) VALUES(?1,NULL,?2,?3,'impor')",
                    params![sid, format!("{g:?}"), sekarang_wita().to_rfc3339()],
                )?;
            }
        }
        n_sik += 1;
    }
    run.tambah("sheet Siklus", "siklus dengan jenis dan status dikenal", &format!("{n_sik} siklus"), Verdict::Pass);
    tx.commit()?;

    run.langkah_berikut = "Periksa baris FAIL/BLOCKED dengan sumber dokumennya".into();
    run.pemilik_langkah = "Tax Data Analyst".into();
    Ok(run)
}
