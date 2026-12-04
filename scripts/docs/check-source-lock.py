#!/usr/bin/env python3
"""Fail when code/help/UI inputs changed since the documentation audit snapshot."""
import hashlib
from pathlib import Path
import re
import subprocess
ROOT=Path(__file__).resolve().parents[2]
EXTENSIONS={'.rs','.toml','.json','.sql','.py','.sh','.yml','.yaml','.snap','.md','.in','.txt'}
PREFIXES=('crates/','scripts/','.github/workflows/','dist/','.config/')
ROOT_FILES={'catalog.json','catalog.schema.json','rust-toolchain.toml','dist-workspace.toml','install.sh','setup.sh','Cargo.toml','Cargo.lock'}
def digest():
    names=sorted(set(subprocess.check_output(['git','ls-files','--cached','--others','--exclude-standard'],cwd=ROOT,text=True).splitlines()))
    h=hashlib.sha256();count=0
    for name in names:
        p=ROOT/name
        if name not in ROOT_FILES and not (name.startswith(PREFIXES) and p.suffix in EXTENSIONS):continue
        if not p.is_file():continue
        h.update(name.encode()+b'\0'+p.read_bytes()+b'\0');count+=1
    return h.hexdigest(),count
if __name__=='__main__':
    import sys
    current,count=digest()
    if sys.argv[1:]==['--print']:
        print(current,count);raise SystemExit(0)
    report=(ROOT/'docs/reports/v1.0.0-docs-drift.md').read_text()
    m=re.search(r'<!-- docs-source-lock: ([0-9a-f]{64}) -->',report)
    if not m or m[1]!=current:
        print('Documentation source lock changed or missing: repeat the claim/tape/help review, then deliberately update the report lock.');raise SystemExit(1)
    print(f'Documentation source lock matches {count} code/config/test inputs.')
