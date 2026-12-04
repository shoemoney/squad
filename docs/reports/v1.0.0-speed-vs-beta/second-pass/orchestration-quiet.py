import os,time,json,shutil,subprocess as sp
from pathlib import Path
repo=Path.cwd();h=Path.home()/'squad-build-internal';tools=h/'speed-second-tools';out=repo/'docs/reports/v1.0.0-speed-vs-beta/second-pass/quiet-five';target=h/'speed-quiet-build';source=repo.parent/'speed-quiet-beta';py=h/'speed-quiet-python';bins=h/'speed-quiet-binaries'
def run(a,cwd=repo):print('RUN',*map(str,a),flush=True);sp.run(list(map(str,a)),cwd=cwd,check=True)
while not (out.parent/'bin-only/cleanup.json').exists():time.sleep(3)
try:
 run(['rtk','proxy','python3','-m','venv',py]);run(['rtk','proxy',py/'bin/pip','install','pyte==0.8.2','wcwidth==0.9.6']);run(['rtk','proxy','clang','-dynamiclib','-O2',repo/'scripts/review-kit/v2/egress_connect.c','-o',py/'guard.dylib'])
 run(['rtk','git','worktree','add','--detach',source,'v0.9.0-beta.1']);(source/'crates/squad-store/examples').mkdir(exist_ok=True);shutil.copy2(repo/'crates/squad-store/examples/speed_open.rs',source/'crates/squad-store/examples/speed_open.rs')
 for name,cwd in [('beta',source),('fixed',repo)]:
  for args in [['-p','squad-cli','--bin','squad'],['-p','squad-store','--example','speed_open']]:run(['rtk','proxy','env','CARGO_TARGET_DIR='+str(target),'cargo','build','--locked','--release','-j','8',*args],cwd)
  d=bins/name;(d/'examples').mkdir(parents=True);shutil.copy2(target/'release/squad',d/'squad');shutil.copy2(target/'release/examples/speed_open',d/'examples/speed_open');shutil.copy2(tools/'examples/mock_openrouter',d/'examples/mock_openrouter')
 run(['rtk','proxy',py/'bin/python',repo/'scripts/perf-event-loop.py','--beta-pair','--beta',bins/'beta/squad','--trunk',bins/'fixed/squad','--guard',py/'guard.dylib','--out',out,'--runs','20','--cases','startup,store,catalog','--max-load','6'])
finally:
 if source.exists():
  (source/'crates/squad-store/examples/speed_open.rs').unlink(missing_ok=True);run(['rtk','git','worktree','remove',source])
 for d in [target,py,bins]:shutil.rmtree(d,ignore_errors=True)
 out.mkdir(exist_ok=True);(out/'cleanup.json').write_text(json.dumps({str(d):d.exists() for d in [target,py,bins,source]},indent=2))
