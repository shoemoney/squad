import json
import os
import subprocess

print('DEMO: mock OpenRouter; no model call or paid start')
print('$ squad mcp --allow-cli')
p = subprocess.Popen(['squad', 'mcp', '--allow-cli'], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, env={**os.environ, 'SQUAD_CONFIRM_USD':'50'})
def call(i, method, params):
    p.stdin.write(json.dumps({'jsonrpc':'2.0','id':i,'method':method,'params':params})+'\n'); p.stdin.flush()
    while True:
        r=json.loads(p.stdout.readline())
        if r.get('id')==i:
            if 'error' in r: raise RuntimeError(r['error']['message'])
            return r['result']
try:
    call(1,'initialize',{'protocolVersion':'2024-11-05','capabilities':{},'clientInfo':{'name':'demo','version':'1'}})
    p.stdin.write(json.dumps({'jsonrpc':'2.0','method':'notifications/initialized'})+'\n');p.stdin.flush()
    tools=call(2,'tools/list',{})['tools']
    print('\ntools/list — '+str(len(tools))+' tools:')
    for t in tools: print('  '+t['name'])
    print('\nsquad_quote → squad_plan_idea (blow_it_up: false)')
    result=call(3,'tools/call',{'name':'squad_quote','arguments':{'tool':'squad_plan_idea','args':{'idea':'A tiny offline habit tracker','blow_it_up':False,'use_cli_seats':True,'max_usd':50}}})
    raw=json.loads(next(c['text'] for c in result['content'] if c['type']=='text'))
    # Project only documented quote fields. Never print receipt or session identifiers.
    for k in ('worstCaseUsd','typicalUsd','cliSeats','blockers','wouldStart'):
        if k in raw: print(k+': '+json.dumps(raw[k]))
    print('\nNo run started. Next: inspect quote (recommended), change args, or quit.')
finally:
    p.terminate();p.wait(timeout=5)
