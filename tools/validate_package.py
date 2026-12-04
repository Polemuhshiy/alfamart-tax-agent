"""Validate the portable Alfamart Tax Agent package, from its repository root."""
import hashlib
import json
import os
import re
import sys
from pathlib import Path
from urllib.parse import unquote, urlsplit

AGENT = Path("alfamart-tax-agent")
CORE = AGENT / "references/seeds-core"
EXCLUDED = {".git", "target", "__pycache__", ".venv"}
MEDIA = {".xlsx", ".xls", ".pdf", ".jpg", ".png", ".db"}
LINK = re.compile(r"""!?\[[^\]]*\]\(\s*(?:<([^>]+)>|((?:[^\s()]|\([^()]*\))+))(?:\s+["'][^)]*["'])?\s*\)|^\s{0,3}\[[^\]]+\]:\s*(?:<([^>]+)>|(\S+))""", re.M)


def files(root):
    for directory, dirs, names in os.walk(root):
        dirs[:] = sorted(n for n in dirs if n not in EXCLUDED)
        for name in sorted(names):
            yield Path(directory) / name


def table(path, header):
    lines = iter(path.read_text().splitlines())
    for line in lines:
        if line.startswith("| " + header + " |"):
            next(lines)
            break
    for line in lines:
        if not line.startswith("|"):
            break
        yield [s.strip() for s in line.strip("|").split("|")]


def integritas(root):
    expected = {}
    for line in (root / "PROVENANCE.md").read_text().splitlines():
        m = re.fullmatch(r"([a-f0-9]{64})  (.+)", line)
        if m:
            digest, name = m.groups()
            if name in expected:
                yield "entri hash ganda"
            expected[name] = digest
    core = root / CORE
    actual = {p.relative_to(core).as_posix(): p for p in core.rglob("*") if p.is_file() or p.is_symlink()}
    if not expected or actual.keys() != expected.keys():
        yield "daftar berkas berbeda"
    for name in actual.keys() & expected.keys():
        p = actual[name]
        if p.is_symlink() or hashlib.sha256(p.read_bytes()).hexdigest() != expected[name]:
            yield "hash berbeda: " + name


def roles(root):
    return {p.name for p in (root / "roles").iterdir() if p.is_dir()}


def frontmatter(root):
    names = roles(root)
    if len(names) != 11:
        yield "jumlah folder jabatan berbeda"
    for folder in [root / AGENT, *(root / "roles" / n for n in sorted(names))]:
        lines = (folder / "SKILL.md").read_text().splitlines()
        if not lines or lines[0] != "---" or "---" not in lines[1:]:
            yield folder.name
            continue
        fields = {}
        for line in lines[1:lines.index("---", 1)]:
            key, sep, value = line.partition(":")
            value = value.strip()
            if not sep or key in fields:
                yield folder.name
                break
            if value.startswith(('"', "'")):
                if len(value) < 2 or value[-1] != value[0]:
                    yield folder.name
                    break
                value = value[1:-1]
            fields[key] = value
        desc = fields.get("description", "")
        if fields.get("name") != folder.name or not desc.startswith("Use") or len(desc) > 1024:
            yield folder.name


def jabatan(root):
    rows = list(table(root / AGENT / "SKILL.md", "Jabatan"))
    if len(rows) != 11 or len({r[0] for r in rows}) != 11 or {r[2].strip("`") for r in rows} != roles(root):
        yield "tabel jabatan dan folder berbeda"


def pangkat(root):
    ladder = {r[0].split(" (")[0] for r in table(root / AGENT / "references/pangkat-skill.md", "Pangkat")}
    rows = list(table(root / "docs/pangkat-skill.md", "Skill"))
    if {r[0] for r in rows} != roles(root) or len(rows) != 11:
        yield "register jabatan tidak lengkap"
    for row in rows:
        if row[2].split(" (")[0] not in ladder:
            yield row[0]


