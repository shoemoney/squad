#!/usr/bin/python3
"""Small stdio conformance client; displays only actual server responses."""
import json,os,subprocess,sys
p=subprocess.Popen([os.environ['REC_BINARY'],'--env-file','/dev/null','--data-dir',os.environ['REC_ROOT']+'/mcp','mcp'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True)
def write(obj): p.stdin.write(json.dumps(obj)+'\n');p.stdin.flush()
def call(i,method,params):
 write(dict(jsonrpc='2.0',id=i,method=method,params=params))
 while True:
  response=json.loads(p.stdout.readline())
  if response.get('id')==i: break
 assert 'error' not in response,response
 return response['result']
try:
 init=call(1,'initialize',dict(protocolVersion='2025-11-25',capabilities={},clientInfo=dict(name='release-conformance',version='1')))
 print('PASS initialize:',init['serverInfo'],flush=True)
 write(dict(jsonrpc='2.0',method='notifications/initialized'))
 tools=call(2,'tools/list',{}); print('PASS tools/list:',len(tools['tools']),'tools',flush=True)
 assert any(t['name']=='squad_roster' for t in tools['tools'])
 roster=call(3,'tools/call',dict(name='squad_roster',arguments={}))
 assert not roster.get('isError'),roster
 print('PASS tools/call squad_roster',flush=True)
 data=roster.get('structuredContent')
 if data is None: data=json.loads(roster['content'][0]['text'])
 print('Server roster response:',flush=True)
 for member in data.get('participants',[]):
  print(' ',member.get('nick',member.get('name','member')),member.get('model',''),flush=True)
 print('Judge:',data.get('judge',data.get('judgeModel','configured')),flush=True)
 print('PASS: protocol handshake, tool discovery and roster response',flush=True)
finally:
 p.terminate();p.wait()
