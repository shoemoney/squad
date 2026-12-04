import collections,datetime,gzip,hashlib,json,os,re,shutil,stat,subprocess,time
from pathlib import Path
root=Path.cwd();tools=Path.home()/'squad-targets/flakes-tools';folder=root/'docs/reports/v1.0.0-flake-hunt';out=folder/'hard-limits/session-switch-cancel';source='6dd43534a000692903c1b341dbb9f20c4d5c8e15';target=Path.home()/'squad-targets/flakes-63866e6baba8dcdc'
print('Awaiting complete source-pinned qualification',source,flush=True)
while not (out/'complete.json').exists():
 gate=out/'gate/meta.json'
 if gate.exists() and json.loads(gate.read_text())['exit_code']!=0:raise SystemExit('Gate failed; retain evidence and stop without retries or cleanup')
 result=subprocess.check_output(['systemctl','--user','show','squad-flakes-switch-qualify-receipt.service','-p','ActiveState','--value'],text=True).strip()
 if result not in ('active','activating','reloading'):raise SystemExit('Qualification did not complete; preserve artifacts for investigation')
 time.sleep(10)
while subprocess.check_output(['systemctl','--user','show','squad-flakes-switch-qualify-receipt.service','-p','ActiveState','--value'],text=True).strip() in ('active','activating','reloading'):
 time.sleep(0.1)
assert subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()==source
subprocess.run(['git','diff','--exit-code',source,'--','crates','Cargo.toml','Cargo.lock','.config','scripts','.github'],stdout=subprocess.DEVNULL,check=True)
complete=json.loads((out/'complete.json').read_text());assert complete['source']==source and complete['zero_failures'] and complete['loaded_complete_suites']==3
gate=json.loads((out/'gate/meta.json').read_text());counts=json.loads((out/'gate/counts.json').read_text());assert gate['exit_code']==0 and gate['source']==source and gate['artifact_identity_valid']
serial=json.loads((folder/'hard-limits/serialized-tests.json').read_text());runs=[]
for ordinal in range(1,4):
 name=f'confirmation-{ordinal:02}';base=out/'loaded'/name;m=json.loads(base.with_suffix('.meta.json').read_text());trace=json.loads(base.with_suffix('.isolation.json').read_text());assert m['exit_code']==0 and m['head']==source and m['artifact_identity_valid'] and m['stress'] and m['complete_suite'];assert trace['serial_tests_observed']==len(serial) and not trace['overlap_violations'] and not trace['unfinished_enabled_tests'] and not trace['unknown_inventory_tests'];rows=collections.Counter(r.get('event') for r in map(json.loads,gzip.open(base.with_suffix('.jsonl.gz'),'rt')) if r.get('type')=='test');assert rows['ok']==complete['enabled_tests'] and not rows['failed'];runs.append(dict(name=name,**{k:m[k] for k in ('duration_s','threads','timezone','midnight','slow_sync_ms')},passed=rows['ok'],failed=0))
active=[]
for proc in Path('/proc').iterdir():
 if not proc.name.isdigit():continue
 try:
  if os.readlink(proc/'exe').startswith(str(target)+'/'):active.append(proc.name)
 except OSError:pass
assert not active,active
# Update historical classification with explicit new evidence; preserve the audit
# distinctions and the retired test identity rather than fabricating equivalence.
p=folder/'flake-classification.json';classification=json.loads(p.read_text());inventory=json.load(gzip.open(out/'tests-inventory.json.gz','rt'));aliases={}
for identity,suite in inventory['rust-suites'].items():
 for name,case in suite['testcases'].items():
  labels={identity+'$'+name,identity.split('::',1)[0]+'::'+suite['binary-name']+'$'+name}
  for label in labels:aliases[label]=labels
for ordinal in range(1,4):
 evidence=f'hard-limits/session-switch-cancel/loaded/confirmation-{ordinal:02}';passed=set()
 for row in map(json.loads,gzip.open(out/'loaded'/f'confirmation-{ordinal:02}.jsonl.gz','rt')):
  if row.get('type')=='test' and row.get('event')=='ok':passed|=aliases.get(row['name'],{row['name']})
 for identity,item in classification['tests'].items():
  if identity in passed:
   if evidence not in item.setdefault('passed_runs',[]):item['passed_runs'].append(evidence)
   item['followup_qualified_source']=source
