"""Durable real-OpenRouter capture; actual credential stays in process environment.
The app gets a non-secret loopback placeholder. No authorization headers are saved.
"""
import os,sys,json,time,socket,subprocess,threading,sqlite3,pathlib,http.client
from http.server import ThreadingHTTPServer,BaseHTTPRequestHandler
ROOT=pathlib.Path(__file__).resolve().parent
if '--self-test' in sys.argv: ROOT=ROOT/'self-test'; ROOT.mkdir(exist_ok=True)
STATE=ROOT/'state'; STATE.mkdir(exist_ok=True)
HOME=STATE/'home'; HOME.mkdir(exist_ok=True)
WORK=STATE/'work'; WORK.mkdir(exist_ok=True)
WIRE=ROOT/'wire'; WIRE.mkdir(exist_ok=True)
BINARY=pathlib.Path('/home/shoemoney/.cache/squad-free-prd-finalization-target/release/squad')
CONTROL='/home/shoemoney/.cache/squad-free-prd-live-r2.sock'; TM='squad-free-prd-live-r2'
KEY=os.environ['OPENROUTER_API_KEY']; CAP=130
mutex=threading.RLock(); count=json.loads((ROOT/'request-count.json').read_text())['forwardedFreeCompletions'] if (ROOT/'request-count.json').exists() else 0; active=True; last=''; screen_seq=0; checkpoint_seq=max([int(p.name.split('-')[0]) for p in (ROOT/'checkpoints').glob('*') if p.is_dir()] or [0])

def durable(path,data):
    if not isinstance(data,bytes): data=(data if isinstance(data,str) else json.dumps(data,indent=2)).encode()
    assert KEY.encode() not in data and bytes([115,107,45,111,114,45]) not in data, 'credential capture refused'
    with open(path,'wb') as f: f.write(data);f.flush();os.fsync(f.fileno())

def append(path,data):
    raw=(json.dumps(data)+'\n').encode()
    assert KEY.encode() not in raw and bytes([115,107,45,111,114,45]) not in raw
    with open(path,'ab') as f:f.write(raw);f.flush();os.fsync(f.fileno())

class Proxy(BaseHTTPRequestHandler):
    protocol_version='HTTP/1.0'
    def log_message(self,*a):pass
    def do_GET(self):self.forward()
    def do_POST(self):self.forward()
    def forward(self):
        global count
        body=self.rfile.read(int(self.headers.get('Content-Length','0')))
        n=None
        if self.command=='POST':
            obj=json.loads(body)
            with mutex:
                if not self.path.endswith('/chat/completions') or not str(obj.get('model','')).endswith(':free'):
                    self.send_error(403,'Only concrete free model completions are authorized');append(ROOT/'guard.jsonl',{'blocked':obj.get('model'),'path':self.path});return
                if count>=CAP:
                    self.send_response(429);self.send_header('Content-Type','application/json');self.end_headers()
                    self.wfile.write(b'{"error":{"message":"Local rehearsal request cap reached; stop and preserve resumable work","code":429}}')
                    append(ROOT/'guard.jsonl',{'cap':CAP,'blocked':True});return
                count+=1;n=count
                durable(ROOT/'request-count.json',{'forwardedFreeCompletions':count,'cap':CAP,'lastModel':obj['model']})
                durable(WIRE/f'{n:03}.request.json',body)
                append(ROOT/'requests.jsonl',{'number':n,'started':time.time(),'model':obj['model'],'stream':obj.get('stream',False)})
        upstream=http.client.HTTPSConnection('openrouter.ai',timeout=660)
        headers={'Authorization':'Bearer '+KEY,'Content-Type':'application/json','Accept':self.headers.get('Accept','*/*')}
        for name in ('HTTP-Referer','X-Title','User-Agent'):
            if self.headers.get(name): headers[name]=self.headers[name]
        began=time.time(); size=0; connected=True
        # GET evidence is useful too, but never retains request/response auth headers.
        stem=f'{n:03}' if n is not None else f'get-{time.time_ns()}'
        target=WIRE/f'{stem}.response.bin'
        try:
            upstream.request(self.command,self.path,body=body or None,headers=headers)
            response=upstream.getresponse()
            self.send_response(response.status)
            for name in ('Content-Type','Retry-After','X-RateLimit-Remaining','X-RateLimit-Reset'):
                if response.getheader(name):self.send_header(name,response.getheader(name))
            self.end_headers()
            with open(target,'wb') as out:
                while True:
                    chunk=response.read1(65536)
                    if not chunk:break
                    assert KEY.encode() not in chunk, 'credential in upstream body'
                    stored=chunk.replace(bytes([115,107,45,111,114,45]),b'[credential-label-prefix]') if n is None else chunk
                    out.write(stored);out.flush();os.fsync(out.fileno());size+=len(chunk)
                    try:self.wfile.write(chunk);self.wfile.flush()
                    except (BrokenPipeError,ConnectionResetError):connected=False;break
            durable(WIRE/f'{stem}.meta.json',{'number':n,'path':self.path,'status':response.status,'seconds':time.time()-began,'bytes':size,'clientConnectedAtEnd':connected,'completeEOF':connected,'quotaHeaders':{h:response.getheader(h) for h in ('X-RateLimit-Remaining','X-RateLimit-Reset') if response.getheader(h)}})
            reconstruct(stem)
        except Exception as error:
            durable(WIRE/f'{stem}.error.json',{'type':type(error).__name__,'number':n,'bytes':size})
        finally:upstream.close()

