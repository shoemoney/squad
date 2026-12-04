import json,os,subprocess,tempfile
from pathlib import Path
out=Path('/evidence');out.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='squad-alpine-refusal-') as directory:
 home=Path(directory);os.chown(home,1000,1000)
 def stranger():os.setgroups([]);os.setgid(1000);os.setuid(1000)
 cmd=['/bin/bash','/repo/install.sh','--version','v1.0.0','--dir',str(home/'bin')]
 p=subprocess.run(cmd,env=dict(HOME=str(home),PATH='/usr/bin:/bin',SQUAD_BASE_URL='http://127.0.0.1:9'),cwd=home,preexec_fn=stranger,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
 state=not(home/'bin').exists();choices='A —' in p.stdout and 'B —' in p.stdout and p.stdout.count('(recommended)')==1
 result=dict(case='F5-real-Alpine-musl',exit=p.returncode,expected_exit=1,state_ok=state,choices_ok=choices,output=p.stdout)
 result['pass']=p.returncode==1 and state and choices and 'musl' in p.stdout and 'no verified' in p.stdout.lower() and './setup.sh' not in p.stdout
 (out/'F5-real-Alpine-musl.json').write_text(json.dumps(result,indent=2)+'\n')
 print(p.stdout);print(json.dumps({k:v for k,v in result.items() if k!='output'},sort_keys=True));assert result['pass']
