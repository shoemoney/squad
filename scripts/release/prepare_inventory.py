#!/usr/bin/env python3
"""Generate release inventory from the CLI owner's source, pinned by tagged policy."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys

from verify_release import inventory, validate_policy, unique_object

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def prepare(root, output, policy_root=None):
    generator=root/'scripts/e2e/inventory.py'
    if not generator.exists():
        raise RuntimeError('CLI inventory generator absent: integrate origin/fix/v1.0.0-cli-contract-reconcile scripts/e2e inventory.py, cli-surface.json, coverage.json and suite dependencies')
    code='import inventory; print(inventory.render(inventory.derive()), end="")'
    content=subprocess.check_output([sys.executable,'-c',code],cwd=root/'scripts/e2e',text=True)
    output.parent.mkdir(parents=True,exist_ok=True)
    output.write_text(content)
    policy_path=(policy_root or root)/'scripts/release/row-policy.json'
    policy=json.loads(policy_path.read_text(),object_pairs_hook=unique_object)['cli']
    ids=inventory(output,'cli')
    validate_policy(policy,ids)
    inputs=[root/'scripts/e2e'/p for p in ['inventory.py','cli-surface.json','coverage.json','suite.py']]
    inputs += sorted((root/'crates').glob('*/src/**/*.rs'))
    manifest=dict(schema_version=1,source_commit=subprocess.check_output(['git','-C',str(root),'rev-parse','HEAD'],text=True).strip(),
                  generator='scripts/e2e/inventory.py: derive + render',ids=sorted(ids),inventory_sha256=sha(output),
                  policy_sha256=sha(policy_path),inputs={str(p.relative_to(root)):sha(p) for p in inputs})
    if policy_root is not None:
        manifest['policy_origin_commit']=subprocess.check_output(['git','-C',str(policy_root),'rev-parse','HEAD'],text=True).strip()
        manifest['policy_origin']='controller-overlay-rehearsal'
    output.with_name('cli-inventory.json').write_text(json.dumps(manifest,indent=2,sort_keys=True)+'\n')
    return manifest

if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root',type=Path,default=Path(__file__).resolve().parents[2])
    parser.add_argument('--output',type=Path)
    parser.add_argument('--policy-root',type=Path,help='rehearsal controller policy overlay, explicitly stamped in pin')
    args=parser.parse_args()
    root=args.root.resolve()
    try:
        manifest=prepare(root,args.output or root/'target/release-inventory/FEATURES.md',args.policy_root)
        print(f"Pinned {len(manifest['ids'])} CLI rows from {manifest['source_commit']}")
    except Exception as error:
        parser.exit(1,str(error)+'\n')