def tautan(root):
    pages = [root / n for n in ("AGENTS.md", "README.md")]
    pages.extend(p for p in files(root) if p.name == "SKILL.md" or (p.suffix == ".md" and p.is_relative_to(root / "docs")))
    for p in pages:
        md = re.sub(r"(?ms)^(?:```[^\n]*\n.*?^```|~~~[^\n]*\n.*?^~~~).*?$", "", p.read_text())
        md = re.sub(r"`[^`\n]*`", "", md)
        for m in LINK.finditer(md):
            ref = urlsplit(next(s for s in m.groups() if s is not None))
            path = unquote(ref.path)
            if not ref.scheme and not ref.netloc and path.lower().endswith(".md"):
                target = (p.parent / path).resolve()
                if not target.is_relative_to(root) or not target.is_file():
                    yield str(p.relative_to(root)) + ": tautan putus"


def terkena_sensor(text):
    # Padanan aturan karakter dan escape dari atax-core/src/sensor.rs.
    text = re.sub(r"""\\(?:[tnr0\\"']|u\{[^}]*\})""", " ", text)
    return any(sum(c.isnumeric() for c in run) >= 9 for run in re.split(r"[a-zA-Z\r\n]", text))


HEX_TOKEN = re.compile(r"(?<!\w)[a-fA-F0-9]{32,}(?!\w)")


def privasi(root):
    allowed = {}
    manifest = root / "tools/privasi-izin.txt"
    if manifest.exists():
        for index, entry in enumerate(manifest.read_text().splitlines(), 1):
            if not entry.strip() or entry.startswith("#"):
                continue
            match = re.fullmatch(r"([^:]+):([1-9][0-9]*):(.+)", entry)
            if not match or not match[3].strip():
                yield f"izin tidak valid pada baris {index}"
                continue
            key = (match[1], int(match[2]))
            if key in allowed:
                yield f"izin ganda pada baris {index}"
            fingerprint = re.search(r" \[sha256=([0-9a-f]{64})\]$", match[3])
            allowed[key] = fingerprint[1] if fingerprint else None
    found = set()
    for p in files(root):
        rel = p.relative_to(root)
        if p.is_symlink():
            yield str(rel) + ": symlink tidak diperiksa"
            continue
        if p.suffix.lower() in MEDIA:
            if ("tests", "fixtures") not in zip(rel.parts, rel.parts[1:]):
                yield str(rel) + ": berkas terlarang"
            continue
        if (rel.is_relative_to(CORE) or rel == Path("Cargo.lock") or rel.parts[0] == "tests"
                or (rel.parts[0] == "crates" and "tests" in rel.parts[1:-1])):
            continue
        data = p.read_bytes()
        try:
            body = data.decode("utf-8-sig")
        except UnicodeDecodeError:
            if data.startswith((b"\xff\xfe", b"\xfe\xff")):
                body = data.decode("utf-16")
            else:
                continue
        for number, line in enumerate(body.split("\n"), 1):
            if terkena_sensor(HEX_TOKEN.sub("HASH", line)):
                key = (rel.as_posix(), number)
                found.add(key)
                if key not in allowed or (allowed[key] and allowed[key] != hashlib.sha256(line.encode()).hexdigest()):
                    yield f"{rel}:{number}: sensor mendeteksi deret angka"
    for name, number in sorted(allowed.keys() - found):
        yield f"{name}:{number}: izin basi"


def main():
    root = Path.cwd().resolve()
    checks = []
    for check in (integritas, frontmatter, jabatan, pangkat, tautan, privasi):
        try:
            errors = list(check(root))
        except (OSError, ValueError, IndexError, StopIteration):
            errors = ["sumber tidak dapat divalidasi"]
        detail = sorted(set(errors))
        # Hanya tampilkan lokasi aman, tanpa isi teks pemicu.
        detail = [s if not terkena_sensor(s) and not re.search("live|siap produksi", s, re.I) else "lokasi disamarkan" for s in detail]
        checks.append(dict(check=check.__name__, status="FAIL" if errors else "PASS", detail=detail))
    failures = sum(r["status"] == "FAIL" for r in checks)
    checks.append(dict(check="ringkasan", status="FAIL" if failures else "PASS", detail=f"{failures} pemeriksaan gagal"))
    print(json.dumps({"checks": checks, "summary": {"passed": 6-failures, "failed": failures}}, ensure_ascii=False))
    return int(bool(failures))


if __name__ == "__main__":
    sys.exit(main())
