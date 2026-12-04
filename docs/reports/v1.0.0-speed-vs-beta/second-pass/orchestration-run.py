import os,sys,subprocess as sp,time,json,shutil
from pathlib import Path
repo=Path.cwd(); home=Path.home(); internal=home/'squad-build-internal'; out=repo/'docs/reports/v1.0.0-speed-vs-beta/second-pass';out.mkdir(exist_ok=True)
target=internal/'speed-second-build'; source=repo.parent/'speed-second-detached'; py=internal/'speed-second-python'; saved=internal/'speed-second-binaries'
def run(args,cwd=repo,env=None):
 print('RUN', ' '.join(map(str,args)),flush=True)
 return sp.run(list(map(str,args)),cwd=cwd,env=env,check=True)
def git(*args):return sp.check_output(['git',*args],cwd=repo,text=True).strip()
while (internal/'speed-repeat-beta').exists():time.sleep(5)
shutil.copytree(internal/'speed-second-baseline',out/'quiet-original')
run(['rtk','proxy','python3','-m','venv',py]);run(['rtk','proxy',py/'bin/pip','install','pyte==0.8.2','wcwidth==0.9.6'])
run(['rtk','proxy','clang','-dynamiclib','-O2',repo/'scripts/review-kit/v2/egress_connect.c','-o',py/'guard.dylib'])
env=dict(os.environ,CARGO_TARGET_DIR=str(target));steps=[]
def build(cwd,full=False):
 args=['rtk','proxy','env','CARGO_TARGET_DIR='+str(target),'cargo','build','--locked','--release','-j','8','-p','squad-cli','--bin','squad']
 if full:args+=['-p','squad-store','--example','mock_openrouter','--example','speed_open']
 run(args,cwd)
def save(name):
 d=saved/name; (d/'examples').mkdir(parents=True,exist_ok=True);shutil.copy2(target/'release/squad',d/'squad')
 for f in ['mock_openrouter','speed_open']:shutil.copy2(target/'release/examples'/f,d/'examples'/f)
 return d/'squad'
def measure(beta,trunk,name,cases='startup',lines='10000'):
 run(['rtk','proxy',py/'bin/python',repo/'scripts/perf-event-loop.py','--beta-pair','--beta',beta,'--trunk',trunk,'--guard',py/'guard.dylib','--out',out/name,'--runs','20','--cases',cases,'--lines',lines])
 return json.loads((out/name/'summary.json').read_text())
try:
 run(['rtk','git','worktree','add','--detach',source,'v0.9.0-beta.1'])
 (source/'crates/squad-store/examples').mkdir(exist_ok=True);shutil.copy2(repo/'crates/squad-store/examples/speed_open.rs',source/'crates/squad-store/examples/speed_open.rs')
 build(source,True);beta=save('beta')
 # Only the terminal binary is built at every bisection step; dependencies share target.
 run(['rtk','git','checkout','--detach','0dd4b95f5'],source);build(source);original=save('original')
 def classify(commit):
  run(['rtk','git','checkout','--detach',commit],source);build(source);binary=save('candidate')
  result=measure(beta,binary,'bisect-'+commit[:10]);a=result['first_frame_10000_ms']['beta'];b=result['first_frame_10000_ms']['trunk']
  bad=b['median']>a['median']*1.10
  steps.append(dict(commit=commit,beta=a,candidate=b,bad=bad));(out/'bisect.json').write_text(json.dumps(steps,indent=2));return bad
 commits=[git('rev-parse','v0.9.0-beta.1')]+git('rev-list','--first-parent','--reverse','v0.9.0-beta.1..0dd4b95f5').splitlines()
 if classify(commits[-1]):
  lo=0;hi=len(commits)-1
  while hi-lo>1:
   mid=(lo+hi)//2
   if classify(commits[mid]):hi=mid
   else:lo=mid
  (out/'bisect-result.json').write_text(json.dumps(dict(first_parent_good=commits[lo],first_parent_bad=commits[hi],note='20 paired samples per step, >10% median threshold; noisy classifications are retained'),indent=2))
 else:(out/'bisect-result.json').write_text(json.dumps(dict(result='original trunk did not reproduce >10% first-frame regression; no valid bad endpoint'),indent=2))
 build(repo,True);fixed=save('fixed')
 run(['rtk','proxy','env','CARGO_TARGET_DIR='+str(target),'cargo','test','--locked','--release','-j','8','-p','squad-cli','--lib','sessions::tests'],repo)
 measure(beta,fixed,'updated-five','startup,store,catalog','0,1000,10000')
 (out/'complete.json').write_text(json.dumps(dict(status='complete',source=git('rev-parse','HEAD')),indent=2))
finally:
 if source.exists():
  (source/'crates/squad-store/examples/speed_open.rs').unlink(missing_ok=True)
  run(['rtk','git','worktree','remove',source])
 for d in [target,py,saved,internal/'speed-second-baseline']:shutil.rmtree(d,ignore_errors=True)
 (out/'cleanup.json').write_text(json.dumps({str(d):d.exists() for d in [target,py,saved,source]},indent=2))
