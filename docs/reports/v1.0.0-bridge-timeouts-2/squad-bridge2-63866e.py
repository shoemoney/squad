import os,re,sys,time,subprocess,fcntl,json
from pathlib import Path
base=Path('/var/tmp/squad-bridge2-evidence-63866e')
cases=re.findall(r'^- `(\w+)` · (\d+)s · `tests/(\w+)\.rs`$',(base/'list.md').read_text(),re.M)
assert len(cases)==22
groups=list(dict.fromkeys(g for _,_,g in cases))
def idle():
 while any(c.strip() in ('cargo','rustc','cargo-nextest','Runner.Worker') for c in subprocess.check_output(['ps','-eo','comm'],text=True).splitlines()):
  time.sleep(10)
def run_groups(side,groups):
 root=Path(f'/var/tmp/squad-bridge2-{side}-63866e')
 expected={'check':'c68d8c9f5bfa0d66dc77b440210ade209ed1d147','trunk':'c91f93f7d011de9372efbb6d81cbfd42eef2f4c9'}[side]
 assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip()==expected
 env={k:v for k,v in os.environ.items() if not k.endswith('_API_KEY') and k not in ('SQUAD_TEST_TIMEOUT_MULTIPLIER','LD_PRELOAD','SQUAD_REALTIME_FIXTURE_ROOT','RUSTC_WRAPPER')}
 env.update(CARGO_TARGET_DIR=str(Path.home()/f'squad-targets/flakes-63866e6baba8dcdc/bridge2-{side}'),CARGO_BUILD_JOBS='4',RUST_BACKTRACE='1')
 for g in groups:
  selected=[(n,int(d)) for n,d,t in cases if t==g]
  src=root/'crates/squad-core/tests'/f'{g}.rs'
  missing=[n for n,_ in selected if not src.exists() or not re.search(r'\b'+n+r'\b',src.read_text())]
  if len(missing)==len(selected):
   print(side,g,'all absent',flush=True)
  else:
   with open('/data/cache/targets/squad-dev3-cargo.lock','a') as lock:
    fcntl.flock(lock,fcntl.LOCK_EX);idle()
    build=base/f'{side}-{g}.build.log'
    cmd=['nice','-n','15','cargo','test','--offline','-p','squad-core','--test',g,'--no-run']
    with build.open('w') as log:
     status=subprocess.call(cmd,cwd=root,env=env,stdout=log,stderr=subprocess.STDOUT)
   if status:
    print(side,g,'build failed',status,flush=True);continue
   binary=re.findall(r'Executable tests/\S+ \(([^)]+)\)',build.read_text())[-1]
  for n,d in selected:
   start=time.monotonic()
   if n in missing:
    code=None
   else:
    idle()
    with (base/f'{side}-{g}-{n}.log').open('w') as log:
     code=subprocess.call(['nice','-n','15','timeout','--kill-after=5',str(max(120,d*4)),binary,n,'--exact','--nocapture','--test-threads=1'],cwd=root,env=env,stdout=log,stderr=subprocess.STDOUT)
   row=dict(side=side,test=n,group=g,code=code,seconds=time.monotonic()-start,source=expected)
   with (base/'runs.jsonl').open('a') as f:f.write(json.dumps(row)+'\n')
   print(row,flush=True)
priority=['agents_integration','m5_debate_audit','m5b_debate_audit']
for subset in (priority,[g for g in groups if g not in priority]):
 for side in ('check','trunk'):run_groups(side,subset)