p.write_text(json.dumps(classification,indent=2)+'\n')
summary=dict(source=source,gate=gate,counts=counts['totals'],runs=runs,enabled_tests=complete['enabled_tests']);(out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
report=root/'docs/reports/v1.0.0-flake-hunt-session-switch.md';body=report.read_text();body=body.replace('Status: focused red/green checks and strict workspace Clippy passed; frozen-head standard gate and loaded confirmations are running.', 'Status: verified — the exact standard gate and three complete loaded confirmations pass on the implementation head.');body=body.replace('Final cleanup and the exact handoff head will be recorded after verification.', 'Owned build/tool/temp roots have been removed; the final handoff names the documentation receipt commit.');body+='\n## Completed qualification receipts\n\n';body+=f"Source `{source}`: exact standard gate exit 0, {counts['totals']['passed']:,} passed / 0 failed / {counts['totals']['ignored']} existing ignores, {gate['duration_s']:.3f}s. Formatting and warnings-denied workspace/all-target Clippy are included.\n\n| Loaded run | Threads | TZ | Midnight | Slow sync | Passed | Failed | Seconds |\n| --- | ---: | --- | --- | --- | ---: | ---: | ---: |\n"
for r in runs:body+=f"| {r['name']} | {r['threads']} | {r['timezone']} | {r['midnight']} | {r['slow_sync_ms']} ms | {r['passed']} | 0 | {r['duration_s']:.3f} |\n"
body+='\nEvery run observed all six named serial cases, zero overlap violations, no unknown inventory identities and no unfinished enabled tests. The original capacities, hard test caps and scheduling groups remain. [Summary and commands](v1.0.0-flake-hunt/hard-limits/session-switch-cancel/summary.json), [gate log](v1.0.0-flake-hunt/hard-limits/session-switch-cancel/gate/command.log), [cleanup receipt](v1.0.0-flake-hunt/hard-limits/session-switch-cancel/cleanup.json).\n';report.write_text(body.rstrip()+'\n')
main=root/'docs/reports/v1.0.0-flake-hunt.md';body=main.read_text();body=body.replace('historical flake qualification passed; session-switch qualification running', 'verified: session-switch standard gate and three loaded suites; workflow push handed to integrator');body=body.replace('The new [session-switch follow-up]', f'The follow-up at `{source}` passes the standard gate and three complete loaded suites ({complete["enabled_tests"]:,}/0 each). The [session-switch follow-up]');body=body.replace('fresh frozen-head qualification.', 'completed frozen-head qualification.');main.write_text(body)
p=folder/'hard-limits/production-review-scope.json';scope=json.loads(p.read_text());scope['scope']='Historical e74 qualification retained; current session-switch production follow-up separately pinned and verified below.';scope['followup']=dict(qualified_source=source,review_base='9595446453c9f5d0ec8642432bd869fedb32f69b',production_files=['crates/squad-cli/src/sessions.rs','crates/squad-tui/src/session_picker.rs','crates/squad-tui/src/room_adapter.rs'],room_lock_changed=False,menu_changed=False,gate_passed=counts['totals']['passed'],loaded_complete_suites=3,checks='red PTY first; raw-mode Esc/Ctrl+C withdrawal; final index wait destination release; shared absolute budget; opposed lock owners; exact standard gate; three loaded full suites');p.write_text(json.dumps(scope,indent=2)+'\n')
p=folder/'hard-limits/workflow-handoff.json';handoff=json.loads(p.read_text());handoff.update(prepared_at=datetime.datetime.now(datetime.timezone.utc).isoformat(),ci_followup_commit='41ae1c5',qualified_session_switch_head=source,remote_last_pushed_by_coordinator='9595446453c9f5d0ec8642432bd869fedb32f69b',state='awaiting integrator SSH fetch, review and workflow-capable push from dev1');p.write_text(json.dumps(handoff,indent=2)+'\n')
# Never touch the older cache: another worktree uses squad-targets/flakes.
owned=[target,root/'target',Path('/dev/shm/squad-flakes-matrix'),Path('/dev/shm/squad-flakes-realtime-63866e6baba8dcdc'),tools]
for path in owned:
 assert not path.is_symlink() and path.resolve()==path,path
 if path.exists():
  for directory,children,_ in os.walk(path,topdown=True,followlinks=False):
   os.chmod(directory,stat.S_IMODE(Path(directory).stat().st_mode)|0o700)
   for child in children:
    p=Path(directory)/child
    if not p.is_symlink():os.chmod(p,stat.S_IMODE(p.stat().st_mode)|0o700)
  shutil.rmtree(path)
# The isolated root self-test may have produced this exact owned bytecode file
# before bytecode writes were disabled. Remove only that fixture import cache.
import importlib.util
cache=Path(importlib.util.cache_from_source(str(root/'scripts/ci-scratch-owner.py')))
if cache.exists():
 try:cache.unlink()
 except PermissionError:subprocess.run(['sudo','-n','rm','--',str(cache)],check=True)
try:cache.parent.rmdir()
except OSError:pass
cleanup=dict(qualified_source=source,completed_at=datetime.datetime.now(datetime.timezone.utc).isoformat(),owned_paths_removed={str(p):not p.exists() for p in owned},application_services_stopped=False,other_workers_stopped=False,shared_target_preserved=str(Path.home()/'squad-targets/flakes'),shared_build_lock_left_available=True);assert all(cleanup['owned_paths_removed'].values());(out/'cleanup.json').write_text(json.dumps(cleanup,indent=2)+'\n')
subprocess.run(['git','diff','--check'],check=True)
subprocess.run(['git','add','--','docs/reports/v1.0.0-flake-hunt.md','docs/reports/v1.0.0-flake-hunt-production.md','docs/reports/v1.0.0-flake-hunt-session-switch.md',str(folder)],check=True)
names=subprocess.check_output(['git','diff','--cached','--name-only'],text=True).splitlines();assert names and all(n.startswith('docs/reports/') and '/fixtures/' not in n and '/.env' not in n for n in names),names
subprocess.run(['git','commit','-m','docs(test): 📋 record cancellable-switch review and qualification'],check=True);assert not subprocess.check_output(['git','status','--porcelain'],text=True).strip();head=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip();print('needs workflow push test/v1.0.0-flake-hunt',head,str(root),flush=True);print('VERIFIED: exact gate plus three loaded complete suites; clean worktree; owned artifacts removed.',flush=True)
