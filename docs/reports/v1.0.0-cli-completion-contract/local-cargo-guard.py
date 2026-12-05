#!/usr/bin/env python3
import os,subprocess,time,sys,json
while True:
 result=subprocess.run(['pgrep','-fl','actions-runner.*Runner.Worker|cargo-nextest|nextest'],capture_output=True,text=True)
 jobs=[]
 for line in result.stdout.splitlines():
  pid=line.split(None,1)[0]
  if not pid.isdigit():continue
  process=subprocess.run(['ps','-p',pid,'-o','comm='],capture_output=True,text=True).stdout.strip()
  name=process.rsplit('/',1)[-1]
  if (name=='Runner.Worker' and 'actions-runner-squad' in process) or name in ('cargo-nextest','nextest'):
   jobs.append(line)
 if not jobs:break
 print('CI priority: waiting before Cargo',file=sys.stderr,flush=True)
 time.sleep(30)
if os.getpriority(os.PRIO_PROCESS,0)<15:os.setpriority(os.PRIO_PROCESS,0,15)
os.environ.setdefault('CARGO_NET_OFFLINE','true')
with open('/tmp/squad-w1-cargo-invocations.jsonl','a') as log:
 log.write(json.dumps(dict(time=time.time(),pid=os.getpid(),parent=os.getppid(),args=sys.argv[1:],nice=os.getpriority(os.PRIO_PROCESS,0),ciChecked=True))+'\n')
os.execv('/opt/homebrew/Cellar/rust/1.100.1/bin/cargo',['cargo','--config','env.CARGO.value="/tmp/squad-d-cargo-guard"','--config','env.CARGO.force=true']+sys.argv[1:])
