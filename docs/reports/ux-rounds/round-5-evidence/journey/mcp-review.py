#!/usr/bin/env python3
"""Offline MCP stdio client; no SDK and no external services."""
import subprocess,json,pathlib,time
s=json.loads(pathlib.Path('/tmp/squad-journey-state.json').read_text());root=pathlib.Path(s['root']);ev=pathlib.Path(__file__).parent;repo=ev.resolve().parents[4]
p=subprocess.Popen([str(repo/'target/debug/squad'),'--env-file','/dev/null','--data-dir',str(root/'data'),'-r',s['original'],'mcp'],env=s['env'],cwd=root/'home',stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=(ev/'mcp-stderr.txt').open('w'),text=True,bufsize=1)
f=(ev/'mcp-transcript.jsonl').open('w');seq=0
def call(method,params):
 global seq
 seq+=1;q=dict(jsonrpc='2.0',id=seq,method=method,params=params);f.write(json.dumps({'request':q})+'\n');f.flush();p.stdin.write(json.dumps(q)+'\n');p.stdin.flush()
 while True:
  line=p.stdout.readline()
  if not line:raise RuntimeError('server exited')
  r=json.loads(line);f.write(json.dumps({'response':r})+'\n');f.flush()
  if r.get('id')==seq:return r
call('initialize',{'protocolVersion':'2024-11-05','capabilities':{},'clientInfo':{'name':'offline-journey-review','version':'1'}})
p.stdin.write(json.dumps({'jsonrpc':'2.0','method':'notifications/initialized'})+'\n');p.stdin.flush()
call('tools/list',{})
def tool(name,args):
 r=call('tools/call',{'name':name,'arguments':args});z=r.get('result',{});return z.get('structuredContent') or json.loads(z['content'][0]['text'])
print('roster',tool('squad_roster',{}))
start=tool('squad_tournament_start',{'prompt':'Propose a service','participants':['member0','member1','member2','member3']});print('start',start)
id=start['runId']
for _ in range(30):
 status=tool('squad_contest_status',{'run_id':id});print('status',status.get('status'))
 if status.get('status') in ['complete','cancelled','expired','failed']:break
 time.sleep(.5)
print('result',tool('squad_contest_result',{'run_id':id}))
tool('squad_contests_list',{})
p.stdin.close();p.wait(timeout=10)
