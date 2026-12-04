import hashlib
import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
AGENT = Path("alfamart-tax-agent")
CORE = AGENT / "references/seeds-core"
ROLE = "atax-client-billing-associate"

class ValidatorTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        for path in [AGENT / "SKILL.md", AGENT / "references/pangkat-skill.md",
                     Path("docs/pangkat-skill.md"), *ROOT.glob("roles/*/SKILL.md")]:
            if path.is_absolute():
                path = path.relative_to(ROOT)
            dst = self.root / path
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / path, dst)
        # Paket sintetis bersih: tabel dan frontmatter dari repo, tanpa narasi historis.
        for path in [self.root / AGENT / "SKILL.md", *self.root.glob("roles/*/SKILL.md")]:
            original = path.read_text()
            metadata = original.split("---", 2)[1]
            table = "\n".join(line for line in original.splitlines() if line.startswith("|"))
            path.write_text("---" + metadata + "---\n" + table + "\n")
        register = self.root / "docs/pangkat-skill.md"
        names = sorted(p.name for p in (self.root / "roles").iterdir())
        register.write_text("| Skill | Versi | Pangkat |\n|---|---|---|\n" +
                            "".join(f"| {name} | satu | Prajurit |\n" for name in names))
        (self.root / "AGENTS.md").write_text("[README](README.md)")
        (self.root / "README.md").write_text("Paket contoh")
        core = self.root / CORE
        core.mkdir()
        (core / "example.md").write_bytes(b"example")
        digest = hashlib.sha256(b"example").hexdigest()
        (self.root / "PROVENANCE.md").write_text(f"```\n{digest}  example.md\n```\n")

    def run_check(self, name, root=None):
        cmd = [sys.executable, str(ROOT / "tools/validate_package.py")]
        p = subprocess.run(cmd, cwd=root or self.root, capture_output=True, text=True)
        self.assertTrue(p.stdout, p.stderr)
        report = json.loads(p.stdout)
        rows = {r["check"]: r for r in report["checks"]}
        self.assertEqual(len(rows), 7)
        self.assertNotRegex(p.stdout.lower(), "siap produksi|live")
        self.assertEqual(p.returncode == 0, all(r["status"] == "PASS" for r in rows.values()))
        return rows[name]["status"]

    def test_hash(self):
        self.assertEqual(self.run_check("integritas"), "PASS")
        (self.root / CORE / "example.md").write_bytes(b"Example")
        self.assertEqual(self.run_check("integritas"), "FAIL")

    def test_metadata(self):
        path = self.root / "roles" / ROLE / "SKILL.md"
        path.write_text(path.read_text().replace("description:", "invalid:"))
        self.assertEqual(self.run_check("frontmatter"), "FAIL")

    def test_jabatan(self):
        path = self.root / AGENT / "SKILL.md"
        path.write_text("\n".join(x for x in path.read_text().splitlines() if ROLE not in x))
        self.assertEqual(self.run_check("jabatan"), "FAIL")

    def test_pangkat(self):
        path = self.root / "docs/pangkat-skill.md"
        path.write_text(path.read_text().replace("Prajurit", "Asing", 1))
        self.assertEqual(self.run_check("pangkat"), "FAIL")

    def test_tautan(self):
        (self.root / "docs/contoh.md").write_text("[Baca](hilang.md#bagian)")
        self.assertEqual(self.run_check("tautan"), "FAIL")

    def test_privasi(self):
        (self.root / "docs/contoh.md").write_text("0" * 10)
        self.assertEqual(self.run_check("privasi"), "FAIL")

    def test_paket_bersih(self):
        self.assertEqual(self.run_check("ringkasan"), "PASS")

    def test_berkas_tambahan_dan_hilang(self):
        p = self.root / CORE / "extra.md"
        p.write_text("extra")
        self.assertEqual(self.run_check("integritas"), "FAIL")
        p.unlink()
        (self.root / CORE / "example.md").unlink()
        self.assertEqual(self.run_check("integritas"), "FAIL")

    def test_lampiran_hanya_di_fixture(self):
        path = self.root / "contoh.pdf"
        path.write_bytes(b"%PDF")
        self.assertEqual(self.run_check("privasi"), "FAIL")
        folder = self.root / "tests/fixtures"
        folder.mkdir(parents=True)
        path.rename(folder / path.name)
        self.assertEqual(self.run_check("privasi"), "PASS")

    def test_sha_provenance(self):
        path = self.root / "PROVENANCE.md"
        with path.open("a") as f:
            f.write("sha256 " + "1" * 60 + "abcd")
        self.assertEqual(self.run_check("privasi"), "PASS")

    def test_izin_basi(self):
        izin = self.root / "tools/privasi-izin.txt"
        izin.parent.mkdir()
        izin.write_text("docs/contoh.md:1:angka sintetis")
        doc = self.root / "docs/contoh.md"
        doc.write_text("0" * 10)
        self.assertEqual(self.run_check("privasi"), "PASS")
        doc.write_text("bersih")
        self.assertEqual(self.run_check("privasi"), "FAIL")

    def test_izin_terikat_isi(self):
        doc = self.root / "docs/contoh.md"
        line = "0" * 10
        doc.write_text(line)
        digest = hashlib.sha256(line.encode()).hexdigest()
        izin = self.root / "tools/privasi-izin.txt"
        izin.parent.mkdir()
        izin.write_text(f"docs/contoh.md:1:contoh [sha256={digest}]")
        self.assertEqual(self.run_check("privasi"), "PASS")
        doc.write_text("1" * 10)
        self.assertEqual(self.run_check("privasi"), "FAIL")

    def test_repo_asli(self):
        self.assertEqual(self.run_check("ringkasan", ROOT), "PASS")

if __name__ == "__main__":
    unittest.main()
