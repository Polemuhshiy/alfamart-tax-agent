# Kerangka kerja lintas host — CDO Tax Agent
Status: DRAF (menunggu persetujuan Managing Partner) · Dasar: Tax.Core, CST, run contract Seeds, K-008

## 1. Peran
| Peran | Siapa | Tugas | Tidak boleh |
|---|---|---|---|
| Managing Partner | Anda | menyetujui keputusan, merge, pembayaran, surat resmi | — |
| Direktur kerja | Claude | analisis laporan, keputusan teknis, menulis/menutup tugas, register keputusan | menulis kode atau audit rutin (hemat kredit) |
| Pelaksana | GPT/Codex **atau** Hermes | mengerjakan satu tugas sampai PR | mengaudit pekerjaannya sendiri, merge |
| Auditor | host yang **bukan** pelaksana tugas itu | memeriksa PR terhadap kriteria + mencoba membobol | mengubah repo |

Rotasi bawaan: pelaksana bergantian per tugas (GPT, Hermes, GPT, …); auditor selalu host lainnya.

## 2. Satu sumber kebenaran
- Semua koordinasi lewat repo: `docs/tugas/` (antrian), `docs/register-keputusan.md`, `docs/kinerja-host.md`, `docs/runs/`.
- Chat bukan sumber kebenaran: apa pun yang disepakati di chat dianggap belum ada sampai tertulis di repo.

## 3. Siklus status tugas
`TERBUKA → DIKERJAKAN(pelaksana, waktu) → MENUNGGU AUDIT(PR, HEAD) → DIAUDIT(auditor, verdict) → MENUNGGU PERSETUJUAN → SELESAI`
Cabang: `DIKEMBALIKAN` (audit FAIL → kembali ke pelaksana yang sama), `BLOCKED` (butuh keputusan → ke Direktur kerja).
- **Kunci:** host mengklaim tugas dengan commit status `DIKERJAKAN`. Kunci kedaluwarsa bila 24 jam tanpa commit; tugas boleh diambil host lain dengan catatan.
- **Ketergantungan:** tugas mencantumkan `Bergantung pada:`; tugas tidak boleh diklaim sebelum dependensinya SELESAI.
- **Berkas yang disentuh:** setiap tugas menyebut berkas/folder yang akan diubah. Dua tugas yang menyentuh berkas sama tidak boleh DIKERJAKAN bersamaan.
- **Batas putaran:** maksimal 3 putaran DIKEMBALIKAN per tugas. Putaran ke-4 → BLOCKED, Direktur kerja memecah atau merancang ulang tugas (pelajaran dari 9 putaran audit tahap 1).

## 4. Serah-terima (format wajib)
Pelaksana menutup dengan **Laporan pelaksana**, auditor dengan **Laporan audit**; keduanya di file tugas, bagian masing-masing:
```
Tugas / Repo-branch-PR / HEAD (SHA lengkap)
Verdict: PASS / CONDITIONAL / FAIL
Per kriteria: <kode> – <verdict> – <bukti: nama tes atau file:baris>
Perintah dijalankan: <perintah> → <hasil>
Belum beres / BLOCKED / NOT RUN: <...>
Pelajaran usulan: <satu kalimat, atau "tidak ada">
Langkah berikutnya: <satu langkah> – <pemilik>
```
- Klaim tanpa perintah yang dijalankan = NOT RUN, bukan PASS.
- Auditor memeriksa HEAD yang sama dengan yang dilaporkan pelaksana; HEAD berubah = audit ulang.

## 5. Ukuran audit (hemat kredit)
Auditor memeriksa: (a) diff PR, (b) setiap kriteria tugas, (c) aturan inti yang mungkin terdampak diff (daftar di `AGENTS.md`), (d) minimal satu upaya bobol per kriteria. Audit penuh seluruh repo hanya bila diminta Direktur kerja.

## 6. Dinamis: belajar dan menyesuaikan
- **Pelajaran:** setiap laporan memuat satu pelajaran usulan. Direktur kerja memilih yang terbukti → register (L-xxx) → aturan di AGENTS.md atau tes regresi. Pelajaran tidak boleh melonggarkan wewenang.
- **Kinerja host** (`docs/kinerja-host.md`): per tugas dicatat pelaksana, auditor, putaran audit, temuan yang lolos ke audit berikutnya. Dipakai untuk mengatur rotasi: host yang sering lolos temuan tingkat tinggi ditempatkan lebih sering sebagai pelaksana dengan audit oleh host yang paling teliti, bukan dihukum.
- **Tinjau kerangka** tiap 10 tugas SELESAI atau bila sebuah tugas mencapai BLOCKED karena batas putaran.

## 7. Eskalasi
- Pertanyaan teknis → tulis BLOCKED + pertanyaan di file tugas → Direktur kerja menjawab di file itu.
- Keputusan bisnis, wewenang, uang, data pribadi → Managing Partner, dicatat di register.
- Konflik antar laporan (pelaksana PASS, auditor FAIL) → Direktur kerja memutuskan berdasarkan bukti perintah yang dijalankan, bukan klaim.
