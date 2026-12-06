//! `atax` — perintah kantor praktik pajak reklame.
//! Setiap perintah menyimpan catatan run dan mencetak ringkasannya.
//! Kode keluar: 0 = PASS/N/A/CONDITIONAL, 2 = BLOCKED/NOT RUN, 1 = FAIL.
mod paket;
use atax_core::*;
use atax_data::{ekspor_xlsx, impor_base, impor_spk, periksa_berkas, Db};
use chrono::NaiveDate;
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "atax", version, about = "Eastern Indonesia Advertising Tax Practice — Air Karst CDO")]
struct Cli {
    /// File database
    #[arg(long, global = true, default_value = "atax.db")]
    db: PathBuf,
    /// Cetak catatan run sebagai JSON
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    perintah: Perintah,
}

#[derive(Subcommand)]
enum Perintah {
    /// Periksa integritas paket secara lokal
    #[command(subcommand)]
    Periksa(Periksa),
    /// Tax Data Analyst: data master
    #[command(subcommand)]
    Data(Data),
    /// Engagement Intake Associate: SPK klien
    #[command(subcommand)]
    Spk(Spk),
    /// Gerbang siklus T0–T9
    #[command(subcommand)]
    Siklus(Siklus),
    /// Head of Tax Operations: register keputusan dan pelajaran
    #[command(subcommand)]
    Core(Core),
}

#[derive(Subcommand)]
enum Periksa {
    Paket {
        #[arg(long, default_value = ".")]
        root: PathBuf,
    },
}

#[derive(Subcommand)]
enum Data {
    /// Buat atau buka database
    Init,
    /// Impor base data xlsx
    Impor {
        xlsx: PathBuf,
        #[arg(long, default_value = "ALFAMART")]
        klien: String,
    },
    /// Ekspor ke xlsx
    Ekspor { xlsx: PathBuf },
    /// Jumlah baris per tabel dan per gerbang
    Ringkas,
}

#[derive(Subcommand)]
enum Spk {
    /// Impor SPK klien (xlsx per wilayah) menjadi pengurusan per objek
    Impor {
        xlsx: PathBuf,
        /// Tahun pajak, mis. 2026
        #[arg(long)]
        tahun: i32,
    },
}

#[derive(Subcommand)]
enum Siklus {
    /// Naikkan gerbang satu langkah
    Naik {
        pengurusan: String,
        /// T0..T9 atau label, mis. "Dibayar"
        ke: String,
        #[arg(long)]
        bukti_jenis: Option<String>,
        #[arg(long)]
        bukti_nomor: Option<String>,
        /// Berkas scan/foto bukti; wajib untuk T6 ke atas (sha256-nya dicatat)
        #[arg(long)]
        bukti_file: Option<PathBuf>,
        #[arg(long)]
        disetujui_oleh: Option<String>,
        /// Tanggal persetujuan YYYY-MM-DD
        #[arg(long)]
        tanggal: Option<NaiveDate>,
    },
}

#[derive(Subcommand)]
enum Core {
    /// Catat keputusan atau persetujuan
    Putuskan {
        #[arg(long)]
        judul: String,
        #[arg(long)]
        start: String,
        #[arg(long)]
        finish: String,
        #[arg(long)]
        bukti: String,
        #[arg(long)]
        alternatif: String,
        #[arg(long)]
        countermodel: String,
        /// PASS, FAIL, BLOCKED, NOT RUN, "CONDITIONAL: alasan", "N/A: alasan"
        #[arg(long)]
        verdict: String,
        #[arg(long)]
        disetujui_oleh: Option<String>,
        #[arg(long)]
        hasil_teramati: Option<String>,
    },
    /// Daftar keputusan
    Keputusan,
    /// Catat pelajaran dari keputusan yang hasilnya teramati
    Pelajaran {
        #[arg(long)]
        keputusan: String,
        #[arg(long)]
        observasi: String,
        #[arg(long)]
        bukti: String,
        #[arg(long)]
        lingkup: String,
        #[arg(long)]
        usulan: String,
        #[arg(long)]
        counterexample: String,
        #[arg(long)]
        regresi: String,
        #[arg(long, default_value = "Usulan")]
        status: String,
    },
}

fn gagal(agen: &str, nama: &str, pesan: String) -> RunRecord {
    let mut r = RunRecord::baru(agen);
    r.tambah(nama, "berhasil", &pesan, Verdict::Fail);
    r
}

