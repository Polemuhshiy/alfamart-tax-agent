mod common;
use atax_core::*;
use atax_data::*;
use common::*;

#[test]
fn sensor_tahan_pemisah_apa_pun() {
    for t in ["0812,3456,7890", "0812\u{00a0}3456\u{00a0}7890", "0812\u{2013}3456\u{2013}7890", "０８１２３４５６７８９０", "hub: 0812 . 3456 / 7890"] {
        let (s, kena) = sensor(t);
        assert!(kena, "{t:?} -> {s}");
    }
    assert!(!sensor("BILLBOARD 9.8 M X 2.3 M X 1 MUKA").1);
    assert!(!sensor("tanda terima 2026-12-01").1);
}

#[test]
fn run_dan_keputusan_tersimpan_tersensor() {
    let d = tempfile::tempdir().unwrap();
    let db = db_baru(d.path());
    let mut r = RunRecord::baru("Tax.Core");
    r.tambah("judul hubungi 081234567890", "", "isi sel \"hub 081234567890\"", Verdict::Fail);
    db.simpan_run(&r).unwrap();
    let j: String = db.conn().query_row("SELECT json FROM run", [], |x| x.get(0)).unwrap();
    assert!(!j.contains("34567890"), "{j}");
    let k = Keputusan {
        id: "K-1".into(), waktu: sekarang_wita(), judul: "x".into(), start: "".into(), finish: "".into(), bukti: "".into(),
        alternatif: "".into(), countermodel: "".into(), verdict: Verdict::Conditional("hubungi 0812-3456-7890".into()),
        disetujui_oleh: None, hasil_teramati: None,
    };
    db.simpan_keputusan(&k).unwrap();
    let v: String = db.conn().query_row("SELECT verdict FROM keputusan", [], |x| x.get(0)).unwrap();
    assert!(!v.contains("3456"), "{v}");
}

#[test]
fn ukuran_mendekati_nol_ditolak() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    let r = impor_base(&mut db, &buat_xlsx(d.path(), "1.xlsx", &[["R919-PS", "R919", "PS", "0.004", "240", "2", "", ""]], &[]), "ALFAMART").unwrap();
    assert!(r.cek.iter().any(|c| c.nama == "objek R919-PS" && c.verdict == Verdict::Fail));
}

#[test]
fn tanggal_dengan_teks_tambahan_ditolak() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    let r = impor_base(&mut db, &buat_xlsx(d.path(), "1.xlsx", &[["R919-PS", "R919", "PS", "155", "240", "2", "2026-01-01 s/d 2027-12-31", ""]], &[]), "ALFAMART").unwrap();
    assert!(r.cek.iter().any(|c| c.nama == "objek R919-PS" && c.verdict == Verdict::Fail));
}

#[test]
fn gerbang_tak_dikenal_pada_status_samping_ditolak() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    let r = impor_base(&mut db, &buat_xlsx(d.path(), "1.xlsx", &[OBJ_OK], &[["R919-PS/1", "R919-PS", "2026", "PJG", "", "", "", "", "Batal", "T12"]]), "ALFAMART").unwrap();
    assert!(r.cek.iter().any(|c| c.nama.contains("R919-PS/1") && c.verdict != Verdict::Pass));
}

#[test]
fn bukti_dipakai_ulang_dengan_berkas_lain_ditolak() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_baru(d.path());
    db.conn().execute_batch(
        "INSERT INTO klien(kode,nama) VALUES('A','A'); INSERT INTO toko(kode,klien) VALUES('R1','A');
         INSERT INTO objek(id,toko,jenis) VALUES('R1-PS','R1','PS');
         INSERT INTO pengurusan(id,objek,jenis) VALUES('P1','R1-PS','PJG'); INSERT INTO pengurusan(id,objek,jenis) VALUES('P2','R1-PS','PJG');").unwrap();
    let s = Persetujuan { oleh: "Managing Partner".into(), tanggal: sekarang_wita().date_naive() };
    for p in ["P1", "P2"] {
        for g in [Gerbang::T0, Gerbang::T1, Gerbang::T2, Gerbang::T3, Gerbang::T4, Gerbang::T5] {
            let b = BuktiRef { jenis: g.jenis_bukti().first().copied().unwrap_or("").into(), nomor: format!("{p}/2026/0001"), berkas: None };
            db.naikkan_gerbang(p, g, Some(&b), None).unwrap();
        }
    }
    let b1 = BuktiRef { jenis: "bukti_bayar".into(), nomor: "TRF-20261204-0001".into(), berkas: Some("a".repeat(64)) };
    db.naikkan_gerbang("P1", Gerbang::T6, Some(&b1), Some(&s)).unwrap();
    let b2 = BuktiRef { berkas: Some("b".repeat(64)), ..b1.clone() };
    assert!(db.naikkan_gerbang("P2", Gerbang::T6, Some(&b2), Some(&s)).is_err());
    let h: String = db.conn().query_row("SELECT bukti_sha256 FROM gerbang_log WHERE pengurusan='P1' AND ke='T6'", [], |x| x.get(0)).unwrap();
    assert_eq!(h, "a".repeat(64));
}

#[test]
fn berkas_bukti_harus_dokumen_nyata() {
    let d = tempfile::tempdir().unwrap();
    let kosong = d.path().join("kosong.pdf");
    std::fs::write(&kosong, b"").unwrap();
    assert!(periksa_berkas(&kosong).is_err());
    let teks = d.path().join("palsu.pdf");
    std::fs::write(&teks, vec![b'a'; 4096]).unwrap();
    assert!(periksa_berkas(&teks).is_err());
    let pdf = d.path().join("asli.pdf");
    let mut isi = b"%PDF-1.7\n1 0 obj\nxref\n".to_vec();
    isi.resize(2048, b'0');
    isi.extend_from_slice(b"%%EOF");
    std::fs::write(&pdf, &isi).unwrap();
    assert_eq!(periksa_berkas(&pdf).unwrap().len(), 64);
}
