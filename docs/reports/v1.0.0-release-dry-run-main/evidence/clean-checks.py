#!/usr/bin/env python3
import hashlib,json,os,shlex,subprocess,tempfile
from pathlib import Path
out=Path('/evidence'); rows=[]
baseenv=dict(HOME=str(Path.home()),PATH=str(Path.home()/'.local/bin')+':/usr/bin:/bin:/usr/sbin:/sbin',TERM='dumb',SHELL='/bin/bash',SQUAD_PING='off',SQUAD_CATALOG='off')
os.chdir(Path.home())
def run(name,argv,env=None):
 p=subprocess.run(argv,env=env or baseenv,input='',text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=120)
 (out/(name+'.txt')).write_text('$ '+shlex.join(argv)+'\nSTDOUT:\n'+p.stdout+'\nSTDERR:\n'+p.stderr+'\nEXIT='+str(p.returncode)+'\n')
 rows.append(dict(check=name,exit=p.returncode,pass_=p.returncode==0))
 print(name,'exit=',p.returncode,flush=True)
 return p
try:
 env=dict(baseenv,SQUAD_BASE_URL='http://127.0.0.1:8765')
 installed=run('install',['/bin/bash','/artifacts/install.sh','--version','v1.0.0'],env)
 if installed.returncode:raise RuntimeError('installer failed')
 binary=Path.home()/'.local/bin/squad'
 version=run('version',[str(binary),'--version']);assert version.stdout.startswith('squad 1.0.0 ')
 run('help',[str(binary),'--help'])
 launch=run('term-dumb-launch',[str(binary),'--env-file','/dev/null','--no-ping','--no-catalog-update'])
 rows[-1]['pass_']=launch.returncode==0 and '\x1b[' not in launch.stdout and 'send' in launch.stdout
 fixture=subprocess.Popen(['/tooling/mock_openrouter','--scenario','happy','--delay-ms','0'],env=baseenv,cwd=Path.home(),text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
 try:
  fixture_env=dict(baseenv)
  for line in fixture.stdout:
   # Values are synthetic fixture configuration, never inherited real credentials.
   parts=shlex.split(line.removeprefix('export ').strip())
   if parts:
    key,value=parts[0].split('=',1);fixture_env[key]=value
    if key=='SQUAD_DEBATE_CONFIRM_USD':break
  assert fixture_env.get('OPENROUTER_BASE_URL','').startswith('http://127.0.0.1:')
  sent=run('offline-fixture-send',[str(binary),'--env-file','/dev/null','--data-dir',str(Path.home()/'fixture-data'),'--no-ping','--no-catalog-update','send','@all hello','--json'],fixture_env)
  rows[-1]['loopback_only']=True
  rows[-1]['pass_']=sent.returncode==0 and bool(sent.stdout.strip())
 finally:
  fixture.terminate();fixture.wait(timeout=10)
 # Preserve a hash proving checks used the archive's installed bytes.
 (out/'installed-sha256.txt').write_text(hashlib.sha256(binary.read_bytes()).hexdigest()+'\n')
except Exception as e:
 rows.append(dict(check='harness',pass_=False,error=str(e)));print(type(e).__name__,str(e),flush=True)
finally:
 run('uninstall',['/bin/bash','/artifacts/install.sh','--uninstall'])
 (out/'home-residue-names.json').write_text(json.dumps(sorted(str(p.relative_to(Path.home())) for p in Path.home().rglob('*')),indent=2)+'\n')
 (out/'checks.json').write_text(json.dumps(rows,indent=2)+'\n')
raise SystemExit(0 if all(r['pass_'] for r in rows) else 1)
