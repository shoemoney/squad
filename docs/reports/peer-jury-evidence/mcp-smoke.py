import subprocess,json,os,shlex,tempfile,time,pathlib,sqlite3
repo=pathlib.Path.cwd(); proof=pathlib.Path('/tmp/squad-peer-proof')
provider=subprocess.Popen([str(repo/'target/debug/examples/mock_openrouter'),'--scenario','peer-jury'],stdout=subprocess.PIPE,text=True)
env={'PATH':os.environ['PATH'],'HOME':tempfile.mkdtemp(prefix='squad-peer-mcp-home-')}
while True:
 line=provider.stdout.readline().strip()
 if not line: raise RuntimeError('fixture did not start')
 key,value=line.removeprefix('export ').split('=',1);env[key]=shlex.split(value)[0]
 if key=='SQUAD_DEBATE_CONFIRM_USD':break
env['SQUAD_DEBATE_CONFIRM_USD']='100';env['SQUAD_DAILY_MAX_USD']='1000'
proc=None
seq=0; transcript=[]
def rpc(method,params):
 global seq
 seq+=1;q={'jsonrpc':'2.0','id':seq,'method':method,'params':params};transcript.append(q);proc.stdin.write(json.dumps(q)+'\n');proc.stdin.flush()
 while True:
  line=proc.stdout.readline()
  if not line:raise RuntimeError('MCP closed')
  r=json.loads(line);transcript.append(r)
  if r.get('id')==seq:
   if 'error'in r:raise RuntimeError(r)
   return r['result']
def tool(name,args):
 r=rpc('tools/call',{'name':name,'arguments':args})
 if r.get('isError'):raise RuntimeError(r)
 return r['structuredContent']
try:
 for jury in ['peers','judge']:
  room=tempfile.mkdtemp(prefix='squad-peer-mcp-data-')
  env['HOME']=tempfile.mkdtemp(prefix='squad-peer-mcp-home-')
  proc=subprocess.Popen([str(repo/'target/debug/squad'),'--env-file','/dev/null','--data-dir',room,'mcp'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=open(proof/(jury+'-mcp.stderr'),'w'),text=True,env=env,cwd=env['HOME'])
  rpc('initialize',{'protocolVersion':'2025-11-25','capabilities':{},'clientInfo':{'name':'peer-smoke','version':'1'}})
  proc.stdin.write(json.dumps({'jsonrpc':'2.0','method':'notifications/initialized'})+'\n');proc.stdin.flush()
  start=tool('squad_tournament_start',{'prompt':'Design a useful CLI','participants':['member0','member1','member2','member3'],'jury':jury})
  (proof/(jury+'-start.json')).write_text(json.dumps(start,indent=2))
  args={'run_id':start['runId']};deadline=time.monotonic()+180
  while True:
   status=tool('squad_contest_status',args)
   if status['status'] not in ['running','pending_confirmation']:break
   if time.monotonic()>deadline:raise RuntimeError(status)
   time.sleep(.15)
  result=tool('squad_contest_result',args)
  (proof/(jury+'-result.json')).write_text(json.dumps(result,indent=2))
  (proof/(jury+'-export.md')).write_text(result['markdown'])
  print(jury,json.dumps({'start':start,'status':status,'champion':result.get('champion')}),flush=True)
  proc.stdin.close();proc.wait(timeout=10);proc=None
  if jury=='peers':
   sent=subprocess.run([str(repo/'target/debug/squad'),'--env-file','/dev/null','--data-dir',room,'send','@member0 @member1 @member2 @member3 $tournament Design a useful CLI @peers','--json'],env=env,cwd=env['HOME'],capture_output=True,text=True,timeout=90)
   (proof/'send.jsonl').write_text(sent.stdout)
   (proof/'send.stderr').write_text(sent.stderr)
   assert sent.returncode==1,(sent.returncode,sent.stderr) # intentional failed voter is reported by send
   assert 'PROVIDER_ERROR' in sent.stdout
   assert 'tournament.champion' in sent.stdout

 env['SQUAD_DEBATE_CONFIRM_USD']='0'
 room=tempfile.mkdtemp(prefix='squad-peer-cancel-data-')
 env['HOME']=tempfile.mkdtemp(prefix='squad-peer-cancel-home-')
 proc=subprocess.Popen([str(repo/'target/debug/squad'),'--env-file','/dev/null','--data-dir',room,'mcp'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=open(proof/'cancel.stderr','w'),text=True,env=env,cwd=env['HOME'])
 rpc('initialize',{'protocolVersion':'2025-11-25','capabilities':{},'clientInfo':{'name':'peer-cancel-smoke','version':'1'}})
 proc.stdin.write(json.dumps({'jsonrpc':'2.0','method':'notifications/initialized'})+'\n');proc.stdin.flush()
 plans=[]
 for count in [3,4]:
  start=tool('squad_tournament_start',{'prompt':'Design a useful CLI','participants':['member'+str(i) for i in range(count)],'jury':'peers'})
  assert start['status']=='pending_confirmation'
  assert start['votingCalls']==count*(count-1)
  cancelled=tool('squad_contest_cancel',{'run_id':start['runId']})
  assert cancelled['status']=='cancelled'
  assert cancelled['usage']['calls']==0
  plans.append(start)
 assert plans[1]['estimatedUsd']>plans[0]['estimatedUsd']
 assert plans[1]['reservedUsd']>plans[0]['reservedUsd']
 proc.stdin.close();proc.wait(timeout=10);proc=None
 db=sqlite3.connect(next(pathlib.Path(room).glob('sessions/*/squad.db')))
 assert db.execute('SELECT COUNT(*) FROM attempts').fetchone()[0]==0
 assert db.execute('SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily').fetchone()[0]==0
 (proof/'peer-cancel.json').write_text(json.dumps({'plans':plans,'attempts':0,'reservedMicros':0},indent=2))
finally:
 (proof/'mcp-transcript.json').write_text(json.dumps(transcript,indent=2))
 if proc is not None: proc.stdin.close();proc.wait(timeout=10)
 provider.terminate();provider.wait(timeout=10)
