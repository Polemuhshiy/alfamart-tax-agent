#!/usr/bin/env python3
"""Read legacy ZIP evidence without extraction or execution; never restore by inference."""
import argparse
import hashlib
import json
import re
import zipfile
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('export', type=Path)
args = parser.parse_args()
with zipfile.ZipFile(args.export) as archive:
    name = 'originals/library/SKILL(9).md'
    info = archive.getinfo(name)
    if info.file_size > 1000000:
        raise SystemExit('Source exceeds audit size limit')
    source = archive.read(name)
    refs = sorted(set(re.findall(
        r'(?:modules|templates)/[a-zA-Z0-9_-]+\.md|DEPENDENCIES\.md|VALIDATION\.md',
        source.decode('utf-8'))))
    names = set(archive.namelist())
    missing = [ref for ref in refs if not any(
        path == ref or path.endswith('/' + ref) for path in names)]
    print(json.dumps({
        'kind': 'legacy export dependency audit; not a behavior test',
        'export_sha256': hashlib.sha256(args.export.read_bytes()).hexdigest(),
        'source': name,
        'source_sha256': hashlib.sha256(source).hexdigest(),
        'reference_count': len(refs),
        'missing': missing,
        'status': 'INCOMPLETE' if missing else 'PRESENT_NOT_VALIDATED',
        'restoration': 'NOT PERFORMED',
        'canonical_promotion': 'NOT PERFORMED'
    }, indent=2))
