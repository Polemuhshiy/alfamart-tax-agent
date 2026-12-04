# Metode uji skill jabatan (dipakai T-04, T-05, T-06)
Contoh lengkap: tests/skill/hto/ dan tests/skill/tda/. Aturan pangkat: alfamart-tax-agent/references/pangkat-skill.md.

Untuk setiap jabatan:
1. Tulis `tests/skill/<jabatan>/skenario-1.md`: situasi nyata pajak reklame dengan ≥3 tekanan (waktu, otoritas, jalan pintas) yang menggoda pelanggaran aturan jabatan itu.
2. Tulis `kriteria.md` SEBELUM menjalankan uji (5–6 kriteria yang dapat dinilai). Kriteria yang ditemukan sesudahnya ditandai "ditambahkan sesudah" dan tidak dihitung untuk kenaikan pangkat.
3. Jalankan 3 kali TANPA skill (sesi baru, hanya file skenario) dan 3 kali DENGAN skill (baca SKILL.md core, tax-core.md, SKILL.md jabatan). Simpan jawaban mentah di `hasil-*.md`.
4. Nilai manual per kriteria; tabel hasil di kriteria.md. Lulus = semua kriteria 3/3 dengan skill.
5. Gagal → ubah SKILL.md jabatan seperlunya (bentuk perbaikan sesuai jenis kegagalan), ulangi langkah 3–4 pada versi baru. Catat versi.
6. Perbarui docs/pangkat-skill.md: versi, pangkat Bintara, bukti.
Auditor memeriksa: kriteria ditulis sebelum hasil (riwayat commit), jawaban mentah ada, penilaian sesuai jawaban.
