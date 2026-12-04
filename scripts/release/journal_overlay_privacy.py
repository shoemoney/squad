#!/usr/bin/env python3
"""Supplement the journal screen-ID matrix with the observed stateful overlays."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time
import journal_screen_privacy as matrix
from journal_screen_contract import scan
from verify_release import embedded_commit
import tui_slice_c
import tui_slice_d
import journeys

ROOT=Path(__file__).resolve().parents[2]
_original_matches=matrix.matches
matrix.matches=lambda state,target: bool(state.get(target.removeprefix('flag:'))) if target.startswith('flag:') else _original_matches(state,target)

def completion(r):
    matrix.room(r);r.send(text='@');r.wait(lambda s:s.get('completion_open'))

PLANS={
 'export_open':('happy',tui_slice_c.export),
 'action_menu':('happy',tui_slice_c.actions),
 'completion_open':('happy',completion),
 'pending_human':('happy',tui_slice_c.human_step),
 'pending_pick':('happy',tui_slice_c.pick),
 'readiness_pending':('ready-unusable',tui_slice_c.readiness),
 'recovery_menu':('happy',tui_slice_d.model_price_recovery),
 'patch_running':('happy',tui_slice_c.patch_running),
 'awaiting_ack':('happy',tui_slice_c.admission_wait),
 'save_failed':('happy',journeys.save_repair),
}

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary',type=Path);parser.add_argument('--provider',type=Path,required=True)
    parser.add_argument('--tools-manifest',type=Path,required=True);parser.add_argument('--output',type=Path,required=True)
    parser.add_argument('--only',nargs='+',choices=sorted(PLANS));args=parser.parse_args()
    binary=args.binary.resolve();args.output.mkdir(parents=True,exist_ok=False)
    source=embedded_commit(subprocess.check_output([str(binary),'--version'],text=True,env=dict(PATH='/usr/bin:/bin:/usr/sbin:/sbin',HOME=str(args.output))))
    receipt=json.loads(args.tools_manifest.read_text());provider_sha=hashlib.sha256(args.provider.read_bytes()).hexdigest()
    assert receipt['sourceCommit']==source and receipt['artifacts']['fixture']['sha256']==provider_sha,'source/helper receipt differs'
    os.environ['SQUAD_E2E_PROVIDER']=str(args.provider.resolve());rows=[]
    producer=(ROOT/'crates/squad-tui/src/review_state.rs').read_text()
    for field in PLANS:assert '"'+field+'"' in producer,'overlay field is no longer observed: '+field
    for field in sorted(args.only or PLANS):
        scenario,fn=PLANS[field];r=None;proof=None;error=None
        try:
            r=matrix.Probe(binary,args.output/field,(80,24),scenario,target='flag:'+field)
            fn(r);error='journey finished without observing overlay'
        except matrix.Captured:proof=r.proof
        except Exception as exception:error=str(exception)
        finally:
            if r is not None:r.close()
        if proof:
            try:
                files=[*r.out.glob('states*.jsonl'),r.out/'frames.jsonl'];scan(files)
                proof['journals']=[dict(path=str(p),sha256=hashlib.sha256(p.read_bytes()).hexdigest(),bytes=p.stat().st_size) for p in files]
            except Exception as exception:proof=None;error=str(exception)
        row=proof or dict(screen='flag:'+field,status='FAIL',reason=error)
        rows.append(row);print(field,row['status'],row.get('reason',''),flush=True)
        (args.output/'results.json').write_text(json.dumps(dict(source_commit=source,binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),provider_sha256=provider_sha,driver_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),producer_sha256=hashlib.sha256(producer.encode()).hexdigest(),complete=not bool(args.only),required_overlays=sorted(PLANS),rows=rows),indent=2)+'\n')
    return 0 if not args.only and len(rows)==len(PLANS) and all(r['status']=='PASS' for r in rows) else 1

if __name__=='__main__':raise SystemExit(main())
