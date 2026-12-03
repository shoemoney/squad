#!/usr/bin/python3
"""Capture current release, sequentially, with the established offline VHS recipes."""
import hashlib,json,os,subprocess,sys
from pathlib import Path
base=Path(__file__).resolve().parent; repo=base.parents[2]; evidence=base/'evidence'; target=Path.home()/'squad-targets/recordings'; binary=target/'release/squad'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
env={k:v for k,v in os.environ.items() if not any(s in k.upper() for s in ('KEY','TOKEN','SECRET','PASSWORD')) and not k.startswith('SQUAD_')}
env.update(CARGO_TARGET_DIR=str(target),CARGO_BUILD_JOBS='6',REC_BINARY=str(binary),OMP_THREAD_LIMIT='1')
manifest=dict(source_commit=subprocess.check_output(['git','rev-parse','origin/integration/v0.9.0-rc1'],text=True).strip(),binary_version=subprocess.check_output([str(binary),'--version'],text=True).strip(),binary_sha256=sha(binary),fixture_sha256=sha(target/'release/examples/mock_openrouter'),fixture=True,live_provider_calls=False,build_jobs=6)
prior=json.loads((base/'build.json').read_text()) if (base/'build.json').exists() else {}
variants=prior.get('fixture_variants',[prior['fixture_sha256']] if prior.get('fixture_sha256') else [])
manifest['fixture_variants']=list(dict.fromkeys(variants+[manifest['fixture_sha256']]))
(base/'build.json').write_text(json.dumps(manifest,indent=2)+'\n')
for name in sys.argv[1:]:
 d=evidence/name
 for folder in ('marks','steps'):
  (d/folder).mkdir(parents=True,exist_ok=True)
  for stale in (d/folder).glob('*.png'):stale.unlink()
 tape=(base/'recipes'/f'{name}.tape').read_text().replace('{{MEDIA}}',str(base)).replace('{{EVIDENCE}}',str(evidence))
 tape=tape.replace('Hide\n','Env REC_BINARY '+json.dumps(str(binary))+'\nEnv CARGO_TARGET_DIR '+json.dumps(str(target))+'\nHide\n',1)
 tape='\n'.join('Screenshot '+json.dumps(line.split(' ',1)[1]) if line.startswith('Screenshot ') and not line.startswith('Screenshot "') else line for line in tape.splitlines())+'\n'
 (base/f'{name}.tape').write_text(tape)
 env['REC_GRID_REPORT']=str(d/'terminal-grid.json')
 with (d/'capture.log').open('w') as log: subprocess.run(['vhs',str(base/f'{name}.tape')],cwd=repo,env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
 (base/f'{name}.mp4').replace(d/'raw.mp4')
 (d/'source-capture.json').write_text(json.dumps(dict(binary=sha(binary),fixture_sha256=manifest['fixture_sha256'],tape=sha(base/f'{name}.tape'),mp4=sha(d/'raw.mp4')),indent=2)+'\n')
 print('captured '+name,flush=True)
