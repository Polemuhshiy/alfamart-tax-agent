#!/usr/bin/env python3
"""Verify pinned distribution payload inside the repository, read-only."""
from pathlib import Path
import hashlib,json,sys
root=Path(__file__).resolve().parent
manifest=json.loads((root/'MANIFEST.json').read_text(encoding='utf-8'))
issues=[]
expected=set(manifest['file_sha256'])
for name,digest in manifest['file_sha256'].items():
    p=root/name
    if not p.resolve().is_relative_to(root) or p.is_symlink():issues.append('unsafe: '+name);continue
    if not p.is_file():issues.append('missing: '+name);continue
    data=p.read_bytes()
    if hashlib.sha256(data).hexdigest()!=digest or len(data)!=manifest['file_bytes'][name]:issues.append('mismatch: '+name)
allowed={'MANIFEST.json','README.md','CONTRIBUTING.md','.gitignore','verify_repository.py'}
for p in root.rglob('*'):
    rel=p.relative_to(root)
    if '.git' in rel.parts:continue
    if p.is_file() and rel.as_posix() not in expected|allowed:issues.append('extra: '+rel.as_posix())
print(json.dumps({'payload_integrity':'FAIL' if issues else 'PASS','payload_files':len(expected),'issues':issues,'native_installation':'NOT RUN'},indent=2))
sys.exit(1 if issues else 0)
