#!/usr/bin/env python3
"""Dispatcher sinyal Alfamart Tax Agent — logika state machine murni.

Menerapkan tabel sinyal docs/otomasi/desain.md TANPA memanggil GitHub.
Fungsi murni: (event + label + riwayat + kuota) -> tindakan.

Kriteria T-01:
  1. Setiap baris tabel sinyal menghasilkan tindakan dan label sesudahnya benar
  2. Putaran ke-4 -> atax:keputusan; kuota habis -> tidak memicu, komentar "kuota habis"
  3. atax:stop di Issue kontrol -> tidak ada tindakan
  4. Label/Issue dari aktor selain Managing Partner/dispatcher diabaikan
  5. Auditor tidak pernah sama dengan pelaksana
  6. Dispatcher tidak merge, tidak menulis kode, izin token minimum
  7. Fallback perlu:ketuk-codex setelah 15 menit tanpa reaksi Codex
  8. Isi Issue/komentar tidak dimasukkan mentah ke prompt (cegah injeksi)
"""

from __future__ import annotations

import json
import sys
from dataclasses import dataclass, field, asdict
from typing import Any

# --- Label kanonik ---------------------------------------------------------
KERJAKAN = "atax:kerjakan"
AUDIT = "atax:audit"
DIKEMBALIKAN = "atax:dikembalikan"
KEPUTUSAN = "atax:keputusan"
PERSETUJUAN = "atax:persetujuan"
STOP = "atax:stop"
KETUK_CODEX = "perlu:ketuk-codex"
OLEH_CODEX = "oleh:codex"
OLEH_HERMES = "oleh:hermes"

ALL_ATAX = {KERJAKAN, AUDIT, DIKEMBALIKAN, KEPUTUSAN, PERSETUJUAN, STOP}

# Aktor yang boleh memberi label sinyal (desain.md §Pengaman)
AKTOR_DIIZINKAN = {"managing-partner", "dispatcher"}

# Batas putaran sebelum eskalasi (kerangka §3)
PUTARAN_MAKS = 4
# Menit tunggu reaksi Codex sebelum fallback (kriteria 7)
MENIT_KETUK = 15
# Kuota harian bawaan (desain.md §Pengaman)
KUOTA_BAWAAN = 6


@dataclass
class Keadaan:
    """Masukan dispatcher. Semua opsional agar mudah diuji."""

    nomor_issue: int = 0
    label: list[str] = field(default_factory=list)
    aktor_label: str = ""          # siapa yang memasang label terakhir
    pelaksana: str = ""            # dari label oleh:*
    stop_aktif: bool = False       # label atax:stop ada di Issue kontrol
    putaran_audit: int = 0         # berapa kali sudah DIKEMBALIKAN
    pemicu_codex_hari_ini: int = 0
    pengambilan_hermes_hari_ini: int = 0
    menit_sejak_pemicu: int | None = None   # None = belum pernah dipicu
    ada_reaksi_codex: bool = False
    kuota_harian: int = KUOTA_BAWAAN
    isu_teks: str = ""             # isi Issue — TIDAK boleh masuk prompt


def _tindakan(jenis: str, **kw: Any) -> dict[str, Any]:
    out: dict[str, Any] = {"tindakan": jenis}
    out.update(kw)
    return out


