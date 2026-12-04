import os,time,json,shutil,subprocess as sp
from pathlib import Path
repo=Path.cwd();h=Path.home()/'squad-build-internal';tools=h/'speed-second-tools';target=h/'speed-second-build';source=repo.parent/'speed-second-detached';py=h/'speed-corrected-python';bins=h/'speed-corrected-binaries';out=repo/'docs/reports/v1.0.0-speed-vs-beta/second-pass/bin-only';out.mkdir(exist_ok=True)
def run(a,cwd=repo):print('RUN',*map(str,a),flush=True);sp.run(list(map(str,a)),cwd=cwd,check=True)
def git(*a):return sp.check_output(['git',*a],cwd=repo,text=True).strip()
while not (tools/'retain.log').exists() or 'retained build output' not in (tools/'retain.log').read_text():time.sleep(2)
run(['rtk','proxy','python3','-m','venv',py]);run(['rtk','proxy',py/'bin/pip','install','pyte==0.8.2','wcwidth==0.9.6']);run(['rtk','proxy','clang','-dynamiclib','-O2',repo/'scripts/review-kit/v2/egress_connect.c','-o',py/'guard.dylib'])
steps=[]
def build(commit,name):
 run(['rtk','git','checkout','--detach',commit],source)
 run(['rtk','proxy','env','CARGO_TARGET_DIR='+str(target),'cargo','build','--locked','--release','-j','8','-p','squad-cli','--bin','squad'],source)
 d=bins/name;(d/'examples').mkdir(parents=True,exist_ok=True);shutil.copy2(target/'release/squad',d/'squad');shutil.copy2(tools/'examples/mock_openrouter',d/'examples/mock_openrouter');return d/'squad'
def measure(a,b,name):
 run(['rtk','proxy',py/'bin/python',repo/'scripts/perf-event-loop.py','--beta-pair','--beta',a,'--trunk',b,'--guard',py/'guard.dylib','--out',out/name,'--runs','20','--cases','startup','--lines','10000'])
 return json.loads((out/name/'summary.json').read_text())['first_frame_10000_ms']
try:
 run(['rtk','git','worktree','add','--detach',source,'v0.9.0-beta.1']);beta=build('v0.9.0-beta.1','beta')
 def bad(c):
  b=build(c,'candidate');s=measure(beta,b,c[:10]);flag=s['trunk']['median']>s['beta']['median']*1.10;steps.append(dict(commit=c,beta=s['beta'],candidate=s['trunk'],bad=flag));(out/'steps.json').write_text(json.dumps(steps,indent=2));return flag
 commits=[git('rev-parse','v0.9.0-beta.1')]+git('rev-list','--first-parent','--reverse','v0.9.0-beta.1..0dd4b95f5').splitlines()
 if bad(commits[-1]):
  lo=0;hi=len(commits)-1
  while hi-lo>1:
   mid=(lo+hi)//2
   if bad(commits[mid]):hi=mid
   else:lo=mid
  a=build(commits[lo],'good');b=build(commits[hi],'bad');s=measure(a,b,'boundary-control');files=git('diff','--name-only',commits[lo],commits[hi]).splitlines()
  result=dict(good=commits[lo],bad=commits[hi],files=files,direct_control=s,note='Direct confirmation retained; threshold classifications alone are not causal proof')
 else:result=dict(result='No bad endpoint: matching terminal-only builds did not reproduce >10% regression')
 (out/'result.json').write_text(json.dumps(result,indent=2))
finally:
 if source.exists():run(['rtk','git','worktree','remove',source])
 for d in [target,py,bins]:shutil.rmtree(d,ignore_errors=True)
 (out/'cleanup.json').write_text(json.dumps({str(d):d.exists() for d in [target,py,bins,source]},indent=2))
