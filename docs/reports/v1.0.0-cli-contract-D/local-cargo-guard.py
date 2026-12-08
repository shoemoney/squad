#!/usr/bin/env python3
import os,subprocess,time
while True:
 result=subprocess.run(['pgrep','-fl','actions-runner.*Runner.Worker|cargo-nextest|nextest'],capture_output=True,text=True)
 jobs=[line for line in result.stdout.splitlines() if any(value in line for value in ('actions-runner-squad','Runner.Worker','cargo-nextest','nextest'))]
 if not jobs:break
 print('CI priority: waiting before nested Cargo',flush=True)
 time.sleep(30)
if os.getpriority(os.PRIO_PROCESS,0)<15:os.setpriority(os.PRIO_PROCESS,0,15)
import sys
os.execv('/opt/homebrew/Cellar/rust/1.100.1/bin/cargo',['cargo']+sys.argv[1:])
