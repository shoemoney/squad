#!/usr/bin/python3
"""Record the requested branch ancestry gate; fetch separately before invoking."""
import datetime,json,subprocess,sys
from pathlib import Path
root=Path(sys.argv[1]);root.mkdir(parents=True,exist_ok=True);p=root/'candidate-ancestry.json'
def sha(ref):
 r=subprocess.run(['git','rev-parse','--verify',ref],capture_output=True,text=True);return r.stdout.strip() if r.returncode==0 else None
head=sha('origin/integration/v0.8.0-rc1');rows=[]
for n in ['fix/v0.8.0-polish-g','fix/v0.8.0-chain-c','fix/v0.8.0-chain-d']:
 ref='origin/'+n;commit=sha(ref);ok=bool(commit) and subprocess.run(['git','merge-base','--is-ancestor',ref,head]).returncode==0;rows.append(dict(branch=n,sha=commit,ancestor=ok))
now=datetime.datetime.now(datetime.timezone.utc).isoformat();j=json.loads(p.read_text()) if p.exists() else {'started':now,'deadline_minutes':90,'polls':[]}
j['polls'].append(dict(at=now,integration=head,branches=rows,ready=all(r['ancestor'] for r in rows)));p.write_text(json.dumps(j,indent=2)+'\n');print(json.dumps(j['polls'][-1]));raise SystemExit(0 if j['polls'][-1]['ready'] else 1)
