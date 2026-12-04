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
    fn berisi(&self) -> bool {
        self.sel.iter().any(|c| !matches!(c, Data::Empty) && !matches!(c, Data::String(s) if s.trim().is_empty()))
    }
    /// Angka ketat: kosong = Ok(None); teks bukan angka = Err.
    fn angka_ketat(&self, judul: &str) -> Result<Option<f64>, String> {
        match self.sel(judul) {
            None | Some(Data::Empty) => Ok(None),
            Some(Data::Int(i)) => Ok(Some(*i as f64)),
            Some(Data::Float(f)) => Ok(Some(*f)),
            Some(Data::String(t)) if t.trim().is_empty() => Ok(None),
            Some(Data::String(t)) => t.trim().parse::<f64>().map(Some).map_err(|_| format!("{judul} bukan angka: {t:?}")),
            Some(lain) => Err(format!("{judul} bukan angka: {lain:?}")),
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

/// Sensor nomor HP (08…/62…/+62…) dan nomor rekening (didahului "rek") di teks bebas.
/// Tanggal seperti 2026-12-01 dibiarkan. Mengembalikan (teks, ada_yang_disensor).
pub fn sensor(t: &str) -> (String, bool) {
    let ch: Vec<char> = t.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let mut kena = false;
    while i < ch.len() {
        let mulai_angka = ch[i].is_ascii_digit() || (ch[i] == '+' && ch.get(i + 1).is_some_and(|c| c.is_ascii_digit()));
        if mulai_angka && (i == 0 || !ch[i - 1].is_ascii_alphanumeric()) {
            let mut j = i;
            let mut digit = String::new();
            while j < ch.len() && (ch[j].is_ascii_digit() || matches!(ch[j], '-' | ' ' | '.' | '+')) {
                if ch[j].is_ascii_digit() {
                    digit.push(ch[j]);
                }
                j += 1;
            }
            while j > i && !ch[j - 1].is_ascii_digit() {
                j -= 1;
            }
            let potongan: String = ch[i..j].iter().collect();
            let sebelum: String = ch[..i].iter().collect::<String>().to_lowercase();
            let konteks_rek = sebelum.trim_end().rsplit(|c: char| c.is_whitespace()).take(3).any(|w| w.starts_with("rek"));
            let hp = (digit.starts_with("08") || digit.starts_with("628")) && (10..=14).contains(&digit.len());
            let tanggal = potongan.len() == 10 && potongan.chars().nth(4) == Some('-') && potongan.chars().nth(7) == Some('-');
            if !tanggal && (hp || (konteks_rek && digit.len() >= 6)) {
                out.push_str("[disensor]");
                kena = true;
            } else {
                out.push_str(&potongan);
            }
            i = j.max(i + 1);
            continue;
        }
        out.push(ch[i]);
        i += 1;
    }
    (out, kena)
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
    for (i, b) in objek.baris().enumerate() {
        let Some(id) = b.teks("ID Objek") else {
            if b.berisi() {
                run.tambah(&format!("Objek baris {}", i + 2), "ID Objek terisi", "baris berisi tanpa ID Objek", Verdict::Fail);
            }
            continue;
        };
        let nama = format!("objek {id}");
        let oid = match id.parse::<ObjekId>() {
            Ok(o) => o,
            Err(e) => {
                run.tambah(&nama, "ID KodeToko-Jenis", &e.0, Verdict::Fail);
                continue;
            }
        };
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
                Ok(Some(f)) if f <= 0.0 => salah = Some(format!("{judul} harus > 0: {f}")),
                Ok(Some(f)) if k == 2 && f.fract() != 0.0 => salah = Some(format!("Muka harus bilangan bulat: {f}")),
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
        let (catatan, disensor) = match b.teks("Catatan") {
            Some(c) => {
                let (t, k) = sensor(&c);
                (Some(t), k)
            }
            None => (None, false),
        };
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
                oid.jenis.to_string(),
                ukuran[0],
                ukuran[1],
                ukuran[2],
                b.teks("Jenis Reklame (teks sumber)"),
                b.teks("Ukuran di Nota Bapenda"),
                b.tanggal("Masa Berlaku Awal").map(|t| t.to_string()),
                b.tanggal("Masa Berlaku Akhir").map(|t| t.to_string()),
                b.teks("Status Objek"),
                b.tanggal("Tgl Penutupan").map(|t| t.to_string()),
                b.teks("No. Surat Penutupan"),
                catatan,
            ],
        )?;
        if ukuran[0].is_none() || ukuran[1].is_none() {
            run.tambah(&nama, "ukuran lengkap", "tersimpan tanpa ukuran", Verdict::Conditional("ukuran perlu diukur".into()));
        }
        if disensor {
            run.tambah(&nama, "catatan tanpa nomor pribadi", "nomor HP/rekening disensor dari catatan", Verdict::Conditional("periksa catatan asli".into()));
        }
        n_obj += 1;
    }
    run.tambah("sheet Objek", "objek valid dengan toko terdaftar", &format!("{n_obj} objek"), Verdict::Pass);

    let mut n_foto = 0;
    for (i, b) in foto.baris().enumerate() {
        let (Some(id), Some(file)) = (b.teks("ID Objek"), b.teks("Nama File")) else {
            if b.berisi() {
                run.tambah(&format!("Foto baris {}", i + 2), "ID Objek dan Nama File terisi", "baris berisi tanpa kunci", Verdict::Fail);
            }
            continue;
        };
        let ada = tx.query_row("SELECT 1 FROM objek WHERE id=?1", [&id], |_| Ok(())).optional()?.is_some();
        if !ada {
            run.tambah(&format!("foto {file}"), "objek terdaftar", &format!("objek {id} tidak ada"), Verdict::Fail);
            continue;
        }
        let kondisi = b.teks("Kondisi / Catatan").map(|c| sensor(&c).0);
        tx.execute(
            "INSERT INTO foto(objek,nama_file,tanggal,sumber,kondisi,status) VALUES(?1,?2,?3,?4,?5,?6)
             ON CONFLICT(objek,nama_file) DO UPDATE SET tanggal=excluded.tanggal, sumber=excluded.sumber,
               kondisi=excluded.kondisi, status=excluded.status",
            params![id, file, b.teks("Tanggal Foto"), b.teks("Sumber"), kondisi, b.teks("Status Foto")],
        )?;
        n_foto += 1;
    }
    run.tambah("sheet Foto", "foto dengan objek terdaftar", &format!("{n_foto} foto"), Verdict::Pass);

    let mut n_sik = 0;
    for (i, b) in siklus.baris().enumerate() {
        let Some(sid) = b.teks("ID Siklus") else {
            if b.berisi() {
                run.tambah(&format!("Siklus baris {}", i + 2), "ID Siklus terisi", "baris berisi tanpa ID Siklus", Verdict::Fail);
            }
            continue;
        };
        let nama = format!("siklus {sid}");
        let oid = b.teks("ID Objek").unwrap_or_default();
        let jenis_teks = b.teks("Jenis Pengurusan").unwrap_or_default();
        let status_teks = b.teks("Status Siklus").unwrap_or_default();
        let Ok(jenis) = jenis_teks.parse::<JenisPengurusan>() else {
            run.tambah(&nama, "satu jenis pengurusan", &format!("jenis {jenis_teks:?} tidak dikenal/kombinasi"), Verdict::Blocked);
            continue;
        };
        // Status Siklus berisi gerbang ATAU status samping; untuk status samping, gerbang dari kolom "Gerbang".
        let samping = StatusSamping::dari_label(&status_teks);
        let diminta = if samping.is_some() {
            b.teks("Gerbang").and_then(|g| Gerbang::dari_label(&g))
        } else {
            Gerbang::dari_label(&status_teks)
        };
        if diminta.is_none() && samping.is_none() {
            run.tambah(&nama, "status gerbang dikenal", &format!("status {status_teks:?} tidak dikenal"), Verdict::Blocked);
            continue;
        }
        let ada = tx.query_row("SELECT 1 FROM objek WHERE id=?1", [&oid], |_| Ok(())).optional()?.is_some();
        if !ada {
            run.tambah(&nama, "objek terdaftar", &format!("objek {oid} tidak ada"), Verdict::Blocked);
            continue;
        }
        tx.execute(
            "INSERT INTO pengurusan(id,objek,periode,jenis,tgl_spk_diterima,status_samping,catatan,no_surat,no_reg_nota,no_skpd,kode_billing)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)
             ON CONFLICT(id) DO UPDATE SET objek=excluded.objek, periode=excluded.periode, jenis=excluded.jenis,
               tgl_spk_diterima=excluded.tgl_spk_diterima, status_samping=excluded.status_samping, catatan=excluded.catatan,
               no_surat=excluded.no_surat, no_reg_nota=excluded.no_reg_nota, no_skpd=excluded.no_skpd, kode_billing=excluded.kode_billing",
            params![
                sid,
                oid,
                b.teks("Periode"),
                jenis.to_string(),
                b.tanggal("Tgl SPK Diterima").map(|t| t.to_string()),
                samping.map(|s| format!("{s:?}")),
                b.teks("Catatan").map(|c| sensor(&c).0),
                b.teks("No. / File Surat Permohonan"),
                b.teks("No. REG Nota"),
                b.teks("No. SKPD"),
                b.teks("Kode Billing"),
            ],
        )?;
        n_sik += 1;
        let Some(diminta) = diminta else { continue };

        // Bukti per gerbang dari kolom xlsx. Impor hanya merekam keadaan lama sampai gerbang yang berbukti, maksimal T5.
        let surat = b.teks("No. / File Surat Permohonan");
        let reg = b.teks("No. REG Nota");
        let skpd = b.teks("No. SKPD");
        let billing = b.teks("Kode Billing");
        let bukti_untuk = |g: Gerbang| -> Option<(String, String)> {
            match g {
                Gerbang::T0 | Gerbang::T1 | Gerbang::T2 => Some((String::new(), String::new())),
                Gerbang::T3 => surat.clone().map(|n| ("surat".to_string(), n)),
                Gerbang::T4 => reg.clone().map(|n| ("nota".to_string(), n)),
                Gerbang::T5 => match (&skpd, &billing) {
                    (Some(s), Some(k)) => Some(("skpd+billing".to_string(), format!("{s} | {k}"))),
                    _ => None,
                },
                _ => None,
            }
        };
        let mut dicapai = None;
        let mut alasan = String::new();
        for idx in 0..=diminta.indeks() {
            let g = Gerbang::dari_indeks(idx).expect("indeks valid");
            if g >= Gerbang::T6 {
                alasan = format!("{} butuh bukti bayar dan persetujuan Managing Partner; naikkan lewat `atax siklus naik`", g.label());
                break;
            }
            // T3 boleh dilewati tanpa nomor surat bila gerbang lebih tinggi berbukti dokumen Bapenda
            match bukti_untuk(g) {
                Some(_) => dicapai = Some(g),
                None if g == Gerbang::T3 && reg.is_some() => dicapai = Some(g),
                None => {
                    alasan = format!("bukti untuk {} tidak ada di xlsx", g.label());
                    break;
                }
            }
        }
        let Some(dicapai) = dicapai else { continue };
        if dicapai < diminta {
            run.tambah(&nama, diminta.label(), &format!("dicatat sampai {} — {alasan}", dicapai.label()), Verdict::Blocked);
        }
        let sekarang: Option<Gerbang> = tx
            .query_row("SELECT ke FROM gerbang_log WHERE pengurusan=?1 ORDER BY id DESC LIMIT 1", [&sid], |r| r.get::<_, String>(0))
            .optional()?
            .and_then(|k| Gerbang::dari_label(&k));
        match sekarang {
            Some(g) if g == dicapai => {}
            Some(g) => run.tambah(
                &nama,
                g.label(),
                &format!("status xlsx ({}) berbeda dengan database ({}); tidak diubah — gunakan `atax siklus naik`", dicapai.label(), g.label()),
                Verdict::Blocked,
            ),
            None => {
                let (bj, bn) = bukti_untuk(dicapai).filter(|(j, _)| !j.is_empty()).unzip();
                for (jenis_b, no) in [("surat", &surat), ("nota", &reg), ("skpd", &skpd), ("billing", &billing)] {
                    if let Some(n) = no {
                        tx.execute(
                            "INSERT INTO bukti(id,jenis,nomor) VALUES(?1,?2,?3) ON CONFLICT(id) DO NOTHING",
                            params![format!("{jenis_b}:{n}"), jenis_b, n],
                        )?;
                    }
                }
                tx.execute(
                    "INSERT INTO gerbang_log(pengurusan,dari,ke,waktu,bukti_jenis,bukti_nomor,sumber) VALUES(?1,NULL,?2,?3,?4,?5,'impor')",
                    params![sid, format!("{dicapai:?}"), sekarang_wita().to_rfc3339(), bj, bn],
                )?;
            }
        }
    }
    run.tambah("sheet Siklus", "siklus dengan jenis dan status dikenal", &format!("{n_sik} siklus"), Verdict::Pass);
    tx.commit()?;

    run.langkah_berikut = "Periksa baris FAIL/BLOCKED dengan sumber dokumennya".into();
    run.pemilik_langkah = "Tax Data Analyst".into();
    Ok(run)
}
