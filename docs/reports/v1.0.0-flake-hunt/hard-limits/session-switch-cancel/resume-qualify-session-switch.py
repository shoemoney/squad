import collections,datetime,fcntl,gzip,hashlib,json,os,re,shutil,subprocess,sys,time
from pathlib import Path
root=Path.cwd();tools=Path.home()/'squad-targets/flakes-tools';out=root/'docs/reports/v1.0.0-flake-hunt/hard-limits/session-switch-cancel';target=Path.home()/'squad-targets/flakes-63866e6baba8dcdc';head=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip();assert head=='6dd43534a000692903c1b341dbb9f20c4d5c8e15'
env={k:v for k,v in os.environ.items() if not k.endswith('_API_KEY') and k not in ('LD_PRELOAD','NO_COLOR','COLORTERM','SQUAD_THEME','COLORFGBG','SQUAD_TEST_TIMEOUT_MULTIPLIER') and not k.startswith('FAKETIME')};env.update(CARGO_TARGET_DIR=str(target),CARGO_BUILD_JOBS='8',RUST_TEST_THREADS='1',SQUAD_REALTIME_FIXTURE_ROOT='/dev/shm/squad-flakes-realtime-63866e6baba8dcdc',NEXTEST_EXPERIMENTAL_LIBTEST_JSON='1');Path(env['SQUAD_REALTIME_FIXTURE_ROOT']).mkdir(exist_ok=True)
def pinned():
 assert subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()==head
 subprocess.run(['git','diff','--exit-code',head,'--','crates','Cargo.toml','Cargo.lock','.config','scripts','.github'],stdout=subprocess.DEVNULL,check=True)
def identity():
 p=target/'debug/squad'
 return dict(path=str(p),version=subprocess.check_output([str(p),'--version'],text=True).strip(),sha256=hashlib.file_digest(p.open('rb'),'sha256').hexdigest())
command=['env','-u','NO_COLOR','-u','COLORTERM','-u','SQUAD_THEME','-u','COLORFGBG','bash','-c','cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'];gate=out/'gate';gate.mkdir(exist_ok=True);assert not (gate/'meta.json').exists();pinned()
with open('/data/cache/targets/squad-dev3-cargo.lock','a') as lock:
 print('Waiting for shared Cargo lock; source',head,flush=True);fcntl.flock(lock,fcntl.LOCK_EX);start=time.time();print('STANDARD GATE START',flush=True)
 with (gate/'command.log').open('w') as log:code=subprocess.call(command,env=env,stdout=log,stderr=subprocess.STDOUT)
 artifact=identity();valid=head in artifact['version'];meta=dict(source=head,command=command,exit_code=code,duration_s=time.time()-start,artifact=artifact,artifact_identity_valid=valid,shared_build_lock='/data/cache/targets/squad-dev3-cargo.lock',cargo_target_dir=str(target),finished_at=datetime.datetime.now(datetime.timezone.utc).isoformat());(gate/'meta.json').write_text(json.dumps(meta,indent=2)+'\n')
 blocks=[];current=None
 for line in (gate/'command.log').read_text(errors='replace').splitlines():
  if re.match(r'^\s+Running (?:unittests|tests/)',line) or re.match(r'^\s*Doc-tests ',line):
   if current and 'result' in current:blocks.append(current)
   current=dict(target=line.strip())
  m=re.search(r'test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored;',line)
  if m and current is not None:current['result']=dict(passed=int(m[2]),failed=int(m[3]),ignored=int(m[4]))
 if current and 'result' in current:blocks.append(current)
 counts=dict(target_blocks=len(blocks),totals={k:sum(b['result'][k] for b in blocks) for k in ('passed','failed','ignored')},blocks=blocks);(gate/'counts.json').write_text(json.dumps(counts,indent=2)+'\n');print('STANDARD GATE END',code,counts['totals'],meta['duration_s'],flush=True)
 assert code==0 and valid and counts['totals']['failed']==0,(code,valid)
 # Extract only inventories; no test is retried, and no source is changed.
 for name,args in [('cargo',['cargo','metadata','--no-deps','--format-version','1']),('tests',['cargo','nextest','list','--workspace','--locked','--message-format','json']),('binaries',['cargo','nextest','list','--workspace','--locked','--message-format','json','--list-type','binaries-only'])]:
  with (tools/(name+'.json')).open('w') as stream,(out/(name+'-inventory.log')).open('w') as log:subprocess.run(args,env=env,stdout=stream,stderr=log,check=True)
  with gzip.open(out/(name+'-inventory.json.gz'),'wb') as archive:archive.write((tools/(name+'.json')).read_bytes())
 (tools/'build-revision').write_text(head+'\n')
listing=json.loads((tools/'tests.json').read_text());enabled=sum(not t['ignored'] for s in listing['rust-suites'].values() for t in s['testcases'].values());assert enabled==counts['totals']['passed'],(enabled,counts['totals']);runs=out/'loaded';runs.mkdir(exist_ok=True)
for ordinal,setting in enumerate([2,3,5],1):
 pinned();seed=14000+ordinal;config=tools/f'shuffle-{seed}.toml';subprocess.run([sys.executable,'scripts/flake-hunt/shuffle.py',str(tools/'tests.json'),'--binaries',str(tools/'binaries.json'),'--base','.config/nextest.toml','--output',str(config),'--seed',str(seed),'--serial-first','--manifest',str(runs/f'shuffle-{seed}.json')],env=env,check=True)
 print('LOADED CONFIRMATION',ordinal,'source',head,flush=True);code=subprocess.call([sys.executable,'scripts/flake-hunt/run.py','verification','--only',str(setting),'--results',str(runs),'--config-file',str(config)],env=env);old=f'verification-{setting:02}';new=f'confirmation-{ordinal:02}'
 for p in list(runs.glob(old+'.*')):p.rename(runs/(new+p.name[len(old):]))
 m=json.loads((runs/(new+'.meta.json')).read_text());rows=collections.Counter(r.get('event') for r in map(json.loads,gzip.open(runs/(new+'.jsonl.gz'),'rt')) if r.get('type')=='test');assert code==0 and m['complete_suite'] and m['head']==head and m['artifact_identity_valid'] and rows['ok']==enabled and not rows['failed'],(code,m,rows)
 subprocess.run([sys.executable,'scripts/flake-hunt/check-isolation.py',str(runs/(new+'.jsonl.gz')),'--inventory',str(out/'tests-inventory.json.gz'),'--serial-tests',str(root/'docs/reports/v1.0.0-flake-hunt/hard-limits/serialized-tests.json'),'--output',str(runs/(new+'.isolation.json'))],env=env,check=True)
 print('CONFIRMED',ordinal,dict(rows),m['duration_s'],flush=True)
(out/'complete.json').write_text(json.dumps(dict(source=head,enabled_tests=enabled,standard_gate_exit=0,loaded_complete_suites=3,zero_failures=True,finished_at=datetime.datetime.now(datetime.timezone.utc).isoformat()),indent=2)+'\n');print('QUALIFICATION COMPLETE; cleanup and final report remain.',flush=True)
