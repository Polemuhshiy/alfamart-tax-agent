# Pangkat skill — dari Prajurit sampai Jenderal Besar

Turunan dari protokol evolution Teraphy Seeds untuk skill jabatan praktik pajak reklame. Pangkat menyatakan **kematangan skill**, terpisah dari status jabatan (Associate … Director). Setiap kenaikan butuh bukti; tidak ada kenaikan karena waktu atau karena skill "terlihat jelas".

| Pangkat | Syarat naik ke pangkat ini | Boleh dipakai untuk |
|---|---|---|
| Prajurit (kandidat) | SKILL.md ditulis, format valid | latihan dan uji saja |
| Bintara (teruji) | Uji skenario: tanpa skill (baseline) lalu dengan skill, ≥3 ulangan per varian, semua kriteria lulus, dibaca manual | tugas nyata dengan pengawasan Tax Quality Assurance Manager per langkah |
| Perwira Pertama (terverifikasi) | ≥1 kasus nyata selesai dengan run record dan QA PASS, tanpa angka/bukti karangan | tugas nyata; QA per gerbang |
| Perwira Menengah (stabil, difix) | ≥5 kasus nyata di ≥2 wilayah tanpa regresi; versi dikunci | operasi rutin |
| Perwira Tinggi (jenderal) | Audit independen Head of Internal Audit PASS; terbukti lebih baik dari baseline pada kasus baru | mengajar jabatan lain, dipakai untuk klien/wilayah baru |
| Jenderal Besar (kanonik) | Persetujuan Managing Partner berversi; ≥2 klien atau ≥5 wilayah Indonesia Timur | standar praktik |

## Aturan
- **Turun pangkat otomatis** ke Prajurit bila: mengarang bukti/angka, menaikkan gerbang tanpa bukti atau persetujuan, melewati batas wewenang. Kegagalan biasa (keliru, kurang lengkap) turun satu pangkat.
- **Perubahan isi skill** mengembalikan versi baru ke Bintara dan wajib uji ulang skenario yang sama plus skenario kegagalan yang memicu perubahan. Versi lama disimpan untuk rollback.
- **Tetap dinamis:** setiap pelajaran terverifikasi dari register keputusan diusulkan sebagai perubahan skill, diuji, baru dipasang. Pelajaran tidak boleh melonggarkan batas wewenang.
- Status dicatat di register pangkat skill (`docs/pangkat-skill.md`): skill, versi, pangkat, bukti, tanggal, penilai.