def reconstruct(stem):
    p=WIRE/f'{stem}.response.bin'
    if not p.exists():return
    raw=p.read_bytes(); content=[]; reasoning=[]; finishes=[]; usage=[]
    try:
        data=json.loads(raw)
        rows=[data]
    except (ValueError,UnicodeDecodeError):
        rows=[]
        for line in raw.decode('utf8',errors='replace').splitlines():
            if line.startswith('data: '):
                try:rows.append(json.loads(line[6:]))
                except ValueError:pass
    for row in rows:
        if row.get('usage'):usage.append(row['usage'])
        for choice in row.get('choices',[]):
            message=choice.get('delta',choice.get('message',{}))
            if isinstance(message.get('content'),str):content.append(message['content'])
            if isinstance(message.get('reasoning'),str):reasoning.append(message['reasoning'])
            if choice.get('finish_reason'):finishes.append(choice['finish_reason'])
    if stem.isdigit():
        durable(WIRE/f'{stem}.reply.txt',''.join(content));durable(WIRE/f'{stem}.reasoning.txt',''.join(reasoning))
        durable(WIRE/f'{stem}.parsed.json',{'finishReasons':finishes,'contentBytes':len(''.join(content).encode()),'usage':usage})

bind_port=json.loads((ROOT/'launch.json').read_text())['port'] if '--attach' in sys.argv else 0
server=ThreadingHTTPServer(('127.0.0.1',bind_port),Proxy)
server.daemon_threads=True
threading.Thread(target=server.serve_forever,daemon=True).start()
PORT=server.server_port
APP_ENV={'PATH':'/usr/bin:/bin','HOME':str(HOME),'TERM':'xterm-256color','LANG':'C.UTF-8','OPENROUTER_API_KEY':'local-capture-placeholder','OPENROUTER_BASE_URL':f'http://127.0.0.1:{PORT}/api/v1/'}
def tm(*args,input=None):return subprocess.check_output(['/usr/bin/tmux','-L',TM,*args],input=input,text=True,stderr=subprocess.DEVNULL)

def snapshot(label):
    global checkpoint_seq
    with mutex:
        checkpoint_seq+=1; out=ROOT/'checkpoints'/f'{checkpoint_seq:03}-{label}';out.mkdir(parents=True)
        summaries=[]
        for index,p in enumerate(HOME.rglob('*.db')):
            try:
                db=sqlite3.connect(f'file:{p}?mode=ro',uri=True,timeout=2)
                dest=sqlite3.connect(out/f'{index:02}-{p.name}');db.backup(dest);dest.close()
                tables={r[0] for r in db.execute("select name from sqlite_master where type='table'")}
                item={'path':str(p.relative_to(STATE)),'backup':f'{index:02}-{p.name}'}
                if 'events' in tables:
                    db.row_factory=sqlite3.Row
                    events=[dict(r) for r in db.execute('select * from events order by seq')]
                    durable(out/f'{index:02}-events.json',events)
                    item['events']=len(events)
                    item['states']=[dict(r) for r in db.execute('select contest_id,kind,state_json from contests')] if 'contests' in tables else []
                if 'attempts' in tables:
                    db.row_factory=sqlite3.Row
                    durable(out/f'{index:02}-attempts.json',[dict(r) for r in db.execute('select * from attempts')])
                db.close();summaries.append(item)
            except sqlite3.Error as e:summaries.append({'path':str(p),'errorType':type(e).__name__})
        durable(out/'summary.json',{'time':time.time(),'requests':count,'databases':summaries})
        durable(out/'screen.txt',tm('capture-pane','-p','-t','run'))
        return str(out)

def observe():
    global last,screen_seq,active
    previous_states='';last_backup=0
    while active:
        try:
            screen=tm('capture-pane','-p','-t','run')
            if screen!=last:
                last=screen;screen_seq+=1;append(ROOT/'frames.jsonl',{'time':time.time(),'seq':screen_seq,'screen':screen})
                durable(ROOT/'last-screen.txt',screen)
            states=[]
            for p in HOME.rglob('squad.db'):
                try:
                    db=sqlite3.connect(f'file:{p}?mode=ro',uri=True,timeout=.2)
                    states+=db.execute('select kind,state_json from contests').fetchall();db.close()
                except sqlite3.Error:pass
            encoded=json.dumps(states)
            if encoded!=previous_states or time.time()-last_backup>45:
                snapshot('state' if encoded!=previous_states else 'periodic');previous_states=encoded;last_backup=time.time()
        except Exception as error:append(ROOT/'observer-errors.jsonl',{'type':type(error).__name__})
        time.sleep(.5)

