#!/usr/bin/python3
"""A shell MCP stdio client; prints the actual call, progress and structured result.
Use only after sourcing fixture-shell.sh. All responses come from the loopback fixture.
"""
import argparse, json, os, subprocess, textwrap
print("\033[?25l",end="",flush=True) # Hide only this shell client cursor during its report.
p=argparse.ArgumentParser(); p.add_argument('--rounds',type=int,default=2); p.add_argument('--read-report',action='store_true'); a=p.parse_args()
if a.read_report:
 from pathlib import Path
 lines=Path('job-queue-review.md').read_text().splitlines()
 start=next((i for i,line in enumerate(lines) if 'reasons this will fail' in line.lower()), next((i for i,line in enumerate(lines) if line.startswith('# ')),0))
 print('\033[3J\033[2J\033[H',end='')
 print('SAVED REPORT EXCERPT')
 # Actual title, first finding and first evidence; omit repeated member evidence.
 excerpt=lines[start:start+1]
 finding=next((i for i in range(start,len(lines)) if lines[i].startswith('### ')),None)
 if finding is not None:
  excerpt+=['',lines[finding]]
  evidence=next((line for line in lines[finding+1:] if line.startswith('- @')), '')
  if evidence: excerpt+=['',evidence]
 for line in excerpt: print(textwrap.fill(line,44) if line else '')
 print('\nSaved: job-queue-review.md',flush=True)
 raise SystemExit(0)
shown_rounds=set()
child=subprocess.Popen(['squad','--env-file','/dev/null','--data-dir',os.environ['REC_ROOT']+'/mcp','mcp'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True,bufsize=1)
def send(msg): child.stdin.write(json.dumps(msg)+'\n'); child.stdin.flush()
def call(i,method,params):
 send({'jsonrpc':'2.0','id':i,'method':method,'params':params})
 for line in child.stdout:
  msg=json.loads(line)
  if msg.get('method')=='notifications/progress':
   value=msg['params'].get('message','')
   with open('mcp-progress.jsonl','a') as transcript: transcript.write(json.dumps(msg)+'\n')
   # Show round/reply events; omit repetitive per-model deadline boilerplate.
   if value.startswith('each model'): continue
   # Keep actual stage-start wording on both the rehearsal and polish-f build.
   import re
   if value.startswith('Stage started:'):
    if not any(word in value.lower() for word in ['attack','revision']): continue
    stage=value.split('. Cancel with')[0]
   else:
    match=re.search(r'round\s+(\d+)',value,re.I)
    if not match or match.group(1)=='0': continue
    stage=match.group(1)
   if stage in shown_rounds or len(shown_rounds)>=3: continue
   shown_rounds.add(stage)
   value=value.split('. Cancel with')[0]
   print(textwrap.fill('progress: '+value,44,subsequent_indent='  '),flush=True)
  if msg.get('id')==i:
   if 'error' in msg: raise RuntimeError(msg['error'])
   return msg['result']
call(1,'initialize',{'protocolVersion':'2024-11-05','capabilities':{},'clientInfo':{'name':'shell-client','version':'1.0'}})
send({'jsonrpc':'2.0','method':'notifications/initialized'})
args={'subject':'Design a crash-safe job queue','members':['claude','gemini','openai'],'rounds':a.rounds}
request={'name':'squad_negative_nancy','arguments':args,'_meta':{'progressToken':'recording'}}
print('MCP stdio -> squad_negative_nancy',flush=True)
print(json.dumps(args,indent=2),flush=True)
result=call(2,'tools/call',request)
value=result.get('structuredContent',{})
if result.get('isError') or not value:
 print(json.dumps(result,indent=2),flush=True); raise SystemExit(1)
# Present the actual result in a fresh terminal viewport after streaming progress.
print('\033[3J\033[2J\033[H',end='',flush=True)
print('squad_negative_nancy · MCP stdio',flush=True)
print(f'Requested rounds: {a.rounds}',flush=True)
print('RESULT '+str(value.get('status')),flush=True)
print('Findings: '+str(len(value.get('findings',[]))),flush=True)
for line in textwrap.wrap('Plan: '+str(value.get('revised_plan','')),44): print(line,flush=True)
for finding in value.get('findings',[]):
 reason=finding.get('reason',finding)
 print(textwrap.fill('Finding: '+str(reason.get('title','')),44),flush=True)
 raised=finding.get('raised_by',[])
 if raised: print(textwrap.fill('  '+raised[0].get('evidence',''),44),flush=True)
report=value.get('report_path','')
if report:
 import shutil
 shutil.copyfile(report,'job-queue-review.md')
 print('Saved report copied to job-queue-review.md',flush=True)
child.stdin.close()
try: child.wait(timeout=3)
except subprocess.TimeoutExpired: child.terminate(); child.wait()