fn jalankan(cli: &Cli, db: &mut Db) -> RunRecord {
    match &cli.perintah {
        Perintah::Periksa(_) => unreachable!("pemeriksaan paket ditangani sebelum database dibuka"),
        Perintah::Data(Data::Init) => {
            let mut r = RunRecord::baru("Tax.Data");
            r.tambah("database", "siap", &cli.db.display().to_string(), Verdict::Pass);
            r
        }
        Perintah::Data(Data::Impor { xlsx, klien }) => {
            impor_base(db, xlsx, klien).unwrap_or_else(|e| gagal("Tax.Data", "impor", e.to_string()))
        }
        Perintah::Spk(Spk::Impor { xlsx, tahun }) => {
            impor_spk(db, xlsx, *tahun).unwrap_or_else(|e| gagal("Tax.SPK", "impor spk", e.to_string()))
        }
        Perintah::Data(Data::Ekspor { xlsx }) => {
            ekspor_xlsx(db, xlsx).unwrap_or_else(|e| gagal("Tax.Data", "ekspor", e.to_string()))
        }
        Perintah::Data(Data::Ringkas) => {
            let mut r = RunRecord::baru("Tax.Data");
            for t in ["klien", "wilayah", "toko", "objek", "foto", "pengurusan", "keputusan", "pelajaran"] {
                match db.hitung(t) {
                    Ok(n) => r.tambah(t, "", &n.to_string(), Verdict::Pass),
                    Err(e) => r.tambah(t, "", &e.to_string(), Verdict::Fail),
                }
            }
            let per_gerbang = db.conn().prepare(
                "SELECT ke, COUNT(*) FROM (SELECT pengurusan, (SELECT ke FROM gerbang_log g2 WHERE g2.pengurusan=g.pengurusan ORDER BY id DESC LIMIT 1) ke
                 FROM gerbang_log g GROUP BY pengurusan) GROUP BY ke ORDER BY ke",
            ).and_then(|mut st| st.query_map([], |x| Ok((x.get::<_, String>(0)?, x.get::<_, i64>(1)?)))?.collect::<Result<Vec<_>, _>>());
            match per_gerbang {
                Ok(v) => {
                    for (g, n) in v {
                        let label = Gerbang::dari_label(&g).map(|x| x.label()).unwrap_or("?");
                        r.tambah(&format!("gerbang {g} {label}"), "", &n.to_string(), Verdict::Pass);
                    }
                }
                Err(e) => r.tambah("per gerbang", "", &e.to_string(), Verdict::Fail),
            }
            r
        }
        Perintah::Siklus(Siklus::Naik { pengurusan, ke, bukti_jenis, bukti_nomor, bukti_file, disetujui_oleh, tanggal }) => {
            let mut r = RunRecord::baru("Tax.Core");
            let Some(g) = Gerbang::dari_label(ke) else {
                r.tambah("gerbang", "T0..T9", &format!("gerbang {} tidak dikenal", kutip(ke)), Verdict::Fail);
                return r;
            };
            let berkas = match bukti_file {
                Some(f) => match periksa_berkas(f) {
                    Ok(h) => {
                        r.input.push((f.display().to_string(), h.clone()));
                        Some(h)
                    }
                    Err(e) => {
                        r.tambah("berkas bukti", "file terbaca", &format!("{}: {e}", f.display()), Verdict::Fail);
                        return r;
                    }
                },
                None => None,
            };
            let bukti = match (bukti_jenis, bukti_nomor) {
                (Some(j), Some(n)) => Some(BuktiRef { jenis: j.clone(), nomor: n.clone(), berkas }),
                _ => None,
            };
            let setuju = match (disetujui_oleh, tanggal) {
                (Some(o), Some(t)) => Some(Persetujuan { oleh: o.clone(), tanggal: *t }),
                (Some(_), None) => {
                    r.tambah("persetujuan", "nama dan tanggal", "tanggal persetujuan kosong", Verdict::Fail);
                    return r;
                }
                _ => None,
            };
            match db.naikkan_gerbang(pengurusan, g, bukti.as_ref(), setuju.as_ref()) {
                Ok(()) => r.tambah(&format!("{pengurusan} → {g:?}"), g.label(), g.label(), Verdict::Pass),
                Err(e) => r.tambah(&format!("{pengurusan} → {g:?}"), g.label(), &e.to_string(), Verdict::Fail),
            }
            r
        }
        Perintah::Core(Core::Putuskan { judul, start, finish, bukti, alternatif, countermodel, verdict, disetujui_oleh, hasil_teramati }) => {
            let mut r = RunRecord::baru("Tax.Core");
            let v = match verdict.parse::<Verdict>() {
                Ok(v) => v,
                Err(e) => {
                    r.tambah("verdict", "PASS/FAIL/BLOCKED/NOT RUN/CONDITIONAL: alasan/N/A: alasan", &e.0, Verdict::Fail);
                    return r;
                }
            };
            let k = Keputusan {
                id: id_baru("K"),
                waktu: sekarang_wita(),
                judul: judul.clone(),
                start: start.clone(),
                finish: finish.clone(),
                bukti: bukti.clone(),
                alternatif: alternatif.clone(),
                countermodel: countermodel.clone(),
                verdict: v,
                disetujui_oleh: disetujui_oleh.clone(),
                hasil_teramati: hasil_teramati.clone(),
            };
            match db.simpan_keputusan(&k) {
                Ok(()) => r.tambah(&format!("keputusan {}", k.id), "tercatat", judul, Verdict::Pass),
                Err(e) => r.tambah("keputusan", "tercatat", &e.to_string(), Verdict::Fail),
            }
            r
        }
        Perintah::Core(Core::Keputusan) => {
            let mut r = RunRecord::baru("Tax.Core");
            match db.daftar_keputusan() {
                Ok(v) => {
                    for k in &v {
                        let oleh = k.disetujui_oleh.as_deref().unwrap_or("belum disetujui");
                        r.tambah(&k.id, "", &format!("{} — {} — {}", k.judul, k.verdict, oleh), Verdict::Pass);
                    }
                    if v.is_empty() {
                        r.tambah("register", "", "belum ada keputusan", Verdict::NA("register kosong".into()));
                    }
                }
                Err(e) => r.tambah("register", "", &e.to_string(), Verdict::Fail),
            }
            r
        }
        Perintah::Core(Core::Pelajaran { keputusan, observasi, bukti, lingkup, usulan, counterexample, regresi, status }) => {
            let mut r = RunRecord::baru("Tax.Core");
            let st = match status.parse::<StatusPelajaran>() {
                Ok(s) => s,
                Err(e) => {
                    r.tambah("status", "Usulan/Terverifikasi/Dipromosikan/Ditolak", &e.0, Verdict::Fail);
                    return r;
                }
            };
            let p = Pelajaran {
                id: id_baru("L"),
                keputusan_id: keputusan.clone(),
                observasi: observasi.clone(),
                bukti: bukti.clone(),
                lingkup: lingkup.clone(),
                usulan_aturan: usulan.clone(),
                counterexample: counterexample.clone(),
                kasus_regresi: regresi.clone(),
                status: st,
            };
            match db.simpan_pelajaran(&p) {
                Ok(()) => r.tambah(&format!("pelajaran {}", p.id), "tercatat", usulan, Verdict::Pass),
                Err(e) => r.tambah("pelajaran", "tercatat (keputusan harus ada)", &e.to_string(), Verdict::Fail),
            }
            r
        }
    }
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(c) => c,
        Err(e) => {
            let _ = e.print();
            use clap::error::ErrorKind::{DisplayHelp, DisplayVersion};
            return if matches!(e.kind(), DisplayHelp | DisplayVersion) { ExitCode::SUCCESS } else { ExitCode::from(1) };
        }
    };
    if let Perintah::Periksa(Periksa::Paket { root }) = &cli.perintah {
        return paket::jalankan(root);
    }
    let r = match Db::buka(&cli.db) {
        Ok(mut db) => {
            let r = jalankan(&cli, &mut db);
            if let Err(e) = db.simpan_run(&r) {
                eprintln!("peringatan: catatan run tidak tersimpan: {e}");
            }
            r
        }
        Err(e) => gagal("Tax.Core", "database", e.to_string()),
    };
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&r).unwrap_or_default());
    } else {
        print!("{}", r.ringkasan());
    }
    match r.verdict_akhir() {
        Verdict::Fail => ExitCode::from(1),
        Verdict::Blocked | Verdict::NotRun => ExitCode::from(2),
        _ => ExitCode::SUCCESS,
    }
}
