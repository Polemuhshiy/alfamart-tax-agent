//! Akses database: gerbang, run, keputusan, pelajaran.
use crate::DataError;
use atax_core::*;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;

pub struct Db(Connection);

impl Db {
    pub fn buka(path: &Path) -> Result<Db, DataError> {
        let conn = Connection::open(path)?;
        crate::skema::pasang(&conn)?;
        Ok(Db(conn))
    }

    pub fn conn(&self) -> &Connection {
        &self.0
    }

    pub(crate) fn conn_mut(&mut self) -> &mut Connection {
        &mut self.0
    }

    pub fn gerbang_terakhir(&self, pengurusan_id: &str) -> Result<Option<Gerbang>, DataError> {
        let ke: Option<String> = self
            .0
            .query_row(
                "SELECT ke FROM gerbang_log WHERE pengurusan=?1 ORDER BY id DESC LIMIT 1",
                [pengurusan_id],
                |r| r.get(0),
            )
            .optional()?;
        Ok(ke.and_then(|k| Gerbang::dari_label(&k)))
    }

    pub fn naikkan_gerbang(
        &mut self,
        pengurusan_id: &str,
        ke: Gerbang,
        bukti: Option<&BuktiRef>,
        setuju: Option<&Persetujuan>,
    ) -> Result<(), DataError> {
        let tx = self.0.transaction()?;
        let samping: Option<Option<String>> = tx
            .query_row("SELECT status_samping FROM pengurusan WHERE id=?1", [pengurusan_id], |r| r.get(0))
            .optional()?;
        match samping {
            None => return Err(DataError::TidakDitemukan(format!("pengurusan {pengurusan_id}"))),
            Some(Some(s)) if s == "Batal" || s == "Tertahan" => {
                return Err(DataError::Format(format!(
                    "pengurusan {pengurusan_id} berstatus {s}; buka statusnya dulu lewat keputusan Head of Tax Operations"
                )))
            }
            _ => {}
        }
        let dari: Option<Gerbang> = tx
            .query_row(
                "SELECT ke FROM gerbang_log WHERE pengurusan=?1 ORDER BY id DESC LIMIT 1",
                [pengurusan_id],
                |r| r.get::<_, String>(0),
            )
            .optional()?
            .and_then(|k| Gerbang::dari_label(&k));
        let setuju = setuju.filter(|_| ke >= Gerbang::T6);
        periksa_transisi(dari, ke, bukti, setuju, sekarang_wita().date_naive())?;
        // Bukti hanya dicatat untuk gerbang yang mewajibkannya; kunci memakai bentuk baku (jenis huruf kecil, nomor huruf besar).
        let bukti: Option<BuktiRef> = bukti.filter(|_| !ke.jenis_bukti().is_empty()).map(|b| BuktiRef {
            jenis: b.jenis.trim().to_lowercase(),
            nomor: b.nomor.trim().to_uppercase(),
            berkas: b.berkas.as_ref().map(|h| h.to_lowercase()),
        });
        let bukti = bukti.as_ref();
        if let Some(b) = bukti {
            if let Some(h) = &b.berkas {
                let dipakai: Option<String> = tx.query_row(
                    "SELECT id FROM bukti WHERE file_sha256=?1 AND id<>?2 LIMIT 1",
                    params![h, format!("{}:{}", b.jenis, b.nomor)],
                    |r| r.get(0),
                ).optional()?;
                if dipakai.is_some() {
                    return Err(DataError::Format("satu sha256 hanya boleh dipakai untuk satu gerbang per objek".into()));
                }
            }
            let kunci = format!("{}:{}", b.jenis, b.nomor);
            let lama: Option<Option<String>> =
                tx.query_row("SELECT file_sha256 FROM bukti WHERE id=?1", [&kunci], |r| r.get(0)).optional()?;
            match (&lama, &b.berkas) {
                (Some(Some(h_lama)), Some(h_baru)) if h_lama != h_baru => {
                    return Err(DataError::Format(format!(
                        "bukti {} {} sudah tercatat dengan berkas lain; satu nomor bukti hanya untuk satu berkas",
                        b.jenis, b.nomor
                    )))
                }
                (Some(None), Some(_)) => {
                    return Err(DataError::Format("bukti tercatat tanpa berkas; hash tidak dapat ditambahkan kemudian".into()));
                }
                (None, _) => {
                    tx.execute(
                        "INSERT INTO bukti(id,jenis,nomor,file_sha256) VALUES(?1,?2,?3,?4)",
                        params![kunci, b.jenis, b.nomor, b.berkas],
                    )?;
                }
                _ => {}
            }
        }
        tx.execute(
            "INSERT INTO gerbang_log(pengurusan,dari,ke,waktu,bukti_jenis,bukti_nomor,bukti_sha256,disetujui_oleh,tgl_persetujuan)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![
                pengurusan_id,
                dari.map(|g| format!("{g:?}")),
                format!("{ke:?}"),
                sekarang_wita().to_rfc3339(),
                bukti.map(|b| b.jenis.clone()),
                bukti.map(|b| b.nomor.clone()),
                bukti.and_then(|b| b.berkas.clone()),
                setuju.map(|s| crate::sensor(&s.oleh).0),
                setuju.map(|s| s.tanggal.to_string()),
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn simpan_run(&self, r: &RunRecord) -> Result<(), DataError> {
        let sn = |t: &str| crate::sensor(t).0;
        let mut r = r.clone();
        for c in r.cek.iter_mut() {
            c.nama = sn(&c.nama);
            c.diharapkan = sn(&c.diharapkan);
            c.teramati = sn(&c.teramati);
            c.verdict = sensor_verdict(&c.verdict);
        }
        r.langkah_berikut = sn(&r.langkah_berikut);
        for (path, _hash) in r.input.iter_mut() {
            *path = sn(path);
        }
        let r = &r;
        self.0.execute(
            "INSERT INTO run(id,waktu,agen,verdict,json) VALUES(?1,?2,?3,?4,?5)",
            params![
                r.id,
                r.waktu.to_rfc3339(),
                r.agen_utama,
                r.verdict_akhir().to_string(),
                serde_json::to_string(r)?
            ],
        )?;
        Ok(())
    }

    pub fn simpan_keputusan(&self, k: &Keputusan) -> Result<(), DataError> {
        let sn = |t: &str| crate::sensor(t).0;
        let k = &Keputusan {
            judul: sn(&k.judul),
            start: sn(&k.start),
            finish: sn(&k.finish),
            bukti: sn(&k.bukti),
            alternatif: sn(&k.alternatif),
            countermodel: sn(&k.countermodel),
            disetujui_oleh: k.disetujui_oleh.as_deref().map(sn),
            verdict: sensor_verdict(&k.verdict),
            hasil_teramati: k.hasil_teramati.as_deref().map(sn),
            ..k.clone()
        };
        self.0.execute(
            "INSERT INTO keputusan(id,waktu,judul,start,finish,bukti,alternatif,countermodel,verdict,disetujui_oleh,hasil_teramati)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            params![
                k.id,
                k.waktu.to_rfc3339(),
                k.judul,
                k.start,
                k.finish,
                k.bukti,
                k.alternatif,
                k.countermodel,
                k.verdict.to_string(),
                k.disetujui_oleh,
                k.hasil_teramati
            ],
        )?;
        Ok(())
    }

    pub fn daftar_keputusan(&self) -> Result<Vec<Keputusan>, DataError> {
        let mut st = self.0.prepare(
            "SELECT id,waktu,judul,start,finish,bukti,alternatif,countermodel,verdict,disetujui_oleh,hasil_teramati
             FROM keputusan ORDER BY waktu, id",
        )?;
        let rows = st.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, Option<String>>(5)?,
                r.get::<_, Option<String>>(6)?,
                r.get::<_, Option<String>>(7)?,
                r.get::<_, String>(8)?,
                r.get::<_, Option<String>>(9)?,
                r.get::<_, Option<String>>(10)?,
            ))
        })?;
        let mut out = vec![];
        for row in rows {
            let (id, waktu, judul, start, finish, bukti, alt, cm, v, oleh, hasil) = row?;
            out.push(Keputusan {
                id,
                waktu: chrono::DateTime::parse_from_rfc3339(&waktu)
                    .map_err(|e| DataError::Format(e.to_string()))?,
                judul,
                start: start.unwrap_or_default(),
                finish: finish.unwrap_or_default(),
                bukti: bukti.unwrap_or_default(),
                alternatif: alt.unwrap_or_default(),
                countermodel: cm.unwrap_or_default(),
                verdict: v.parse().map_err(|e: ParseError| DataError::Format(e.0))?,
                disetujui_oleh: oleh,
                hasil_teramati: hasil,
            });
        }
        Ok(out)
    }

    pub fn simpan_pelajaran(&self, p: &Pelajaran) -> Result<(), DataError> {
        let sn = |t: &str| crate::sensor(t).0;
        let p = &Pelajaran {
            observasi: sn(&p.observasi),
            bukti: sn(&p.bukti),
            lingkup: sn(&p.lingkup),
            usulan_aturan: sn(&p.usulan_aturan),
            counterexample: sn(&p.counterexample),
            kasus_regresi: sn(&p.kasus_regresi),
            ..p.clone()
        };
        self.0.execute(
            "INSERT INTO pelajaran(id,keputusan_id,observasi,bukti,lingkup,usulan_aturan,counterexample,kasus_regresi,status)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![
                p.id,
                p.keputusan_id,
                p.observasi,
                p.bukti,
                p.lingkup,
                p.usulan_aturan,
                p.counterexample,
                p.kasus_regresi,
                p.status.to_string()
            ],
        )?;
        Ok(())
    }

    /// Jumlah baris per tabel master.
    pub fn hitung(&self, tabel: &str) -> Result<i64, DataError> {
        const BOLEH: [&str; 12] = [
            "klien", "wilayah", "toko", "objek", "foto", "spk", "pengurusan", "bukti", "gerbang_log", "run",
            "keputusan", "pelajaran",
        ];
        if !BOLEH.contains(&tabel) {
            return Err(DataError::TidakDitemukan(format!("tabel {tabel}")));
        }
        Ok(self.0.query_row(&format!("SELECT COUNT(*) FROM {tabel}"), [], |r| r.get(0))?)
    }
}

fn sensor_verdict(v: &Verdict) -> Verdict {
    match v {
        Verdict::Conditional(a) => Verdict::Conditional(crate::sensor(a).0),
        Verdict::NA(a) => Verdict::NA(crate::sensor(a).0),
        lain => lain.clone(),
    }
}
