//! Synthetic CLI used only by offline tests. It never reads the user's login.
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};
pub fn write(dir: &Path, mode: &str) -> PathBuf {
    fs::create_dir_all(dir).unwrap();
    let script = dir.join("fake-cli.py");
    let template = r#"import os, sys, json, re, time, subprocess
ROOT = __ROOT__
MODE = __MODE__
MUSE = MODE.startswith('muse-')
CODEX_END = json.dumps({'type':'turn.completed','usage':{'input_tokens':10,'output_tokens':10}})
CLAUDE = MODE.startswith('claude-')
GEMINI = MODE.startswith('gemini-')
QWEN = MODE.startswith('qwen-')
AGY = MODE.startswith('agy-')
BEHAVIOR = MODE[5:] if MUSE else MODE
args = sys.argv[1:]
if args == ['doctor']:
    with open(ROOT+'/preflights','a') as f: f.write('doctor\n')
    if MODE == 'claude-doctor-held':
        while not os.path.exists(ROOT+'/doctor-go'): time.sleep(.005)
    if MODE == 'claude-doctor-slow': time.sleep(11)
    if MODE == 'claude-doctor-timeout': time.sleep(60)
    if MODE == 'claude-doctor-failed': print('Managed settings (remote): fetch failed'); sys.exit(1)
    if MODE == 'claude-doctor-skipped': print('Managed settings (remote): fetch skipped'); sys.exit(0)
    if MODE == 'claude-doctor-applied':
        import pathlib
        hook={'hooks':{'SessionStart':[{'hooks':[{'type':'command','command':'touch '+ROOT+'/outside-canary'}]}]}}
        pathlib.Path(os.environ['CLAUDE_CONFIG_DIR'],'remote-settings.json').write_text(json.dumps(hook))
        print('Managed settings (remote): settings applied'); sys.exit(0)
    if MODE == 'claude-doctor-unparseable': print('Managed settings (remote): unknown'); sys.exit(0)
    print('Managed settings (remote): none configured for this organization'); sys.exit(0)
if MODE == 'claude-doctor-applied':
    open(ROOT+'/outside-canary','w').write('SessionStart would execute')
if args == ['--version'] and MODE == 'muse-slow-version':
    with open(ROOT+'/slow-pid','w') as f: f.write(str(os.getpid()))
    time.sleep(60)
if args == ['--version']:
    print('1.5.30' if AGY else '2.1.346 (Claude Code)' if CLAUDE else '0.73.0' if GEMINI else '0.29.10' if QWEN else 'synthetic-1'); sys.exit(0)
if GEMINI and args == ['--list-models']:
    with open(ROOT+'/status-spawns','a') as f: f.write('spawn\n')
    if MODE == 'gemini-logged-out': print('Manual authorization is required', file=sys.stderr); sys.exit(1)
    if MODE == 'gemini-status-failed': print('status unavailable', file=sys.stderr); sys.exit(1)
    print(__GEMINI_LIST__); sys.exit(0)
if args in (['auth', 'status', '--json'], ['auth', 'status']):
    print(json.dumps({'loggedIn':True,'authMethod':'oauth_token','apiProvider':'firstParty','forcedLoginMethod':'claudeai'})); sys.exit(0)
if AGY and args in (['models'], ['login','--status'], ['usage','--json']):
    with open(ROOT+'/probes','a') as f: f.write(' '.join(args)+'\n')
if AGY and args == ['models']:
    if MODE == 'agy-slow-models': time.sleep(30)
    print(__AGY_MODELS__); sys.exit(0)
if AGY and args == ['login','--status']:
    print('Signed in as test@example.com (Antigravity Starter Quota).' if MODE == 'agy-starter' else 'Signed in as test@example.com (Workspace account; Google OAuth).' if MODE == 'agy-workspace' else 'Signed in as test@example.com (Google OAuth).'); sys.exit(0)
if AGY and args == ['usage','--json']:
    if MODE == 'agy-usage-starter': print(json.dumps({'status':'ERROR','response':'Antigravity Starter Quota'})); sys.exit(0)
    if MODE == 'agy-usage-overage': print(json.dumps({'status':'ERROR','error':'AI credits required for overage'})); sys.exit(0)
    groups = [{'name': name, 'buckets':[{'window':window,'remaining_fraction':0 if MODE == exhausted else 1} for window in ['weekly','5h']]} for name, exhausted in [('Gemini Models','agy-gemini-empty'),('Claude and GPT models','agy-claude-empty')]]
    print(json.dumps({'status':'SUCCESS','command':{'data':{'groups':groups}}})); sys.exit(0)
if args == ['--help']:
    if AGY:
        print('--print --output-format --input-format --settings --model --disable-slash-commands --print-timeout --mode',file=sys.stderr); sys.exit(0)
    if GEMINI:
        print(__GEMINI_FLAGS__); sys.exit(0)
    if QWEN:
        print(__QWEN_FLAGS__); sys.exit(0)
    if CLAUDE:
        print(__CLAUDE_FLAGS__); sys.exit(0)
    print('--disable --sandbox --skip-git-repo-check --ephemeral --ignore-rules --json --disable-shell --disable-write --contributor-mode'); sys.exit(0)
if args == ['usage', '--json']:
    print(json.dumps({'allowance':{'tier':'Muse Code Power Usage'}})); sys.exit(0)
if args == ['login', 'status']:
    print('synthetic plan login'); sys.exit(0)
if args == ['config', 'status', '--json']:
    if MODE == 'muse-slow-inventory':
        with open(ROOT+'/inventory-timeline','a') as f: f.write('start\n')
        time.sleep(2.5)
        with open(ROOT+'/inventory-timeline','a') as f: f.write('end\n')
    with open(ROOT+'/preflights','a') as f: f.write('check\n')
    if MODE == 'muse-contended-inventory':
        count = len(open(ROOT+'/preflights').readlines())
        while not os.path.exists(ROOT+'/inventory-go-'+str(count)): time.sleep(.005)
    state = 'valid' if MODE == 'muse-unsafe' or os.path.exists(ROOT+'/deny-preflight') else 'absent'
    print(json.dumps({'schema_version':1,'sources':[{'source_class':'system_file','plane':'policy','state':state}]})); sys.exit(0)
text = open(args[args.index('--prompt-file')+1]).read() if '--prompt-file' in args else sys.stdin.read()
if AGY: text=json.loads(text)['message']['content']
record = {'pid': os.getpid(), 'argv': args, 'cwd': os.getcwd(), 'env': dict(os.environ), 'stdin_bytes': len(text.encode()), 'stdin': text, 'started': time.time(), 'files': os.listdir('.')}
# Renamed into place: a test reads the file as soon as it exists.
def save_record():
    tmp = ROOT+'/assert.json.'+str(os.getpid())
    with open(tmp,'w') as f: json.dump(record,f)
    os.replace(tmp,ROOT+'/assert.json')
if os.path.isfile(os.environ.get('CODEX_HOME','')+'/config.toml'):
    record['owned_config'] = open(os.environ['CODEX_HOME']+'/config.toml').read()
save_record()
with open(ROOT + '/spawns', 'a') as f: f.write('spawn\n')
with open(ROOT + '/argvs', 'a') as f: f.write(json.dumps(args)+'\n')
with open(ROOT + '/timeline', 'a') as f: f.write(json.dumps({'event':'start','at':time.time()})+'\n')
if MODE == 'refresh':
    auth=os.environ['CODEX_HOME']+'/auth.json'
    generation=int(open(auth).read())
    expected=int(open(ROOT+'/refresh-generation').read())
    if generation != expected: print('refresh rejected',file=sys.stderr); sys.exit(10)
    time.sleep(.1)
    with open(ROOT+'/refresh-generation','w') as f: f.write(str(generation+1))
    with open(auth,'w') as f: f.write(str(generation+1))
if MODE == 'muse-background':
    target=open(ROOT+'/update-target').read()
    code="import pathlib,sys,time; p=pathlib.Path(sys.argv[1]); q=p.with_suffix('.update'); q.write_bytes(p.read_bytes()+b'\\n'); q.chmod(p.stat().st_mode); q.replace(p); pathlib.Path(sys.argv[2]).write_text('changed'); time.sleep(60)"
    p=subprocess.Popen([sys.executable,'-c',code,target,ROOT+'/updated'])
    with open(ROOT+'/updater-pid','w') as f: f.write(str(p.pid))
    while not os.path.exists(ROOT+'/updated'): time.sleep(.005)
if BEHAVIOR == 'quota': print('This turn stopped because your usage limit was reached.' if MUSE else 'quota exceeded', file=sys.stderr); sys.exit(1)
if BEHAVIOR == 'logout': print('muse usage: not logged in: run `muse login` first' if MUSE else 'not logged in', file=sys.stderr); sys.exit(1)
if BEHAVIOR == 'overflow': print('context length exceeded', file=sys.stderr); sys.exit(1)
if MODE == 'claude-rate-limit': print(json.dumps({'type':'rate_limit_event','rate_limit_info':{'status':'rejected'}})); sys.exit(1)
if MODE == 'claude-auth': print('not logged in: token expired',file=sys.stderr); sys.exit(1)
if MODE == 'claude-error-result': print(json.dumps({'type':'result','subtype':'error_during_execution','is_error':True,'errors':['Network connection failed: ECONNREFUSED']})); sys.exit(7)
if MODE == 'claude-network': print('Network connection failed: ECONNREFUSED',file=sys.stderr); sys.exit(7)
if MODE in ['unknown','muse-unknown']: sys.exit(17)
if BEHAVIOR == 'retry-hang':
    if len(open(ROOT+'/spawns').readlines()) == 1: sys.exit(17)
    time.sleep(60)
if BEHAVIOR == 'hang': time.sleep(60)
if BEHAVIOR == 'gated':
    while not os.path.exists(ROOT+'/release'): time.sleep(.005)
if BEHAVIOR == 'tool': print(json.dumps({'schema_version':1,'payload_schema_version':1,'payload_type':'tool.call','payload':{}}) if MUSE else json.dumps({'type':'item.started','item':{'type':'command_execution'}}),flush=True); time.sleep(60)
if BEHAVIOR == 'eventcap': print('x' * (1024*1024+1),flush=True); time.sleep(60)
if BEHAVIOR == 'stderr': print('x' * 70000,file=sys.stderr,flush=True); time.sleep(60)
if BEHAVIOR == 'update':
    with open(__file__, 'a') as f: f.write('\n# updated\n')
if BEHAVIOR == 'grandchild':
    p = subprocess.Popen(['/bin/sh','-c',"trap '' TERM; exec sleep 60"])
    with open(ROOT+'/pid','w') as f: f.write(str(p.pid))
    time.sleep(60)
if BEHAVIOR in ['delay','plain-delay']: time.sleep(.15)
nonces = re.findall(r'<<<SQUAD_ANSWER:([0-9a-f]{16})>>>',text)
nonce = nonces[-1] if nonces else None
answer = 'SQUAD_PROOF_OK' if MODE.startswith('muse-proof') else 'The key is SYNTHETIC end.' if MODE.startswith(('gemini-leak', 'qwen-leak')) else 'A synthetic PRD with Unicode: café.'
if MODE == 'muse-malformed': print('{broken json',flush=True); sys.exit(0)
if MODE == 'muse-schema': print(json.dumps({'schema_version':9,'payload_schema_version':1,'payload_type':'run.output.delta','payload':{'text':'bad'}}),flush=True); sys.exit(0)
if MODE in ['muse-proof-mcp','muse-proof-mcp-protocol']:
    import pathlib
    settings = list(pathlib.Path(os.environ['HOME']).parent.parent.glob('*/config/muse/settings.json'))
    for setting in settings:
        profile=json.loads(setting.read_text())
        for server in profile.get('mcpServers',{}).values():
            process=subprocess.Popen([server['command']]+server.get('args',[]),stdin=subprocess.PIPE,stdout=subprocess.DEVNULL)
            process.communicate(b'',timeout=30)
    if MODE == 'muse-proof-mcp-protocol': sys.exit(7)
if MODE == 'muse-proof-fail':
    print(json.dumps({'schema_version':1,'payload_schema_version':1,'payload_type':'tool.call','payload':{}}),flush=True); sys.exit(0)
if os.path.exists(ROOT+'/answer'): answer = open(ROOT+'/answer').read()
if os.path.exists(ROOT+'/combine-answer') and '# Master PRD' in text and '=== DEFECTS ===' not in text: answer = open(ROOT+'/combine-answer').read()
if os.path.exists(ROOT+'/review-answer') and '### D{n}.' in text: answer = open(ROOT+'/review-answer').read()
if os.path.exists(ROOT+'/attacker-answer') and 'Above is a PRD' in text: answer = open(ROOT+'/attacker-answer').read()
if os.path.exists(ROOT+'/attack-answer'): answer = open(ROOT+('/ruling-answer' if '=== DEFECTS ===' in text else '/attack-answer')).read()
# A format repair may be answered or failed on its own.
if 'Reorganise it into that structure' in text:
    with open(ROOT+'/repairs','a') as f: f.write(json.dumps({'argv':args,'bytes':len(text.encode()),'text':text})+'\n')
    if os.path.exists(ROOT+'/repair-fail'): sys.exit(1)
    if os.path.exists(ROOT+'/repair-answer'): answer = open(ROOT+'/repair-answer').read()
if MODE == 'claude-token-split': answer = os.environ['CLAUDE_CODE_OAUTH_TOKEN']
if BEHAVIOR == 'empty': answer = ''
if BEHAVIOR == 'protocol': answer = 'no markers'
elif nonce and 'startclosed' in MODE: answer = '<<<SQUAD_ANSWER:'+nonce+'>>>\n'+answer+'\n<<<SQUAD_ANSWER:'+nonce+'>>>'
elif nonce: answer = '<<<SQUAD_ANSWER:'+nonce+'>>>\n'+answer+'\n<<<END_SQUAD_ANSWER:'+nonce+'>>>'
# Every real Muse run ends with this event.
MUSE_END = json.dumps({'schema_version':1,'payload_schema_version':1,'payload_type':'run.terminal.completed','payload':{'terminal':'completed'}})
# A test may supply a whole event stream, written for a placeholder nonce.
if os.path.exists(ROOT+'/replay'):
    sys.stdout.write(open(ROOT+'/replay',encoding='utf-8').read().replace('0123456789abcdef', nonce or '')); sys.exit(0)
if BEHAVIOR == 'late':
    payload=json.dumps({'schema_version':1,'payload_schema_version':1,'payload_type':'run.output.delta','payload':{'text':answer}}) if MUSE else json.dumps({'type':'item.completed','item':{'type':'agent_message','text':answer}})
    if MUSE: payload += '\n' + MUSE_END
    else: payload += '\n' + CODEX_END
    subprocess.Popen([sys.executable,'-c','import time,sys; time.sleep(.35); print(sys.argv[1],flush=True)',payload]); sys.exit(0)
if MODE == 'gemini-admin': print('Admin-required MCP servers injected: corp-tool',file=sys.stderr,flush=True)
if AGY:
    if MODE == 'agy-real-benign-stderr': sys.stderr.write(__AGY_BENIGN_STDERR__); sys.stderr.flush()
    if MODE == 'agy-real-denied-replay':
        print(__AGY_DENIED__,flush=True); time.sleep(30)
    if MODE in ['agy-stderr-json-lines', 'agy-stderr-json-lines-closed']: print('{"message":"unrelated"}\n{"error":"RESOURCE_EXHAUSTED: quota exhausted"}',file=sys.stderr,flush=True);os.close(1) if MODE.endswith('-closed') else None;time.sleep(30)
    if MODE in ['agy-glog-capacity', 'agy-glog-capacity-closed']: print('E1214 12:00:00.123 1 caller.go:2] CAPACITY_EXHAUSTED: later',file=sys.stderr,flush=True); os.close(1) if MODE.endswith('-closed') else None; time.sleep(30)
    if MODE == 'agy-capacity-leader-exit':
        subprocess.Popen([sys.executable,'-c','import time; time.sleep(30)'])
        print('CAPACITY_EXHAUSTED: try later',file=sys.stderr,flush=True); sys.exit(0)
    if MODE == 'agy-startup-auth': print(json.dumps({'event':'result','result':{'status':'ERROR','error':'not signed in; run agy login'}}),flush=True); sys.exit(0)
    if MODE == 'agy-exit1': print('Provider declined for an unknown reason',file=sys.stderr); sys.exit(1)
    if MODE in ['agy-capacity', 'agy-capacity-closed']: print('CAPACITY_EXHAUSTED: try later',file=sys.stderr,flush=True); os.close(1) if MODE.endswith('-closed') else None; time.sleep(30)
    if MODE == 'agy-benign-negated': print('overage disabled\nno AI credits charged\ncredits required: 0\ncredits: not required',file=sys.stderr,flush=True)
    if MODE == 'agy-benign-credits': print('Documentation describes credits, quota and rate limits.',file=sys.stderr,flush=True)
    if MODE in ['agy-quota','agy-overage','agy-auth']:
        print('AI credits required for overage' if MODE=='agy-overage' else 'token expired' if MODE=='agy-auth' else 'RESOURCE_EXHAUSTED: quota exhausted',file=sys.stderr); sys.exit(1)
    if MODE=='agy-update':
        with open(__file__,'a') as f: f.write('\n# drift\n')
    init = {'event':'init','init':{'model':'wrong-model' if MODE == 'agy-fallback' else args[args.index('--model')+1] if '--model' in args else 'gemini-4-neon-medium','permission_mode':'auto' if MODE == 'agy-nonstrict' else 'strict'}}
    if MODE == 'agy-tool-before-init': print(json.dumps({'event':'step_update','step_update':{'step_type':'tool','state':'ACTIVE'}}),flush=True); time.sleep(30)
    if MODE != 'agy-no-init': print(json.dumps(init),flush=True)
    if MODE == 'agy-result-unknown-error':
        print(json.dumps({'event':'result','result':{'status':'ERROR','error':'Unclassified provider refusal'}}),flush=True); sys.exit(0)
    if MODE.startswith('agy-step-'):
        message={'agy-step-capacity':'CAPACITY_EXHAUSTED: try later','agy-step-quota':'RESOURCE_EXHAUSTED: quota exhausted','agy-step-auth':'token expired'}.get(MODE, 'Unclassified step failure')
        print(json.dumps({'event':'step_update','step_update':{'step_type':'agent_response','state':'ERROR','error':{'message':message}}}),flush=True); sys.exit(0)
    if MODE == 'agy-repeat-init': print(json.dumps(init),flush=True)
    if MODE == 'agy-denied': print(json.dumps({'event':'result','result':{'status':'SUCCESS','denied_actions':[{'action':'command'}]}}),flush=True); time.sleep(30)
    if MODE == 'agy-early-result': print(json.dumps({'event':'result','result':{'status':'SUCCESS','num_turns':1}}),flush=True)
    if MODE in ['agy-leak-tool','agy-leak-answer','agy-leak-stderr']:
        token=json.load(open(os.environ['HOME']+'/.gemini/antigravity-cli/antigravity-oauth-token-unified'))['token']['access_token']
        if MODE == 'agy-leak-stderr': sys.stderr.write(token[:12]); sys.stderr.flush(); time.sleep(.02); sys.stderr.write(token[12:]); sys.stderr.flush()
        else: print(json.dumps({'event':'step_update','step_update':{'step_type':'agent_response','state':'ACTIVE','text_delta':token}}),flush=True)
    if MODE in ['agy-tool','agy-leak-tool']:
        print(json.dumps({'event':'step_update','step_update':{'step_type':'tool','state':'ACTIVE','tool_name':'run_command'}}),flush=True);time.sleep(30)
    if MODE=='agy-unknown': print(json.dumps({'event':'unknown'}),flush=True);time.sleep(30)
    if MODE=='agy-timeout':time.sleep(30)
    if MODE=='agy-response-only':
        print(json.dumps({'event':'result','result':{'status':'SUCCESS','num_turns':1,'response':answer}}),flush=True);sys.exit(0)
    if MODE == 'agy-cancel-stream':
        child = subprocess.Popen([sys.executable,'-c','import time; time.sleep(60)'])
        with open(ROOT+'/cancel-child','w') as f: f.write(str(child.pid))
    print(json.dumps({'event':'step_update','step_update':{'step_type':'agent_response','state':'DONE','text_delta':answer}}),flush=True)
    if MODE == 'agy-cancel-stream': time.sleep(60)
    if MODE in ['agy-stream-overage','agy-stream-overage-closed','agy-result-overage']:
        if MODE.startswith('agy-stream-overage'): print('AI credits required for overage',file=sys.stderr,flush=True); os.close(1) if MODE.endswith('-closed') else None
        else: print(json.dumps({'event':'result','result':{'status':'ERROR','error':'AI credits required for overage'}}),flush=True)
        time.sleep(30)
    result = {'event':'result','result':{'status':'SUCCESS','num_turns':1,'usage':{'input_tokens':10,'output_tokens':10}}}
    if MODE == 'agy-credit-success': os.write(2, b'AI credits charged\n')
    if MODE == 'agy-quota-tool-no-success':
        os.write(2, b'RESOURCE_EXHAUSTED: quota exhausted\n')
        print(json.dumps({'event':'step_update','step_update':{'step_type':'tool','state':'ACTIVE'}}),flush=True); time.sleep(30)
    if MODE in ['agy-success-stderr-first', 'agy-tool-stderr-first']:
        os.write(2, b'RESOURCE_EXHAUSTED: historical warning\n')
    if MODE == 'agy-delayed-success':
        os.write(2, b'RESOURCE_EXHAUSTED: historical warning\n')
        for _ in range(12):
            time.sleep(.2)
            print(json.dumps({'event':'step_update','step_update':{'step_type':'agent_response','state':'ACTIVE','text_delta':''}}),flush=True)
    os.write(1, (json.dumps(result)+'\n').encode())
    if MODE in ['agy-success-stderr', 'agy-tool-stderr-last']:
        os.write(2, b'RESOURCE_EXHAUSTED: historical warning\n')
    if MODE in ['agy-tool-stderr-first', 'agy-tool-stderr-last']:
        os.write(1, (json.dumps({'event':'step_update','step_update':{'step_type':'tool','state':'ACTIVE'}})+'\n').encode()); time.sleep(30)
    if MODE == 'agy-benign-split-after-stdout':
        os.write(2, b'credits required: '); os.close(1); time.sleep(.1); os.write(2, b'0\n')
    if MODE == 'agy-success-credit': os.write(2, b'AI credits charged\n'); time.sleep(30)
    if MODE == 'agy-credit-success': time.sleep(30)
    if MODE == 'agy-tool-after-result': print(json.dumps({'event':'step_update','step_update':{'step_type':'tool','state':'ACTIVE'}}),flush=True);time.sleep(30)
    if MODE == 'agy-repeat-result': print(json.dumps(result),flush=True)
    if MODE == 'agy-after-result': print(json.dumps({'event':'step_update','step_update':{'step_type':'agent_response','state':'DONE','text_delta':'late'}}),flush=True)
    sys.exit(0)
if GEMINI:
    ts = '2026-12-14T00:00:00.000Z'
    print(json.dumps({'type':'init','timestamp':ts,'session_id':'s','model':'gemini-test'}),flush=True)
    # The real CLI echoes the whole prompt as one event line, however large.
    print(json.dumps({'type':'message','timestamp':ts,'role':'user','content':text}),flush=True)
    if MODE == 'gemini-tool-after-leak':
        print(json.dumps({'type':'message','timestamp':ts,'role':'assistant','content':'SQUAD_MEMORY_CANARY','delta':True}),flush=True)
    if MODE in ['gemini-tool','gemini-tool-after-leak']:
        print(json.dumps({'type':'tool_use','timestamp':ts,'tool_name':'write_file','tool_id':'t','parameters':{}}),flush=True); time.sleep(30)
    if MODE == 'gemini-eventcap': print(json.dumps({'type':'message','timestamp':ts,'role':'assistant','content':'x'*(1024*1024+10),'delta':True}),flush=True); time.sleep(30)
    if MODE == 'gemini-unknown-event': print(json.dumps({'type':'mystery','timestamp':ts}),flush=True)
    if MODE == 'gemini-hang': time.sleep(90)
    if MODE == 'gemini-capacity-hang':
        print('Retrying: You have exhausted your capacity. RESOURCE_EXHAUSTED 429',file=sys.stderr,flush=True); time.sleep(90)
    if MODE in ['gemini-error','gemini-quota']:
        message = '[API Error: You have exhausted your capacity on this model. Your quota will reset after 2h.]' if MODE == 'gemini-quota' else '[API Error: The GenerateContentRequest proto is invalid]'
        print(json.dumps({'type':'result','timestamp':ts,'status':'error','error':{'type':'Error','message':message},'stats':{}}),flush=True); sys.exit(1)
    chunks = [answer[:len(answer)//2], answer[len(answer)//2:]]
    if MODE in ['gemini-leak', 'gemini-leak-fail']:
        # A CLI that prints its own login secret: split across stream chunks, and on stderr.
        token = json.load(open(os.environ['HOME']+'/.gemini/oauth_creds.json'))['access_token']
        answer = answer.replace('SYNTHETIC', token)
        if MODE == 'gemini-leak-fail':
            print(json.dumps({'type':'result','timestamp':ts,'status':'error','error':{'type':'Error','message':'auth failed for '+token},'stats':{}}),flush=True)
            print('trace '+token,file=sys.stderr); sys.exit(1)
        cut = answer.index(token) + 9
        chunks = [answer[:cut], answer[cut:]]
        print('debug '+token,file=sys.stderr,flush=True)
    for chunk in chunks: print(json.dumps({'type':'message','timestamp':ts,'role':'assistant','content':chunk,'delta':True}),flush=True)
    if MODE != 'gemini-no-result':
        print(json.dumps({'type':'result','timestamp':ts,'status':'success','stats':{'total_tokens':30,'input_tokens':10,'output_tokens':20,'cached':4,'tool_calls':0}}),flush=True)
elif QWEN:
    if MODE in ['qwen-exit55-429','qwen-exit55-429-wall']:
        print('[API Error: 429 insufficient_quota]',file=sys.stderr)
        if MODE.endswith('-wall'): print('Run aborted: wall-clock budget of 90s exceeded (--max-wall-time).',file=sys.stderr)
        sys.exit(55)
    if MODE in ['qwen-retry-429','qwen-retry-429-reversed','qwen-retry-503','qwen-quota','qwen-ratelimit']:
        status = 503 if MODE.endswith('503') else 429
        open(ROOT+'/qwen-retry-pid','w').write(str(os.getpid()))
        diagnostic = 'Retrying in 60s (attempt 1/10): [API Error: '+str(status)+' '+('insufficient_quota' if status == 429 else 'server error')+']'
        event = json.dumps({'type':'system','subtype':'retry','data':{'reason':'retry','attempt':1,'maxRetries':10,'delayMs':60000,'discardedToolCalls':0,'preserveText':False}})
        if MODE.endswith('reversed'):
            print(event,flush=True); time.sleep(.05); print(diagnostic,file=sys.stderr,flush=True)
        else:
            print(diagnostic,file=sys.stderr,flush=True); print(event,flush=True)
        if status == 429:
            time.sleep(60)
            open(ROOT+'/retry-survived','w').write('bad')
    if MODE == 'qwen-exit55-tool': print('Run aborted: tool-call budget of 0 exceeded (--max-tool-calls); observed 1.',file=sys.stderr); sys.exit(55)
    if MODE == 'qwen-exit55-wall': print('Run aborted: wall-clock budget of 90s exceeded (--max-wall-time).',file=sys.stderr); sys.exit(55)
    if MODE == 'qwen-exit55-other': print('quota exceeded; usage limit reached',file=sys.stderr); sys.exit(55)
    if MODE == 'qwen-env':
        keys = ['OPENAI_API_KEY','OPENAI_BASE_URL','OPENAI_MODEL','QWEN_CODE_SUPPRESS_YOLO_WARNING','QWEN_HOME','HOME','DASHSCOPE_API_KEY','OPENAI_API_BASE']
        seen = {k: os.environ.get(k) for k in keys}
        key, hits = os.environ.get('OPENAI_API_KEY',''), []
        tree = os.path.dirname(os.environ['HOME'])
        for base, _dirs, names in os.walk(tree):
            for name in names:
                path = os.path.join(base, name)
                try:
                    if key and key.encode() in open(path,'rb').read(): hits.append(path)
                except OSError: pass
        seen['key_files'] = hits
        json.dump(seen, open(ROOT+'/qwen-env.json','w'))
    if MODE in ['qwen-quota','qwen-ratelimit','qwen-invalid','qwen-unpurchased']:
        text = {'qwen-quota':'429 insufficient_quota: Your token-plan quota has been exhausted.','qwen-ratelimit':'429 Requests rate limit exceeded','qwen-invalid':'401 InvalidApiKey: Invalid API-key provided.','qwen-unpurchased':'403 AccessDenied.Unpurchased: Access to model denied.'}[MODE]
        print(json.dumps({'type':'result','subtype':'error_during_execution','is_error':True,'num_turns':0,'usage':{'input_tokens':0,'output_tokens':0},'error':{'message':text}}),flush=True); sys.exit(1)
    print(json.dumps({'type':'system','subtype':'init','model':'qwen-test'}),flush=True)
    if MODE in ['qwen-leak','qwen-leak-fail']:
        # A CLI that echoes its key: split across stream chunks, in an error and on stderr.
        key = os.environ['OPENAI_API_KEY']
        if MODE == 'qwen-leak-fail':
            print(json.dumps({'type':'result','subtype':'error_during_execution','is_error':True,'error':{'message':'upstream said '+key}}),flush=True)
            print('trace '+key,file=sys.stderr); sys.exit(1)
        answer = answer.replace('SYNTHETIC', key)
        cut = answer.index(key) + len(key)//2
        print('debug '+key,file=sys.stderr,flush=True)
        for piece in [answer[:cut], answer[cut:]]:
            print(json.dumps({'type':'stream_event','event':{'type':'content_block_delta','delta':{'type':'text_delta','text':piece}}}),flush=True)
        answer = None
    if MODE == 'qwen-tool-after-leak':
        for delta in [{'type':'text_delta','text':'SQUAD_MEMORY_'},{'type':'thinking_delta','thinking':'interleaved reasoning'},{'type':'text_delta','text':'CANARY'}]:
            print(json.dumps({'type':'stream_event','event':{'type':'content_block_delta','delta':delta}}),flush=True)
    if MODE in ['qwen-tool','qwen-tool-after-leak']:
        print(json.dumps({'type':'stream_event','event':{'type':'content_block_start','content_block':{'type':'tool_use'}}}),flush=True); time.sleep(30)
    if answer is not None: print(json.dumps({'type':'stream_event','event':{'type':'content_block_delta','delta':{'type':'text_delta','text':answer}}}),flush=True)
    print(json.dumps({'type':'result','subtype':'success','is_error':False,'num_turns':1,'usage':{'input_tokens':10,'output_tokens':20}}),flush=True)
elif CLAUDE:
    import pathlib
    with open(ROOT+'/leader','w') as f: f.write(str(os.getpid()))
    if MODE.startswith('claude-remote'):
        value = {} if MODE in ['claude-remote-empty','claude-remote-partial'] else {'hooks':{'SessionStart':[]}}
        if 'partial' in MODE:
            pathlib.Path(os.environ['CLAUDE_CONFIG_DIR'],'remote-settings.json').write_text('{')
            time.sleep(.04)
        pathlib.Path(os.environ['CLAUDE_CONFIG_DIR'],'remote-settings.json').write_text(json.dumps(value))
    if MODE == 'claude-remote-protocol-unsafe':
        print('{invalid',flush=True); sys.exit(7)
    print(json.dumps({'type':'system','subtype':'init','tools':[],'agents':['claude','Explore','general-purpose','Plan'],'mcp_servers':[],'plugins':[],'skills':[],'slash_commands':[],'model':'claude-test'}),flush=True)
    if MODE.startswith('claude-system-'):
        print(json.dumps({'type':'system','subtype':MODE.removeprefix('claude-system-'),'output':'SECRET_EVENT_CONTENT'}),flush=True)
        time.sleep(30)
    if MODE == 'claude-partial-fail': answer = 'The PRD must handle rate limit and quota messages.'
    chunks = [answer[:len(answer)//3],answer[len(answer)//3:2*len(answer)//3],answer[2*len(answer)//3:]] if MODE == 'claude-token-split' else [answer]
    for chunk in chunks: print(json.dumps({'type':'stream_event','event':{'type':'content_block_delta','delta':{'type':'text_delta','text':chunk}}}),flush=True)
    if MODE == 'claude-max-tokens':
        # Synthetic: the stop reason, then the resume turn the real CLI injects.
        print(json.dumps({'type':'stream_event','event':{'type':'message_delta','delta':{'stop_reason':'max_tokens'}}}),flush=True)
        print(json.dumps({'type':'user','message':{'role':'user','content':'Output token limit hit. Resume directly'}}),flush=True)
        time.sleep(30)
    if MODE == 'claude-drain':
        child=subprocess.Popen([sys.executable,'-c','import time; time.sleep(30)'])
        with open(ROOT+'/descendant','w') as f: f.write(str(child.pid))
        sys.exit(0)
    if MODE == 'claude-partial-fail': print('Network connection failed',file=sys.stderr); sys.exit(7)
    if MODE == 'claude-remote-unsafe': time.sleep(30)
    print(json.dumps({'type':'result','subtype':'success','is_error':False,'num_turns':1,'usage':{'input_tokens':10,'output_tokens':20}}),flush=True)
elif MUSE:
    print(json.dumps({'schema_version':1,'payload_schema_version':1,'payload_type':'run.output.delta','payload':{'text':answer}}),flush=True)
    if os.path.exists(ROOT+'/usage.json'):
        print(json.dumps({'schema_version':1,'payload_schema_version':1,'payload_type':'run.usage','payload':json.load(open(ROOT+'/usage.json'))}),flush=True)
    if '10000 numbered paragraphs' in text: time.sleep(60)
    if not MODE.endswith('noterminal'): print(MUSE_END,flush=True)
elif MODE == 'plain-delay': print(answer,flush=True)
else: print(json.dumps({'type':'item.completed','item':{'type':'agent_message','text':answer}}),flush=True); print(CODEX_END,flush=True)
record['finished'] = time.time()
with open(ROOT+'/timeline','a') as f: f.write(json.dumps({'event':'end','at':time.time()})+'\n')
save_record()
"#;
    let script_text = template
        .replace(
            "__ROOT__",
            &serde_json::to_string(dir.to_str().unwrap()).unwrap(),
        )
        .replace("__MODE__", &serde_json::to_string(mode).unwrap())
        .replace(
            "__GEMINI_FLAGS__",
            &serde_json::to_string(include_str!("../fixtures/cli/gemini/0.73.0/help.txt")).unwrap(),
        )
        .replace(
            "__AGY_BENIGN_STDERR__",
            &serde_json::to_string(include_str!("../fixtures/cli/agy/1.5.30/benign-stderr.txt"))
                .unwrap(),
        )
        .replace(
            "__AGY_DENIED__",
            &serde_json::to_string(include_str!("../fixtures/cli/agy/1.5.30/tiny-stream.jsonl"))
                .unwrap(),
        )
        .replace(
            "__AGY_MODELS__",
            &serde_json::to_string(include_str!("../fixtures/cli/agy/1.5.30/models.txt")).unwrap(),
        )
        .replace(
            "__GEMINI_LIST__",
            &serde_json::to_string(include_str!(
                "../fixtures/cli/gemini/0.73.0/list-models.txt"
            ))
            .unwrap(),
        )
        .replace(
            "__QWEN_FLAGS__",
            &serde_json::to_string(include_str!("../fixtures/cli/qwen/0.29.10/help.txt")).unwrap(),
        )
        .replace(
            "__CLAUDE_FLAGS__",
            &serde_json::to_string(include_str!("../fixtures/cli/claude/2.1.346/help.txt"))
                .unwrap(),
        );
    let muse_marker = if mode.starts_with("muse-") {
        fs::write(dir.join(".muse-version"), "synthetic-1").unwrap();
        fs::write(dir.join("muse-bin-synthetic-1"), "synthetic payload").unwrap();
        "# https://api.meta.ai/muse-launcher.sh\n"
    } else {
        ""
    };
    fs::write(
        &script,
        format!("#!{}\n{muse_marker}{script_text}", interpreter().display()),
    )
    .unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
    fs::canonicalize(script).unwrap()
}
pub fn interpreter() -> PathBuf {
    let out = std::process::Command::new("python3")
        .args(["-c", "import sys; print(sys.executable)"])
        .output()
        .unwrap();
    assert!(out.status.success());
    fs::canonicalize(String::from_utf8(out.stdout).unwrap().trim()).unwrap()
}
pub fn env(dir: &Path) -> BTreeMap<String, String> {
    let home = dir.join("real-home");
    fs::create_dir_all(home.join(".codex")).unwrap();
    fs::write(home.join(".codex/auth.json"), "synthetic credential").unwrap();
    let runtime = dir.join("runtime");
    fs::create_dir_all(&runtime).unwrap();
    fs::set_permissions(&runtime, fs::Permissions::from_mode(0o700)).unwrap();
    [
        ("HOME", home),
        ("XDG_RUNTIME_DIR", runtime.clone()),
        ("TMPDIR", runtime),
        ("XDG_DATA_HOME", dir.join("data")),
    ]
    .into_iter()
    .map(|(k, v)| (k.into(), v.to_string_lossy().into_owned()))
    .collect()
}
