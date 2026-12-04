#!/usr/bin/python3
"""Resolve portable VHS recipes and capture the real release binary sequentially."""
import hashlib,json,os,subprocess,sys,tempfile
from pathlib import Path
base=Path(__file__).resolve().parent; repo=base.parents[2]
target=Path(os.environ.get('REC_TARGET','/data/cache/targets/squad-v100-media'))
binary=target/'release/squad'; fixture=Path(os.environ.get('REC_FIXTURE','/data/cache/targets/rc09/debug/examples/mock_openrouter'))
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
env={k:v for k,v in os.environ.items() if not any(s in k.upper() for s in ('KEY','TOKEN','SECRET','PASSWORD')) and not k.startswith('SQUAD_')}
env.update(CARGO_TARGET_DIR=str(target),REC_BINARY=str(binary),REC_FIXTURE=str(fixture),OMP_THREAD_LIMIT='1')
manifest=dict(source_commit=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip(),binary_version=subprocess.check_output([str(binary),'--version'],text=True).strip(),binary_sha256=sha(binary),fixture_path=str(fixture),fixture_sha256=sha(fixture),fixture='synthetic offline fixture',live_provider_calls=False)
if not (base/'build.json').exists(): (base/'build.json').write_text(json.dumps(manifest,indent=2)+'\n')
else: assert json.loads((base/'build.json').read_text())['binary_sha256']==sha(binary)
for name in sys.argv[1:]:
 d=base/'evidence'/name
 for f in ('marks','steps'): (d/f).mkdir(parents=True,exist_ok=True)
 tape=(base/'tapes'/f'{name}.tape').read_text().replace('{{MEDIA}}',str(base)).replace('{{EVIDENCE}}',str(base/'evidence'))
 tape=tape.replace('Hide\n',f'Env REC_BINARY "{binary}"\nEnv CARGO_TARGET_DIR "{target}"\nEnv REC_FIXTURE "{fixture}"\nHide\n',1)
 tape='\n'.join('Screenshot '+json.dumps(l.split(' ',1)[1]) if l.startswith('Screenshot ') and not l.startswith('Screenshot "') else l for l in tape.splitlines())+'\n'
 env['REC_GRID_REPORT']=str(d/'terminal-grid.json')
 with tempfile.NamedTemporaryFile(suffix='.tape',mode='w') as resolved:
  resolved.write(tape); resolved.flush()
  with (d/'capture.log').open('w') as log: subprocess.run(['vhs',resolved.name],cwd=repo,env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
 if name.endswith('-close'):
  stem=name.removesuffix('-close');source=base/f'{name}-source.mp4'
  if stem=='hero': subprocess.run([sys.executable,str(base/'edit-hero.py')],env={**env,'REC_HERO_MEDIA':str(source),'REC_HERO_EVIDENCE':str(d)},check=True)
  subprocess.run([sys.executable,str(base/'close.py'),stem,'--source',str(source)],check=True)
  source.unlink()
 if name=='hero': subprocess.run([sys.executable,str(base/'edit-hero.py')],check=True)
 print('captured '+name,flush=True)
