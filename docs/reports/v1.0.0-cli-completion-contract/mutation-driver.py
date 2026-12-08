import hashlib,json,os,subprocess,sys
from pathlib import Path
root=Path.cwd();target=Path.home()/'squad-build/cli-contract';out=Path('/tmp/squad-w1-mutations');out.mkdir(exist_ok=True)
sources={name:root/'crates/squad-cli/src'/name for name in ('args.rs','main.rs')}
original={name:path.read_bytes() for name,path in sources.items()}
for name,path in sources.items():assert subprocess.check_output(['git','show','HEAD:'+str(path.relative_to(root))])==original[name]
journal=target/'w1-source-backups';journal.mkdir(exist_ok=True)
for name,body in original.items():(journal/name).write_bytes(body)
env={k:os.environ[k] for k in ('PATH','HOME','CARGO_HOME','RUSTUP_HOME','TMPDIR','LANG','SDKROOT','DEVELOPER_DIR') if k in os.environ}
env.update(CARGO_TARGET_DIR=str(target),CARGO_BUILD_JOBS='4',SOURCE_DATE_EPOCH='1796370000')
summary=dict(sourceCommit=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip(),originalSha256={n:hashlib.sha256(b).hexdigest() for n,b in original.items()},mutations=[])
def restore():
 for name,body in original.items():sources[name].write_bytes(body)
def build(name):
 with (out/(name+'-build.log')).open('w') as log:
  subprocess.run(['/tmp/squad-d-cargo-guard','--config','env.CARGO.value="/tmp/squad-d-cargo-guard"','--config','env.CARGO.force=true','build','-p','squad-cli','--bin','squad','--offline','--locked'],env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
def run_case(name):
 report=out/(name+'.json')
 with (out/(name+'-suite.log')).open('w') as log:
  result=subprocess.run(['nice','-n','15',sys.executable,'scripts/e2e/suite.py',str(target/'debug/squad'),'--case','completions','--output',str(report)],env=env,stdout=log,stderr=subprocess.STDOUT)
 data=json.loads(report.read_text());assert data['runValid'] and data['identityValid'] and not data['identityError']
 return result.returncode,data
try:
 for missing in ('bash','zsh','fish','powershell','elvish'):
  restore()
  remaining=[s for s in ('bash','zsh','fish','powershell','elvish') if s!=missing]
  args=original['args.rs'].decode();needle='#[arg(value_enum)]\n        shell: clap_complete::Shell,';assert args.count(needle)==1
  args=args.replace(needle,'#[arg(value_parser = '+json.dumps(remaining)+')]\n        shell: String,')
  main=original['main.rs'].decode();needle='clap_complete::generate(*shell,';assert main.count(needle)==1
  main=main.replace(needle,'clap_complete::generate(<clap_complete::Shell as clap::ValueEnum>::from_str(shell, false).unwrap(),')
  sources['args.rs'].write_text(args);sources['main.rs'].write_text(main)
  print('Building removed-'+missing,flush=True);build(missing)
  generation=subprocess.run(['nice','-n','15',str(target/'debug/squad'),'completions',missing],env=env,cwd=out,capture_output=True,text=True)
  assert generation.returncode==2 and not generation.stdout,(missing,generation)
  code,data=run_case(missing);test=data['tests']['completions']
  killed=code==1 and test['status']=='FAIL' and 'promised completion shells changed' in str(test)
  item=dict(removed=missing,allowed=remaining,missingGeneration=dict(exit=generation.returncode,stdout=generation.stdout,stderr=generation.stderr),returncode=code,killed=killed,runValid=data['runValid'],mutantSha256={n:hashlib.sha256(p.read_bytes()).hexdigest() for n,p in sources.items()},report=missing+'.json',failure=test.get('error'),traceback=test.get('traceback'))
  summary['mutations'].append(item);(out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
  assert killed,item
  print('removed-'+missing+': KILLED',flush=True)
finally:
 restore();summary['sourceRestored']=all(p.read_bytes()==original[n] for n,p in sources.items())
 print('Restored exact source; rebuilding healthy binary',flush=True);build('restored')
 (out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
 for p in journal.iterdir():p.unlink()
 journal.rmdir()
code,data=run_case('restored');assert code==0 and data['tests']['completions']['status']=='PASS'
summary['healthyRestoredCase']='PASS';(out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