def putuskan(k: Keadaan) -> dict[str, Any]:
    """Fungsi murni: keadaan -> tindakan. Tanpa efek samping."""
    labels = set(k.label)

    # Pelaksana diturunkan dari label oleh:* bila belum diisi eksplisit.
    pelaksana = k.pelaksana
    if not pelaksana:
        if OLEH_CODEX in labels:
            pelaksana = OLEH_CODEX
        elif OLEH_HERMES in labels:
            pelaksana = OLEH_HERMES

    # Kriteria 3: stop menang atas segalanya
    if k.stop_aktif:
        return _tindakan("tidak_ada", alasan="atax:stop aktif di Issue kontrol")

    # Kriteria 4: aktor tidak berwenang diabaikan
    if k.aktor_label and k.aktor_label not in AKTOR_DIIZINKAN:
        return _tindakan(
            "tidak_ada",
            alasan=f"aktor '{k.aktor_label}' tidak berwenang memasang label sinyal",
        )

    # Tidak ada label sinyal -> tidak ada tindakan
    if not (labels & ALL_ATAX):
        return _tindakan("tidak_ada", alasan="tidak ada label atax:*")

    # Kriteria 2b: putaran ke-4 -> eskalasi
    if k.putaran_audit >= PUTARAN_MAKS:
        return _tindakan(
            "eskalasi",
            label_sesudah=[KEPUTUSAN],
            alasan=f"putaran audit {k.putaran_audit} mencapai batas {PUTARAN_MAKS}",
            hapus_label=[DIKEMBALIKAN],
        )

    # Kriteria 5: auditor tidak boleh sama dengan pelaksana
    if AUDIT in labels:
        if not pelaksana:
            return _tindakan(
                "tidak_ada",
                alasan="label atax:audit tanpa pelaksana (oleh:*) — auditor tidak dapat ditentukan",
            )
        auditor = OLEH_HERMES if pelaksana == OLEH_CODEX else OLEH_CODEX
        if auditor == pelaksana:  # jaring pengaman; seharusnya tak tercapai
            return _tindakan("tidak_ada", alasan="auditor sama dengan pelaksana")
        if auditor == OLEH_CODEX:
            if k.pemicu_codex_hari_ini >= k.kuota_harian:
                return _tindakan(
                    "tidak_ada",
                    alasan="kuota habis",
                    komentar="kuota habis",
                )
            return _tindakan(
                "picu_codex",
                peran="auditor",
                prompt_file="docs/otomasi/prompt-auditor.md",
                label_sesudah=[AUDIT],
                hapus_label=[KERJAKAN, DIKEMBALIKAN],
                putaran=k.putaran_audit,
            )
        return _tindakan(
            "ambil_hermes",
            peran="auditor",
            prompt_file="docs/otomasi/prompt-auditor.md",
            label_sesudah=[AUDIT],
            hapus_label=[KERJAKAN, DIKEMBALIKAN],
            putaran=k.putaran_audit,
        )

    # atax:kerjakan -> pelaksana sesuai oleh:*
    if KERJAKAN in labels or DIKEMBALIKAN in labels:
        if not pelaksana:
            return _tindakan("tidak_ada", alasan="label kerja tanpa oleh:*")
        putaran_naik = DIKEMBALIKAN in labels
        if pelaksana == OLEH_CODEX:
            if k.pemicu_codex_hari_ini >= k.kuota_harian:
                return _tindakan("tidak_ada", alasan="kuota habis", komentar="kuota habis")
            # Kriteria 7: fallback ketuk bila Codex tidak bereaksi
            if (
                k.menit_sejak_pemicu is not None
                and k.menit_sejak_pemicu >= MENIT_KETUK
                and not k.ada_reaksi_codex
            ):
                return _tindakan(
                    "tambah_label",
                    label_sesudah=[KETUK_CODEX],
                    alasan=f"{MENIT_KETUK} menit tanpa reaksi Codex",
                )
            return _tindakan(
                "picu_codex",
                peran="pelaksana",
                prompt_file="docs/otomasi/prompt-pelaksana.md",
                label_sesudah=[KERJAKAN] if not putaran_naik else [KERJAKAN],
                hapus_label=[DIKEMBALIKAN],
                putaran=k.putaran_audit + (1 if putaran_naik else 0),
            )
        return _tindakan(
            "ambil_hermes",
            peran="pelaksana",
            prompt_file="docs/otomasi/prompt-pelaksana.md",
            label_sesudah=[KERJAKAN] if not putaran_naik else [KERJAKAN],
            hapus_label=[DIKEMBALIKAN],
            putaran=k.putaran_audit + (1 if putaran_naik else 0),
        )

    # atax:persetujuan -> dispatcher menutup, tidak merge
    if PERSETUJUAN in labels:
        return _tindakan(
            "tutup_issue",
            label_sesudah=[],
            hapus_label=[PERSETUJUAN],
            alasan="Managing Partner menyetujui; dispatcher menutup Issue dan tidak merge",
        )

    # atax:keputusan -> berhenti
    if KEPUTUSAN in labels:
        return _tindakan("tidak_ada", alasan="atax:keputusan — menunggu Claude/Managing Partner")

    return _tindakan("tidak_ada", alasan="tidak ada sinyal yang dapat ditindak")


# --- Kriteria 6 & 8: pengaman statis --------------------------------------
IZIN_TOKEN_MAKS = {"issues": "write", "pull-requests": "read", "contents": "read"}
KATA_TERLARANG_WORKFLOW = ("merge", "git push", "gh pr merge", "pull_request_target")


def periksa_workflow(yaml_teks: str) -> list[str]:
    """Kriteria 6: dispatcher tidak merge, tidak menulis kode, izin minimum.

    Komentar YAML (#) diabaikan: pernyataan seperti "# dispatcher TIDAK merge"
    adalah dokumentasi, bukan perintah.
    """
    salah: list[str] = []
    kode = "\n".join(
        baris for baris in yaml_teks.splitlines() if not baris.lstrip().startswith("#")
    )
    rendah = kode.lower()
    for kata in KATA_TERLARANG_WORKFLOW:
        if kata in rendah:
            salah.append(f"workflow memuat '{kata}' (dispatcher dilarang merge/menulis kode)")
    # Izin harus dinyatakan eksplisit dan tidak melebihi batas
    for cakupan, batas in IZIN_TOKEN_MAKS.items():
        if f"{cakupan}: write" in rendah and batas == "read":
            salah.append(f"izin '{cakupan}' melebihi batas (maks {batas})")
    if "permissions:" not in rendah:
        salah.append("workflow tanpa blok 'permissions:' eksplisit")
    return salah


def susun_prompt(prompt_file: str, nomor_issue: int, tautan_tugas: str) -> str:
    """Kriteria 8: prompt hanya dari berkas repo + nomor/tautan Issue.

    Isi Issue/komentar pengguna TIDAK pernah dimasukkan, sehingga injeksi
    lewat teks Issue tidak berpengaruh.
    """
    return (
        f"Baca dan ikuti {prompt_file}.\n"
        f"Issue: #{nomor_issue}\n"
        f"Berkas tugas: {tautan_tugas}\n"
    )


def main() -> int:
    """CLI: baca JSON Keadaan dari stdin, cetak tindakan sebagai JSON."""
    try:
        data = json.load(sys.stdin)
    except json.JSONDecodeError as e:
        json.dump({"error": f"JSON tidak valid: {e}"}, sys.stdout)
        print()
        return 2
    k = Keadaan(**{kk: vv for kk, vv in data.items() if kk in Keadaan.__dataclass_fields__})
    json.dump(putuskan(k), sys.stdout, indent=2, ensure_ascii=False)
    print()
    return 0


if __name__ == "__main__":
    sys.exit(main())
