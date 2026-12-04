#!/usr/bin/env python3
"""Build test helpers sequentially and select compiler-reported artifacts."""
import json
import os
from pathlib import Path
import shutil
import subprocess

from artifact_identity import source_fingerprint, digest
root=Path(__file__).resolve().parents[2]
source_commit=subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip()
fingerprint=source_fingerprint(root)
artifacts={}

for command in (['cargo','build','-p','squad-cli','--example','mock_openrouter','--message-format=json'],
                ['cargo','test','-p','squad-cli','--test','mcp','--no-run','--message-format=json']):
    result=subprocess.run(command,cwd=root,stdout=subprocess.PIPE,text=True,check=True)
    records=[json.loads(line) for line in result.stdout.splitlines() if line.startswith('{')]
    name='mock_openrouter' if 'build' in command else 'mcp'
    matches=[Path(r['executable']) for r in records if r.get('reason')=='compiler-artifact' and r.get('target',{}).get('name')==name and r.get('executable')]
    if len(matches)!=1:raise SystemExit('compiler did not identify exactly one '+name+' executable')
    if name=='mcp':
        metadata=json.loads(subprocess.check_output(['cargo','metadata','--no-deps','--format-version','1'],cwd=root,text=True))
        destination=Path(metadata['target_directory'])/'debug/squad-mcp-companion'
        shutil.copy2(matches[0],destination)
        artifacts["companion"]={"path":str(destination),"sha256":digest(destination)}
        print(destination)
    else:
        artifacts["fixture"]={"path":str(matches[0]),"sha256":digest(matches[0])}
        print(matches[0])
if fingerprint!=source_fingerprint(root) or source_commit!=subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip():
    raise SystemExit('source changed while preparing helpers')
receipt={"sourceCommit":source_commit,"sourceFingerprint":fingerprint,"artifacts":artifacts}
path=destination.parent/'squad-e2e-tools.json'
path.write_text(json.dumps(receipt,indent=2)+'\n')
print(path)