if '--self-test' in sys.argv:
    count=0
    class FakeResponse:
        status=200
        chunks=[b'data: {"choices":[{"delta":{"content":"hello"},"finish_reason":null}]}\n\n', b'data: {"choices":[{"delta":{},"finish_reason":"stop"}],"usage":{"completion_tokens":1}}\n\ndata: [DONE]\n\n']
        def getheader(self,name):return {'Content-Type':'text/event-stream','X-RateLimit-Remaining':'154','X-RateLimit-Reset':'1796428800000'}.get(name)
        def read1(self,n):return self.chunks.pop(0) if self.chunks else b''
    class FakeConnection:
        def __init__(self,*a,**kw):pass
        def request(self,method,path,body,headers):assert headers['Authorization']=='Bearer '+KEY
        def getresponse(self):return FakeResponse()
        def close(self):pass
    http.client.HTTPSConnection=FakeConnection
    def call(model):
        c=http.client.HTTPConnection('127.0.0.1',PORT)
        c.request('POST','/api/v1/chat/completions',json.dumps({'model':model,'stream':True}),{'Content-Type':'application/json'})
        r=c.getresponse(); status=r.status
        if status==200:assert r.getheader('X-RateLimit-Remaining')=='154' and r.getheader('X-RateLimit-Reset')=='1796428800000'
        r.read();c.close();return status
    assert call('fixture/model:free')==200
    time.sleep(.1)
    assert (WIRE/'001.reply.txt').read_text()=='hello'
    assert json.loads((WIRE/'001.parsed.json').read_text())['finishReasons']==['stop']
    assert call('fixture/paid')==403
    count=130
    assert call('fixture/model:free')==429
    assert count==130
    server.shutdown()
    print('Offline proxy checks passed: exact content/finish capture, authorization substitution, paid refusal, hard cap.')
    sys.exit(0)

if '--attach' not in sys.argv:
    try:tm('has-session','-t','run')
    except subprocess.CalledProcessError:
        subprocess.check_call(['/usr/bin/tmux','-L',TM,'-f','/dev/null','new-session','-d','-s','run','-x','80','-y','24','-c',str(WORK),'sleep','86400'],env=APP_ENV)
    for name,value in APP_ENV.items():tm('set-environment',name,value)
    if (ROOT/'launch.json').exists():append(ROOT/'launches.jsonl',json.loads((ROOT/'launch.json').read_text()))
    tm('set-option','-g','status','off');tm('set-option','-g','remain-on-exit','on')
    tm('respawn-pane','-k','-t','run','-c',str(WORK),str(BINARY))
else:
    tm('has-session','-t','run')
    if (ROOT/'launch.json').exists():append(ROOT/'launches.jsonl',json.loads((ROOT/'launch.json').read_text()))
durable(ROOT/'launch.json',{'time':time.time(),'binary':str(BINARY),'size':[80,24],'requestCap':CAP,'attachToExistingApp':'--attach' in sys.argv,'providerCapture':'loopback forwards unmodified request bodies to https://openrouter.ai','credential':'actual key only in capture process environment; app uses non-secret placeholder','port':PORT})
threading.Thread(target=observe,daemon=True).start()
if pathlib.Path(CONTROL).exists():pathlib.Path(CONTROL).unlink()
control=socket.socket(socket.AF_UNIX);control.bind(CONTROL);os.chmod(CONTROL,0o600);control.listen()
print('Capture ready; request cap 130; actual credential is not written.',flush=True)
while active:
    conn,_=control.accept()
    try:
        command=json.loads(conn.recv(65536));op=command['op']
        if op=='status': result={'requests':count,'screen':tm('capture-pane','-p','-t','run')}
        elif op=='send':
            text=command['text'];append(ROOT/'actions.jsonl',{'time':time.time(),'text':text,'before':tm('capture-pane','-p','-t','run')})
            if text=='ENTER':tm('send-keys','-t','run','Enter')
            elif text=='CTRL_C':tm('send-keys','-t','run','C-c')
            else:tm('load-buffer','-b','journey-input','-',input=text);tm('paste-buffer','-d','-b','journey-input','-t','run')
            result='sent'
        elif op=='checkpoint':result=snapshot(command.get('label','manual'))
        elif op=='finish':snapshot('finish');active=False;result='stopped capture; all data retained'
        else:result='unknown operation'
        conn.sendall(json.dumps(result).encode())
    except Exception as error:conn.sendall(json.dumps({'errorType':type(error).__name__}).encode())
    finally:conn.close()
server.shutdown();control.close()
