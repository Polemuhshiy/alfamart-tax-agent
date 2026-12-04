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

    pub fn conn_mut(&mut self) -> &mut Connection {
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
        let ada: Option<i64> = tx
            .query_row("SELECT 1 FROM pengurusan WHERE id=?1", [pengurusan_id], |r| r.get(0))
            .optional()?;
        if ada.is_none() {
            return Err(DataError::TidakDitemukan(format!("pengurusan {pengurusan_id}")));
        }
        let dari: Option<Gerbang> = tx
            .query_row(
                "SELECT ke FROM gerbang_log WHERE pengurusan=?1 ORDER BY id DESC LIMIT 1",
                [pengurusan_id],
                |r| r.get::<_, String>(0),
            )
            .optional()?
            .and_then(|k| Gerbang::dari_label(&k));
        periksa_transisi(dari, ke, bukti, setuju)?;
        tx.execute(
            "INSERT INTO gerbang_log(pengurusan,dari,ke,waktu,bukti_jenis,bukti_nomor,disetujui_oleh,tgl_persetujuan)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
            params![
                pengurusan_id,
                dari.map(|g| format!("{g:?}")),
                format!("{ke:?}"),
                sekarang_wita().to_rfc3339(),
                bukti.map(|b| b.jenis.clone()),
                bukti.map(|b| b.nomor.clone()),
                setuju.map(|s| s.oleh.clone()),
                setuju.map(|s| s.tanggal.to_string()),
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn simpan_run(&self, r: &RunRecord) -> Result<(), DataError> {
        self.0.execute(
            "INSERT OR REPLACE INTO run(id,waktu,agen,verdict,json) VALUES(?1,?2,?3,?4,?5)",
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
        self.0.execute(
            "INSERT OR REPLACE INTO keputusan(id,waktu,judul,start,finish,bukti,alternatif,countermodel,verdict,disetujui_oleh,hasil_teramati)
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
        self.0.execute(
            "INSERT OR REPLACE INTO pelajaran(id,keputusan_id,observasi,bukti,lingkup,usulan_aturan,counterexample,kasus_regresi,status)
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
