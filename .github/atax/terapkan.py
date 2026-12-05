#!/usr/bin/env python3
"""Terapkan tindakan dispatcher ke GitHub.

Menerima HASIL (JSON) dari dispatcher.py dan menjalankannya lewat `gh`.
Batas keras: tidak merge, tidak menulis kode, tidak menyentuh ref.

Keamanan: seluruh masukan dari Issue dibaca sebagai DATA, tidak pernah
disisipkan ke perintah shell. Nomor Issue divalidasi numerik.
"""

from __future__ import annotations

import json
import os
import re
import subprocess
import sys

REPO = os.environ["REPO"]
NOMOR = os.environ.get("ISSUE_NOMOR", "0")
HASIL = json.loads(os.environ.get("HASIL", "{}"))

# Perintah yang dilarang mutlak (kriteria 6 T-01)
TERLARANG = ("merge", "push", "checkout", "reset", "commit")


def gh(*args: str) -> tuple[int, str]:
    p = subprocess.run(["gh", *args], capture_output=True, text=True)
    return p.returncode, (p.stdout or p.stderr).strip()


def aman_nomor(n: str) -> str:
    if not re.fullmatch(r"[0-9]{1,9}", n or ""):
        raise SystemExit(f"nomor Issue tidak valid: {n!r}")
    return n


def main() -> int:
    for kata in TERLARANG:
        if kata in HASIL.get("tindakan", ""):
            raise SystemExit(f"tindakan terlarang: {HASIL.get('tindakan')}")

    nomor = aman_nomor(str(NOMOR))
    tindakan = HASIL.get("tindakan")

    # Komentar kuota habis
    if HASIL.get("komentar") == "kuota habis":
        gh("issue", "comment", nomor, "-R", REPO, "--body",
           "Kuota harian habis; tidak ada pemicu pada putaran ini.")
        print("komentar kuota terkirim")
        return 0

    if tindakan == "picu_codex":
        # Prompt HANYA dari berkas repo + nomor Issue (kriteria 8).
        berkas = HASIL.get("prompt_file", "docs/otomasi/prompt-pelaksana.md")
        _, isi = gh("api", f"repos/{REPO}/contents/{berkas}", "--jq", ".content")
        try:
            import base64
            teks = base64.b64decode(isi).decode("utf-8")
        except Exception:
            teks = f"Baca {berkas}."
        badan = f"@codex\n\n{teks}\n\nIssue: #{nomor}\n"
        gh("issue", "comment", nomor, "-R", REPO, "--body", badan)
        print(f"codex dipicu pada #{nomor}")

    elif tindakan == "tambah_label":
        for lbl in HASIL.get("label_sesudah", []):
            gh("issue", "edit", nomor, "-R", REPO, "--add-label", lbl)
        print(f"label ditambah: {HASIL.get('label_sesudah')}")

    elif tindakan == "eskalasi":
        for lbl in HASIL.get("hapus_label", []):
            gh("issue", "edit", nomor, "-R", REPO, "--remove-label", lbl)
        for lbl in HASIL.get("label_sesudah", []):
            gh("issue", "edit", nomor, "-R", REPO, "--add-label", lbl)
        gh("issue", "comment", nomor, "-R", REPO, "--body",
           f"Putaran audit mencapai batas. Eskalasi ke `atax:keputusan`: {HASIL.get('alasan')}")
        print("eskalasi terkirim")

    elif tindakan == "tutup_issue":
        gh("issue", "comment", nomor, "-R", REPO, "--body",
           "Disetujui Managing Partner. Dispatcher menutup Issue; merge dilakukan manusia.")
        gh("issue", "close", nomor, "-R", REPO)
        print("issue ditutup")

    elif tindakan in ("ambil_hermes", "tidak_ada"):
        # Hermes mengambil sendiri lewat cron; dispatcher tidak bertindak.
        print(f"{tindakan}: tidak ada aksi GitHub dari dispatcher")

    else:
        print(f"tindakan tidak dikenal: {tindakan}")
        return 1

    return 0


if __name__ == "__main__":
    sys.exit(main())
