#!/usr/bin/env python3
"""Interactive, secret-safe real terminal evidence driver. No product changes.

Use `--offline` for a synthetic rehearsal,
then use the shell entry point; the brief and artifacts remain private.
Only --live reads aigate-key. Credentials stay in memory, tmux paste buffer (then
deleted), and the app's private temporary configuration, never this report tree.
"""
import argparse
from collections import deque
import contextlib
import importlib.util
import json
import math
import os
from pathlib import Path
import re
import shlex
import signal
import sqlite3
import subprocess as sp
import sys
import tempfile
import time
import threading
import urllib.request

ROOT = Path(os.environ.get('SQUAD_TEST_REPO',Path(__file__).resolve().parents[1])).resolve()
SPEC = importlib.util.spec_from_file_location('offline_evidence', ROOT/'scripts/onramp-evidence.py')
BASE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BASE)
ENV = BASE.ENV

class Driver(BASE.Capture):
    def __init__(self, out, temp, live):
        self.out, self.temp, self.live = out, temp, live
        self.socket = f'squad-real-free-{os.getpid()}'
        self.rows, self.measurements, self.keys = [], [], []
        self.commit = BASE.run('git', '-C', ROOT, 'rev-parse', 'HEAD').strip()
        self.window = self.xterm = None
        self.n, self.created, self.server_pid = 0, {}, None
        self.provider = None if live else BASE.Provider(temp)
        if self.provider: self.provider.mode = 'paid'
        self.secret = sp.check_output(['aigate-key','openrouter'], text=True, stderr=sp.DEVNULL).strip() if live else 'f981e247-offline-only-key'
        if not self.secret or any(c.isspace() for c in self.secret): raise RuntimeError('Credential unavailable or malformed (value suppressed)')
        self.usage_before = None
        self.journal = []
        self.state = temp/'state'
        self.owned = []
        self.start = time.monotonic()
        self.watch = None
        self.watch_stop = threading.Event()
        self.watch_thread = None
        print(json.dumps({'ready':True,'live':live,'commit':self.commit,'socket':self.socket,'temporary_state':str(self.state)}),flush=True)

    def check_retry_loop(self):
        guard=getattr(self.provider,'guard',None)
        if guard is not None and guard.fault:
            self.write('retry-loop.json',guard.fault)
            if not getattr(self,'retry_loop_stopped',False):
                self.retry_loop_stopped=True
                self.tm('send-keys','-t','evidence','C-c')
            raise RuntimeError(guard.fault['text'])

    def wait(self,predicate,timeout=25,stable=False):
        def checked(text):
            self.check_retry_loop()
            return predicate(text)
        return super().wait(checked,timeout=timeout,stable=stable)

    def check_key(self,text):
        compact = re.sub(r'\s','',text)
        if self.secret[:8] in compact or self.secret in compact:
            raise RuntimeError('Secret detected; artifact refused (value suppressed)')

    def write(self,name,value):
        text=value if isinstance(value,str) else json.dumps(value,indent=2)+'\n'
        self.check_key(text)
        (self.out/name).write_text(text)

    def flush(self):
        self.write('index.json',self.rows)
        self.write('actions.json',self.journal)

    def note(self,action,**kw):
        self.journal.append({'elapsed_seconds':round(time.monotonic()-self.start,3),'action':action,**kw})
        self.flush()

    def launch(self,flags=(),doctor=False):
        self.stop_watch()
        self.stop_window()
        self.n+=1
        for p in ('home','data'): (self.state/p).mkdir(parents=True,exist_ok=True,mode=0o700)
        env={'PATH':ENV['PATH'],'HOME':str(self.state/'home'),'XDG_CONFIG_HOME':str(self.state/'home/config'),
             'XDG_DATA_HOME':str(self.state/'home/data'),'TERM':'xterm-256color','LANG':'C.UTF-8',
             'COLORTERM':'truecolor','SQUAD_REASONING_EFFORT':'medium','SQUAD_JUDGE_REASONING_EFFORT':'medium','SQUAD_DAILY_MAX_USD':getattr(self,'cap','0')}
        if self.provider:
            env.update(OPENROUTER_BASE_URL=self.provider.url,
                SQUAD_TEST_CATALOG_MODELS_URL=self.provider.url.removesuffix('/api/v1/')+'/test-catalog/models',
                SQUAD_TEST_CATALOG_HINTS_URL=self.provider.url.removesuffix('/api/v1/')+'/test-catalog/catalog.json')
        cmd=['env','-i',*[f'{k}={v}' for k,v in env.items()],str(ROOT/'target/debug/squad'),
             '--env-file',str(self.state/'settings.conf'),'--data-dir',str(self.state/'data')]
        if doctor:cmd+=['doctor']
        cmd+=list(flags)
        wrapper=self.state/'launch.sh'
        record_cmd = ['env', 'HOME='+str(self.state/'home'), 'PATH='+os.environ.get('PATH',ENV['PATH']), 'TERM=xterm-256color', 'asciinema','rec','-q','-y','--cols','160','--rows','55','-c',shlex.join(cmd),str(self.out/'session.cast')] if getattr(self,'record',False) else cmd
        wrapper.write_text('#!/bin/sh\nstty -echo\n'+shlex.join(record_cmd)+'\ncode=$?\nprintf "\\n[PROCESS EXIT %s]\\n" "$code"\nexec /bin/sleep infinity\n')
        wrapper.chmod(0o700)
        self.started=time.monotonic()
        self.tm('new-session','-d','-s','evidence','-x','160','-y','55','-c',str(self.state/'home'),str(wrapper))
        self.server_pid=int(self.tm('display-message','-p','#{pid}').strip());self.remember(self.server_pid)
        for name,value in [('exit-empty','off'),('status','off'),('destroy-unattached','off'),('history-limit','30000')]:self.tm('set-option','-g',name,value)
        title=f'Squad-real-free-{os.getpid()}-{self.n}'
        self.xterm=sp.Popen(['xterm','-T',title,'-geometry','160x55+0+0','-fa','DejaVu Sans Mono','-fs','9',
            '-xrm','XTerm*allowTitleOps:false','-xrm','XTerm*cursorBlink:false','-bg','#10141c','-fg','#e5e9f0',
            '-e','tmux','-L',self.socket,'attach','-t','evidence'],env=ENV,stdout=sp.DEVNULL,stderr=sp.DEVNULL)
        end=time.monotonic()+10
        while time.monotonic()<end:
            p=sp.run(['xdotool','search','--onlyvisible','--name','^'+title+'$'],env=ENV,text=True,capture_output=True)
            if p.returncode==0:self.window=p.stdout.splitlines()[0];break
            time.sleep(.05)
        else:raise RuntimeError('Own terminal window unavailable')
        self.note('launch',argv=cmd,window_id=self.window,flags=list(flags))
        return {'window_id':self.window,'seconds':time.monotonic()-self.started}

    def paste_secret(self):
        # stdin avoids both process argv and input logging. Bracketed paste matches a user paste.
        self.wait(lambda t:'Enter Check key' in t,timeout=20)
        sp.run(['tmux','-L',self.socket,'load-buffer','-b','private-key','-'],input=self.secret,text=True,env=ENV,check=True,stdout=sp.DEVNULL)
        self.tm('paste-buffer','-d','-p','-b','private-key','-t','evidence')
        self.note('paste',placeholder='<OPENROUTER_KEY>')

    def send(self,*keys,literal=None):
        if literal is not None:
            self.check_key(literal)
            sp.run(['tmux','-L',self.socket,'load-buffer','-b','command','-'],input=literal,text=True,env=ENV,check=True,stdout=sp.DEVNULL)
            self.tm('paste-buffer','-d','-p','-b','command','-t','evidence')
            time.sleep(.15)
        for key in keys:self.tm('send-keys','-t','evidence',key)
        time.sleep(.15)
        self.note('input',keys=list(keys),literal=literal)

    def shot(self,name):
        if self.xterm is None or self.xterm.poll() is not None:
            self.note('capture_unavailable',capture=name,reason='Owned terminal already closed')
            raise RuntimeError('Owned terminal already closed; use the recorded cast')
        time.sleep(.15)
        text=self.pane();ansi=self.tm('capture-pane','-p','-e','-t','evidence')
        history=self.tm('capture-pane','-p','-S','-','-t','evidence')
        for s in (text,ansi,history):self.check_key(s)
        png=self.temp/(name+'.png')
        BASE.run('import','-display',':1','-window',self.window,png,env=ENV,timeout=10)
        ocr=BASE.run('tesseract',png,'stdout',env=ENV,stderr=sp.DEVNULL);self.check_key(ocr)
        self.write(name+'.txt',text);self.write(name+'.ansi',ansi);self.write(name+'.history.txt',history)
        (self.out/(name+'.png')).write_bytes(png.read_bytes());png.unlink()
        self.rows.append({'capture':name,'elapsed_seconds':time.monotonic()-self.start,
                          'since_launch_seconds':time.monotonic()-self.started,'window_id':self.window,'product_commit':self.commit})
        self.flush()
        return text

    def snapshot(self,name):
        results={}
        for path in (self.state/'data').rglob('*.db'):
            with contextlib.closing(sqlite3.connect(path.as_uri()+'?mode=ro',uri=True)) as db:
                tables={r[0] for r in db.execute("SELECT name FROM sqlite_master WHERE type='table'")}
                keep=tables&{'attempts','spend_daily','work','contests','events','models','model_ping','judge_repairs','vars','tournament_rounds','tournament_results','tournament_ballots','catalog'}
                result={}
                for table in sorted(keep):
                    cursor=db.execute('SELECT * FROM "'+table+'"')
                    columns=[c[0] for c in cursor.description]
                    # Provider cache scope includes a key-derived digest. Omit it.
                    result[table]=[{k:v for k,v in zip(columns,row) if k!='provider'} for row in cursor.fetchall()]
                results[str(path.relative_to(self.state/'data'))]=result
        self.write(name+'.json',results)
        return {'saved':name+'.json','databases':list(results)}

    def usage(self,after=False):
        if not self.live:return {'offline':True}
        req=urllib.request.Request('https://openrouter.ai/api/v1/key',headers={'Authorization':'Bearer '+self.secret})
        with urllib.request.urlopen(req,timeout=20) as response:data=json.load(response)['data']
        # No absolute usage, label, limits, or account data are persisted or printed.
        usage={k:float(data[k]) for k in ('usage','usage_daily','usage_weekly','usage_monthly') if data.get(k) is not None}
        if not after:self.usage_before=usage;self.note('usage_before_read');return {'before_read':True}
        if self.usage_before is None:raise RuntimeError('No initial usage sample')
        delta={k:usage[k]-self.usage_before[k] for k in usage if k in self.usage_before}
        self.write('openrouter-usage-delta.json',{'difference_usd':delta,'seconds_since_driver_start':time.monotonic()-self.start,
            'scope':'Owner key; concurrent use elsewhere cannot be excluded. Absolute values intentionally omitted.'})
        return delta

    def audit(self):
        bad=[]
        for path in self.out.rglob('*'):
            if not path.is_file():continue
            if self.secret[:8].encode() in path.read_bytes():
                if path.suffix=='.cast':
                    path.unlink()
                    raise RuntimeError('Cast contained credential prefix and was deleted')
                bad.append(path.name)
            if path.suffix=='.png':
                ocr=BASE.run('tesseract',path,'stdout',env=ENV,stderr=sp.DEVNULL)
                try:self.check_key(ocr)
                except RuntimeError:bad.append(path.name)
        if bad:raise RuntimeError('Secret audit failed; filenames: '+','.join(bad))
        self.write('secret-audit.json',{'first_eight_characters_checked':True,'png_ocr_checked':True,'files_checked':sum(p.is_file() for p in self.out.rglob('*')),'matches':0})
        return {'secret_audit':'passed'}

    def start_watch(self,name):
        self.stop_watch()
        self.watch_stop.clear()
        self.watch=[]
        def observe():
            previous=None
            while not self.watch_stop.is_set():
                try:
                    text=self.pane();self.check_key(text)
                    if text!=previous:
                        self.watch.append({'since_launch_seconds':time.monotonic()-self.started,
                                           'driver_seconds':time.monotonic()-self.start,'text':text})
                        previous=text
                except Exception:break
                self.watch_stop.wait(.05)
        self.watch_name=name
        self.watch_thread=threading.Thread(target=observe,daemon=True);self.watch_thread.start()
        return {'watching':name}

    def stop_watch(self):
        if self.watch_thread:
            self.watch_stop.set();self.watch_thread.join(timeout=3)
            self.write(self.watch_name+'.timeline.json',self.watch)
            self.watch_thread=None

    def dispatch(self,c):
        op=c['op']
        if op=='launch':return self.launch(c.get('flags',[]),c.get('doctor',False))
        if op=='watch':return self.start_watch(c['name'])
        if op=='stop-watch':self.stop_watch();return {'stopped':True}
        if op=='paste':self.paste_secret();return {'pasted':True}
        if op=='submit':
            self.send(literal=c['text']);self.send('Enter')
            text=self.pane()
            # Completion can consume the first Enter. A still-populated editor
            # requires another Enter; an empty editor is never submitted twice.
            tail='\n'.join(text.splitlines()[-5:])
            if c['text'].strip() in tail:self.send('Enter')
            return {'submitted':True}
        if op=='send':self.send(*c.get('keys',[]),literal=c.get('literal'));return {'sent':True}
        if op=='pane':
            text=self.pane();self.check_key(text);return text
        if op=='shot':
            self.shot(c['name']);return {'captured':c['name'],'since_launch_seconds':time.monotonic()-self.started}
        if op=='snapshot':return self.snapshot(c['name'])
        if op=='copy-saved':
            files=[]
            for path in (self.state/'home').glob('*.md'):
                self.write('saved-'+path.name,path.read_text());files.append(path.name)
            return files
        if op=='usage':return self.usage(c.get('after',False))
        if op=='audit':return self.audit()
        if op=='wait':
            text=self.wait(lambda t:c['text'].lower() in t.lower(),timeout=c.get('timeout',45))
            self.note('screen-reached',text=c['text'],since_launch_seconds=time.monotonic()-self.started)
            return {'matched':c['text'],'since_launch_seconds':time.monotonic()-self.started}
        if op=='mark':self.note('mark',label=c['label']);return {'marked':True,'seconds':time.monotonic()-self.start}
        if op=='close':return {'closing':True}
        raise ValueError('Unknown command')

    def close(self):
        self.stop_watch()
        self.stop_window()
        if self.server_pid:self.terminate_owned(self.server_pid)
        if self.provider:
            self.write('network-requests.json' if self.live else 'fixture-requests.json',self.provider.requests)
            if getattr(self,'retain_requests',False):self.write('requests.json',getattr(self.provider,'payloads',[]))
            self.provider.close()
        if getattr(self,'fixture_backend',None):self.fixture_backend.close()
        deadline=time.monotonic()+5
        alive=[]
        while time.monotonic()<deadline:
            alive=[]
            for pid,ident in self.created.items():
                try:
                    f=Path(f'/proc/{pid}/stat').read_text().split(') ',1)[1].split()
                    if f[19]==ident and f[0]!='Z':alive.append(pid)
                except FileNotFoundError:pass
            if not alive:break
            time.sleep(.05)
        self.write('cleanup.json',{'owned_survivors':alive,'xterm_reaped':self.xterm is None,'private_socket':self.socket})
        self.audit()
        if alive:raise RuntimeError('Owned processes survived')



class RetryLoopGuard:
    """Observe post-429 requests without pacing or blocking them.

    The seventh subsequent request to one model in a rolling 60 seconds
    flags a product fault. Further 429s do not reset an armed model's history.
    """
    def __init__(self, clock=time.monotonic):
        self.clock=clock;self.armed=set();self.starts={};self.fault=None
        self.lock=threading.Lock()

    def rate_limited(self, model):
        with self.lock:self.armed.add(model)

    def request(self, model):
        with self.lock:
            if model not in self.armed:return
            now=self.clock();history=self.starts.setdefault(model,deque())
            while history and history[0]<=now-60:history.popleft()
            history.append(now)
            if len(history)>6 and self.fault is None:
                self.fault={'kind':'product_retry_loop','model':model,'requests':len(history),
                    'window_seconds':60,'observed_at_unix':time.time(),
                    'request_times_monotonic':list(history),
                    'text':f'Product fault: {model} received more than 6 requests within 60 seconds after HTTP 429'}


class StreamTiming:
    """Payload-free timings; transient SSE parsing never persists private text."""
    def __init__(self,record,sse):
        self.record=record;self.sse=sse;self.pending=b'';self.data=[]

    def received(self,chunk,now):
        r=self.record;r.setdefault('first_body_byte_at',now)
        previous=r.get('last_body_byte_at')
        if previous is not None:r['max_body_gap_seconds']=max(r.get('max_body_gap_seconds',0),now-previous)
        r['last_body_byte_at']=now;r['body_bytes']=r.get('body_bytes',0)+len(chunk)
        r['body_chunks']=r.get('body_chunks',0)+1

    def forwarded(self,chunk,now):
        r=self.record;r.setdefault('first_forwarded_at',now);r['last_forwarded_at']=now
        if not self.sse:return
        self.pending+=chunk
        while b'\n' in self.pending:
            line,self.pending=self.pending.split(b'\n',1);line=line.rstrip(b'\r')
            if line.startswith(b':'):
                r.setdefault('first_keepalive_at',now);r['keepalive_lines']=r.get('keepalive_lines',0)+1
            elif line.startswith(b'data:'):self.data.append(line[5:].lstrip())
            elif not line and self.data:
                raw=b'\n'.join(self.data);self.data=[]
                if raw==b'[DONE]':continue
                try:value=json.loads(raw)
                except (ValueError,UnicodeDecodeError):
                    r['unparsed_events']=r.get('unparsed_events',0)+1;continue
                if not isinstance(value,dict):continue
                r.setdefault('first_sse_event_at',now);r['sse_events']=r.get('sse_events',0)+1
                choices=value.get('choices') or []
                if not isinstance(choices,list):continue
                for choice in choices:
                    if not isinstance(choice,dict):continue
                    delta=choice.get('delta') or choice.get('message') or {}
                    if not isinstance(delta,dict):continue
                    reasoning=bool(delta.get('reasoning') or delta.get('reasoning_content') or delta.get('reasoning_details'))
                    content=delta.get('content');visible=isinstance(content,str) and bool(content)
                    if isinstance(content,list):
                        visible=any(isinstance(p,dict) and p.get('type') in ('text','output_text') and p.get('text') for p in content)
                        reasoning=reasoning or any(isinstance(p,dict) and p.get('type') in ('thinking','reasoning') for p in content)
                    if visible:r.setdefault('first_visible_output_at',now)
                    if reasoning:r.setdefault('first_reasoning_output_at',now)
        if len(self.pending)>1_048_576 or sum(map(len,self.data))>1_048_576:
            self.pending=b'';self.data=[];r['oversize_events']=r.get('oversize_events',0)+1


class LiveProvider:
    """Credential-preserving loopback relay; forwards real HTTPS, never logs bodies.

    Requests are forwarded immediately, including after HTTP 429. Native
    Retry-After/backoff is preserved. Only the retry-loop guard can abort a run.
    """
    def __init__(self,temp,upstream=None,secret=None):
        import http.server
        self.requests=[];self.payloads=[];self.guard=RetryLoopGuard();self.upstream=upstream;self.secret=secret
        owner=self
        class Handler(http.server.BaseHTTPRequestHandler):
            def log_message(self,*args):pass
            def do_GET(self):self.forward()
            def do_POST(self):self.forward()
            def forward(self):
                body=self.rfile.read(int(self.headers.get('Content-Length',0)))
                value=json.loads(body) if body else {}
                chat=self.path.endswith('/chat/completions')
                record={'path':self.path,'model':value.get('model'),'stream':value.get('stream'),
                        'queued_at':time.time(),'max_tokens':value.get('max_tokens'),
                        'reasoning':value.get('reasoning'), 'reasoning_effort':value.get('reasoning_effort')}
                if value.get('messages'):
                    last=value['messages'][-1]
                    text=last.get('content','')
                    if isinstance(text,str):
                        record.update(last_role=last.get('role'),entry_task=text.startswith('Tournament entry task:'),
                            reminder_instruction='Answer the original question now; an acknowledgement is not an answer.' in text,
                            previous_critique='Your previous result and critiques (data):' in text,
                            task_sha256=__import__('hashlib').sha256(text.encode()).hexdigest())
                record['received_at']=record['queued_at']  # legacy field retained for earlier run readers
                owner.requests.append(record)
                if chat:
                    captured={k:v for k,v in value.items() if k in ('model','messages','stream','max_tokens','reasoning','reasoning_effort','temperature','response_format')}
                    serialized=json.dumps(captured)
                    if owner.secret and (owner.secret in serialized or owner.secret[:8] in serialized):
                        record['request_body_refused']='Credential value detected; body not retained'
                    else:owner.payloads.append({'request_index':len(owner.requests)-1,'received_at':record['received_at'],'body':captured})
                path=self.path
                if path=='/test-catalog/models':path='/api/v1/models'
                url='https://openrouter.ai'+path
                if path=='/test-catalog/catalog.json':
                    source=(ROOT/'crates/squad-agents/src/catalog/mod.rs').read_text()
                    url=re.search(r'CATALOG_URL: &str = "([^"]+)"',source)[1]
                if owner.upstream:url=owner.upstream.removesuffix('/api/v1/')+self.path
                headers={'Content-Type':'application/json'}
                if self.headers.get('Authorization') and 'openrouter.ai/' in url:
                    headers['Authorization']=self.headers['Authorization']
                record['started_at']=time.time()
                if chat:owner.guard.request(record['model'])
                try:
                    req=urllib.request.Request(url,data=body if self.command=='POST' else None,headers=headers,method=self.command)
                    try:response=urllib.request.urlopen(req,timeout=None)
                    except urllib.error.HTTPError as e:response=e
                    record['status']=response.status
                    record['response_headers_at']=time.time()
                    if chat and response.status==429:owner.guard.rate_limited(record['model'])
                    record['retry_after']=response.headers.get('Retry-After')
                    self.send_response(response.status)
                    if response.headers.get('Retry-After'):self.send_header('Retry-After',response.headers['Retry-After'])
                    self.send_header('Content-Type',response.headers.get('Content-Type','application/json'))
                    self.end_headers()
                    with response:
                        timing=StreamTiming(record,'text/event-stream' in response.headers.get('Content-Type',''))
                        while chunk:=response.read1(65536):
                            now=time.time();timing.received(chunk,now)
                            self.wfile.write(chunk);self.wfile.flush()
                            timing.forwarded(chunk,now)
                except (BrokenPipeError,ConnectionResetError):record['client_disconnected']=True
                except Exception as e:
                    record['error_type']=type(e).__name__
                    with contextlib.suppress(Exception):self.send_error(502,'Upstream unavailable')
                finally:record['ended_at']=time.time()
        self.server=http.server.ThreadingHTTPServer(('127.0.0.1',0),Handler)
        self.server.daemon_threads=True
        self.thread=threading.Thread(target=self.server.serve_forever,daemon=True);self.thread.start()
        self.url=f'http://127.0.0.1:{self.server.server_port}/api/v1/'
    def close(self):
        self.server.shutdown();self.server.server_close();self.thread.join()


def database(d):
    paths=list((d.state/'data').rglob('squad.db'))
    if not paths:return {}
    with contextlib.closing(sqlite3.connect(paths[0].as_uri()+'?mode=ro',uri=True)) as db:
        db.row_factory=sqlite3.Row
        tables={r[0] for r in db.execute("SELECT name FROM sqlite_master WHERE type='table'")}
        return {t:[dict(r) for r in db.execute('SELECT * FROM "'+t+'"')]
                for t in ('events','attempts','spend_daily','contests','work','models','model_ping','tournament_rounds','tournament_results','judge_repairs') if t in tables}


def submit(d,text):
    d.dispatch({'op':'submit','text':text})


def model_context(model):
    values=[value for value in (model.get('context_length'),model.get('top_provider',{}).get('context_length')) if isinstance(value,int) and value>0]
    return min(values,default=0)


def pick_paid(catalog):
    # Canonical models only; preview flagships are allowed, reduced variants are not.
    choices=[]
    for maker in ('anthropic','openai','google','x-ai','deepseek'):
        candidates=[m for m in catalog if m['id'].startswith(maker+'/')
            and not re.search(r'(?:^|[-/])(?:mini|flash|lite|fast|nano|haiku|sonnet|embedding|audio|image|codex|distill|search)(?:[-/]|$)|:',m['id'],re.I)
            and float(m.get('pricing',{}).get('completion',0))>0]
        if maker=='google':candidates=[m for m in candidates if re.search('pro|neon',m['id'])]
        if not candidates:raise RuntimeError('No full flagship found for '+maker)
        m=max(candidates,key=lambda m:m['created'])
        choices.append({'nick':maker.replace('-',''),'id':m['id'],'pricing':m['pricing'],'context_length':model_context(m),
            'reason':'Newest eligible full flagship for '+maker+' in the live public catalog; reduced and specialty variants excluded.'})
    return choices


def price_envelope(pricing):
    """Highest documented rates across token tiers and time-of-day overrides."""
    keys=('prompt','completion','internal_reasoning','request','input_cache_read','input_cache_write','input_cache_write_1h')
    result={k:0.0 for k in keys}
    def visit(value):
        if isinstance(value,dict):
            for key,item in value.items():
                if key in result:
                    rate=float(item)
                    if not math.isfinite(rate) or rate<0:raise ValueError('Invalid catalog price')
                    result[key]=max(result[key],rate)
                elif isinstance(item,(list,dict)):visit(item)
        elif isinstance(value,list):
            for item in value:visit(item)
    visit(pricing)
    result['input_upper']=max(result[k] for k in ('prompt','input_cache_read','input_cache_write','input_cache_write_1h'))
    return result


def paid_estimate(chosen, cap):
    rows=[]
    for model in chosen:
        p=price_envelope(model['pricing'])
        # Forty calls overstates the 34 ordinary entry/vote calls. Ten paid
        # startup checks overstate the usual six; free wizard checks cost zero.
        contest=8*(40000*p['input_upper']+12288*p['completion']+4096*p['internal_reasoning']+p['request'])
        checks=2*(4096*p['input_upper']+2048*p['completion']+2048*p['internal_reasoning']+p['request'])
        rows.append({'id':model['id'],'upper_rates_usd_per_token':p,'contest_usd':contest,'startup_usd':checks,'usd':contest+checks})
    amount=sum(r['usd'] for r in rows)
    return {'usd':amount,'limit_usd':cap,'with_three_attempts_usd':3*amount,
        'assumptions':'40 contest calls, 40K input + 12288 completion + an additional 4096 internal-reasoning tokens each; 10 paid startup checks. Maximum documented tier/time/cache rates; no cache discounts. Internal reasoning is conservatively added even when it may already be included in completion. Optional web search is disabled. Retries are shown separately; the app and observer enforce the cap.',
        'models':chosen,'breakdown':rows}


def pick_paid_cheap(catalog):
    candidates=[]
    for m in catalog:
        ident=m.get('id','');pricing=m.get('pricing') or {};arch=m.get('architecture') or {}
        provider=m.get('top_provider') or {};reasoning=m.get('reasoning') or {}
        if '/' not in ident or ident.startswith('~') or ':' in ident:continue
        if arch.get('output_modalities')!=['text'] or 'text' not in arch.get('input_modalities',[]):continue
        if (provider.get('max_completion_tokens') or 0)<16384:continue
        # Include the current peer-vote, repair and safety-margin context bound.
        context=model_context(m)
        if context<400000:continue
        if re.search(r'(?i)embedding|safeguard|moderation|contributor|lingsante',ident):continue
        efforts=reasoning.get('supported_efforts')
        if efforts and 'medium' not in efforts:continue
        try:
            envelope=price_envelope(pricing)
            if float(pricing.get('prompt',0))<=0 or float(pricing.get('completion',0))<=0:continue
        except (ValueError,TypeError):continue
        maker=ident.split('/')[0].lower();maker={'meta-llama':'meta','x-ai':'xai','alibaba':'qwen','google-deepmind':'google','bytedance':'bytedance-seed'}.get(maker,maker)
        overrides=pricing.get('overrides') or pricing.get('tiers') or []
        token_tiers=any(isinstance(row,dict) and any('token' in k for k in row) for row in overrides) if isinstance(overrides,list) else bool(overrides)
        thresholds=[float(row['min_prompt_tokens']) for row in overrides if isinstance(row,dict) and row.get('min_prompt_tokens')] if isinstance(overrides,list) else []
        long_reasoning=bool(reasoning.get('mandatory') and re.search(r'(?i)long.horizon|extended thinking|long.reasoning|deliberat|test.time|deepseek.r1',ident+' '+m.get('description','')))
        reasoner=bool(reasoning.get('mandatory') and not re.search(r'(?i)(?:^|[-/])(?:flash|fast|nano|lite)(?:[-/]|$)',ident))
        row={'nick':re.sub('[^a-z0-9]','',maker),'maker':maker,'id':ident,'pricing':pricing,
             'price_envelope':envelope,'max_completion_tokens':provider['max_completion_tokens'],
             'context_length':context,
             'first_token_tier_threshold':min(thresholds,default=None),
             'reasoning':reasoning,'coverage':{'internal_reasoning':envelope['internal_reasoning']>0,
             'price_override':bool(overrides),'token_tiers':token_tiers,'long_reasoning':long_reasoning,'mandatory_reasoner':reasoner}}
        row['selection_unit_usd']=40000*envelope['input_upper']+12288*envelope['completion']+4096*envelope['internal_reasoning']+envelope['request']
        candidates.append(row)
    chosen=[]
    def take(pool, purpose):
        pool=[m for m in pool if m['maker'] not in {c['maker'] for c in chosen}]
        if not pool:return False
        # Keep every pick at <= $1/M when a suitable maker/coverage option exists.
        cheap=[m for m in pool if m['price_envelope']['completion']<=.000001]
        m=min(cheap or pool,key=lambda m:(m['selection_unit_usd'],m['id'])).copy()
        upper=m['price_envelope']['completion']*1e6
        m['reason']=f'{purpose}; maker {m["maker"]}, positive paid input/output rates, text output, {m["max_completion_tokens"]} output-token capacity, {m["context_length"]} context tokens, completion upper bound ${upper:g}/M including overrides.'
        if upper>1:m['reason']+=' No <=$1/M distinct-maker candidate met this coverage slot.'
        chosen.append(m);return True
    # Exercise both historic pricing paths when inexpensive representatives exist.
    internal=[m for m in candidates if m['coverage']['internal_reasoning'] and m['price_envelope']['completion']<=.000001]
    tiers=[m for m in candidates if m['coverage']['price_override'] and m['price_envelope']['completion']<=.000001]
    take(internal,'Separate internal-reasoning price coverage')
    token_tiers=[m for m in tiers if m['coverage']['token_tiers']]
    reachable=[m for m in token_tiers if m['first_token_tier_threshold'] is not None and m['first_token_tier_threshold']<=40000]
    take(reachable or token_tiers or tiers,'Price-override coverage (token tiers within the 40K forecast preferred)')
    if not chosen:
        if not take([m for m in candidates if m['coverage']['internal_reasoning'] or m['coverage']['price_override']],
                    'Pricing-edge coverage; no <=$1/M representative available'):
            raise RuntimeError('No eligible paid pricing-edge model; no provider calls made')
    slow=[m for m in candidates if m['coverage']['long_reasoning'] and m['price_envelope']['completion']<=.000001]
    if not slow:slow=[m for m in candidates if m['coverage']['mandatory_reasoner'] and m['price_envelope']['completion']<=.000001]
    existing=next((m for m in chosen if (m['coverage']['long_reasoning'] or
        (not any(c['coverage']['long_reasoning'] for c in slow) and m['coverage']['mandatory_reasoner']))
        and m['price_envelope']['completion']<=.000001),None)
    if existing:
        existing['coverage']['slow_reasoning_candidate']=True
        existing['reason']+=' Also covers mandatory long-horizon reasoning; latency not measured.'
    elif take(slow,'Slow-path reasoning candidate; catalog-based, latency not measured'):
        chosen[-1]['coverage']['slow_reasoning_candidate']=True
    while len(chosen)<5:
        if not take(candidates,'Lowest forecast cost among remaining makers'):break
    if len(chosen)!=5:raise RuntimeError('Fewer than five eligible paid makers; no provider calls made')
    return chosen


def export_run(d,mode,chosen,problem=None):
    data=database(d)
    primary=getattr(d,'primary_contest_id',None)
    # Strip credential-derived provider scopes before preserving database evidence.
    for rows in data.values():
        for row in rows:row.pop('provider',None)
    d.write('database.json',data)
    if data.get('contests') and (not primary or any(c['contest_id']==primary for c in data['contests'])):
        source=next((c for c in data['contests'] if c['contest_id']==primary),data['contests'][-1])
        base=json.loads(source['plan_json'])['base']
        d.write('native-preflight.json',{'source':'Native contests.plan_json.base; step input bounds are not the full context-admission threshold',
            'estimate':base['estimate'],'confirmationRequired':base.get('confirmationRequired'),'settings':base['settings']})
    events=[{**r,'payload':json.loads(r['payload'])} for r in data.get('events',[])]
    if primary:events=[e for e in events if not e['kind'].startswith('tournament.') or e['payload'].get('contestId')==primary]
    entries=[r for r in events if r['kind']=='tournament.entry']
    plans=d.out/'plans';plans.mkdir(exist_ok=True)
    short=[]
    for r in entries:
        p=r['payload'];content=p['outcome'].get('content',p['outcome'].get('text',''))
        model=next((m['id'] for m in chosen if m['nick']==p['entrant']),p['entrant'])
        name=re.sub(r'[^a-zA-Z0-9._-]','_',model)
        suffix=f"-replay-{p['replay']}" if p.get('replay') else ''
        d.write(f"plans/round-{p['round']}-{name}{suffix}.md",content)
        if len(content.split())<100 or re.search(r'(?i)acknowledged|result noted|awaiting the next tournament prompt|when round \d+.{0,20}prompt arrives|when the round \d+ prompt arrives|forthcoming round \d+ prompt',content):short.append({'round':p['round'],'entrant':p['entrant'],'words':len(content.split()),'event_seq':r['seq']})
    rankings=[r['payload'] for r in events if r['kind']=='tournament.ranking']
    ballots=[{'round':p['round'],'replay':p['replay'],**p['peer']} for p in rankings if p.get('peer')]
    # Keep already-collected ballots even if a round never reaches a ranking.
    for event in events:
        detail=event['payload'].get('data',{})
        if primary and isinstance(detail,dict) and detail.get('contestId',primary)!=primary:continue
        if isinstance(detail,dict) and detail.get('peerBallot'):
            n=detail['round'];ballot=detail['peerBallot']
            row=next((r for r in ballots if r['round']==n),None)
            if row is None:row={'round':n,'replay':0,'ballots':[]};ballots.append(row)
            if not any(b['voter']==ballot['voter'] for b in row['ballots']):row['ballots'].append(ballot)
    for repair in data.get('judge_repairs',[]):
        work=next((w for w in data.get('work',[]) if w['work_id']==repair['work_id']),None)
        if work and (not primary or work.get('contest_id')==primary):
            row=next((r for r in ballots if r['round']==work['round']),None)
            if row is None:row={'round':work['round'],'replay':work.get('replay',0),'ballots':[]};ballots.append(row)
            row.setdefault('rejected_attempts',[]).append(repair)
    d.write('ballots.json',ballots)
    if primary:
        other=[{**e,'payload':json.loads(e['payload'])} for e in data.get('events',[]) if e['kind'].startswith('tournament.')]
        expert_ballots=[e['payload'] for e in other if e['kind']=='tournament.ranking' and e['payload'].get('contestId')!=primary]
        d.write('expert-ballots.json',expert_ballots)
        for event in other:
            e=event['payload']
            if event['kind']=='tournament.entry' and e.get('contestId')!=primary:
                nick=e['entrant'];text=e['outcome'].get('content',e['outcome'].get('text',''))
                d.write('plans/'+artifact_prefix(d.out)+f'-expert-round-{e["round"]}-{nick}.md',text)
    champ=next((r['payload'] for r in reversed(events) if r['kind']=='tournament.champion'),None)
    attempts=data.get('attempts',[])
    times=[]
    for row in data.get('tournament_rounds',[]):
        if primary and row.get('contest_id')!=primary:continue
        n=row['round'];work={w['work_id'] for w in data.get('work',[]) if w.get('round')==n and (not primary or w.get('contest_id')==primary)}
        a=[a for a in attempts if a['work_id'] in work]
        times.append({'round':n,'calls':len(a),'first_call':min((x['started_at'] for x in a),default=None),
            'last_completion':max((x['ended_at'] for x in a if x.get('ended_at')),default=None)})
        if times[-1]['first_call'] and times[-1]['last_completion']:
            from datetime import datetime
            times[-1]['seconds']=(datetime.fromisoformat(times[-1]['last_completion'])-datetime.fromisoformat(times[-1]['first_call'])).total_seconds()
    entry_metrics=[]
    for event in entries:
        e=event['payload'];outcome=e['outcome'];text=outcome.get('content',outcome.get('text',''))
        work=next((w for w in data.get('work',[]) if w.get('round')==e['round'] and w.get('target')==e['entrant'] and w.get('kind')=='reply' and (not primary or w.get('contest_id')==primary)),None)
        calls=[a for a in attempts if work and a['work_id']==work['work_id']]
        calls.sort(key=lambda a:a['attempt'])
        reminded=len(calls)>1 and calls[0]['outcome']=='completed'
        completion_gap=None
        if calls and calls[0]['outcome']=='completed' and calls[0].get('ended_at'):
            from datetime import datetime
            completion_gap=(datetime.fromisoformat(event['accepted_at'])-datetime.fromisoformat(calls[0]['ended_at'])).total_seconds()
        blocked_reminder=bool(calls and len(calls)==1 and calls[0]['outcome']=='completed' and outcome['status']=='forfeit' and completion_gap is not None and completion_gap>10)
        duration=None
        if calls:
            from datetime import datetime
            duration=(datetime.fromisoformat(event['accepted_at'])-datetime.fromisoformat(calls[0]['started_at'])).total_seconds()
        labelled='did not answer:' in text[:100].lower()
        cutoff='cut off by output limit:' in text[:100].lower() or outcome.get('finishReason')=='length'
        entry_metrics.append({'round':e['round'],'entrant':e['entrant'],'words':len(re.sub(r'^(?:(?:Cut off by output limit|Did not answer): )+','',outcome.get('content','')).split()),'saved_words':len(text.split()),
            'reminded':reminded,'blocked_reminder_candidate':blocked_reminder,'seconds_after_first_completion':completion_gap,'entry_seconds':duration,'labelled_did_not_answer':labelled,'labelled_cut_off':cutoff,
            'real_plan':outcome['status']=='completed' and not labelled and len(text.split())>=100,
            'status':outcome['status'],'event_seq':event['seq'],'accepted_at':event['accepted_at']})
    counts={k:sum(bool(e[k]) for e in entry_metrics) for k in ('real_plan','reminded','blocked_reminder_candidate','labelled_did_not_answer','labelled_cut_off')}
    worked=bool(champ) and not problem and len(entries)==14 and counts['real_plan']==14 and counts['labelled_cut_off']==0
    d.write('entry-metrics.json',entry_metrics)
    d.write('feature-counts.json',counts)
    summary={'verdict':'worked' if worked else 'did not work','mode':mode,'product_commit':d.commit,
        'champion':champ,'rounds':times,'calls':len(attempts),'plans':len(entries),'short_entries':short,'tournament_calls':sum(t['calls'] for t in times),
        'entry_counts':counts,'entry_metrics':entry_metrics,'ledger':data.get('spend_daily',[]),'problem':problem,'synthetic':not d.live}
    errors=[r for r in events if any(word in r['kind'] for word in ('error','failed','failure','forfeit'))]
    d.write('errors.json',errors)
    d.write('summary.json',summary)
    d.write('result.md',summary['verdict']+'\n\n'+
        f"Product `{d.commit}`. {'Live OpenRouter' if d.live else 'OFFLINE synthetic rehearsal'}. Five entrants; default four elimination rounds; peer votes.\n\n"+
        '```json\n'+json.dumps(summary,indent=2)+'\n```\n\n'+
        'Evidence: `session.cast` records launch through quit; `index.json` maps screenshots to elapsed seconds; `actions.json` records inputs and launch settings. `report.md` is copied without changes from /save. `database.json` preserves full entries, events, attempts and ledger; `ballots.json` preserves scores, critiques and label mappings. OpenRouter key usage difference is in `openrouter-usage-delta.json`; concurrent use of this key can affect that difference.\n')
    return summary


def waiting_experience(events, timeline, origin):
    """Keep viewport wording separate from native outcomes that were not visible."""
    def footer(text):
        rows=text.splitlines()
        end=next((i for i,row in enumerate(rows) if row.lstrip('─━═ ').startswith('Input ·')),None)
        if end is None:return ''
        block=rows[max(0,end-12):end]
        while block and not block[-1].strip():block.pop()
        divider=max((i for i,row in enumerate(block) if '│' in row),default=-1)
        block=block[divider+1:]
        first=next((i for i,row in enumerate(block) if re.search(r'(?i)wait|trying again|retry|rate.limit|cool.?down|back.off|provider work.*elapsed',row)),None)
        if first is None:return ''
        while first>0 and block[first-1].strip():first-=1
        return '\n'.join(row.rstrip() for row in block[first:])
    notices=[];previous=''
    for frame in timeline:
        wording=footer(frame['text'])
        if wording and wording!=previous:
            notices.append({'cast_seconds':frame['since_launch_seconds'],'since_launch_seconds':frame['since_launch_seconds'],'text':wording})
        previous=wording
    forfeits=[]
    for event in events:
        if event['kind']!='tournament.entry':continue
        entry=event['payload'];outcome=entry['outcome']
        if outcome['status']!='forfeit':continue
        from datetime import datetime
        seconds=datetime.fromisoformat(event['accepted_at'].replace('Z','+00:00')).timestamp()-origin if origin is not None else None
        shown=[];related=[]
        for frame in timeline:
            if seconds is None or not seconds-1<=frame['since_launch_seconds']<=seconds+3:continue
            for row in frame['text'].splitlines():
                native=outcome.get('text','')
                actor=re.search(r'@'+re.escape(entry['entrant'])+r'\b',row)
                if (native and native in row) or (actor and 'forfeit' in row.lower()):
                    if row not in shown:shown.append(row)
                elif actor and re.search(r'(?i)failed|did not answer',row):
                    if row not in related:related.append(row)
        forfeits.append({'round':entry['round'],'entrant':entry['entrant'],'cast_seconds':seconds,
            'native_text':outcome.get('text',''),'visible_text':shown,'related_status_text':related})
    return {'waiting_notices':notices,'forfeits':forfeits}


def waiting_experience_markdown(experience):
    def at(seconds):
        return f'{int(seconds//60):02d}:{seconds%60:04.1f}' if seconds is not None else 'timestamp unavailable'
    def quote(text):return ['> '+line for line in text.splitlines()] if text else ['> (empty)']
    lines=['','## What the user saw while waiting','',
        'Cast timestamps are approximate. Wording and wrapping below come from captured terminal frames; repeated countdown changes are retained.','',
        '### Waiting notices','']
    if not experience['waiting_notices']:lines+=['No waiting notice was captured.']
    for notice in experience['waiting_notices']:
        lines+=['Cast '+at(notice['cast_seconds'])+':','',*quote(notice['text']),'']
    lines+=['','### Forfeits','']
    if not experience['forfeits']:lines+=['No entry forfeited.']
    for entry in experience['forfeits']:
        lines+=[f"Round {entry['round']} · @{entry['entrant']} · cast {at(entry['cast_seconds'])}:",'']
        if entry['visible_text']:lines+=['Captured screen text (verbatim):','',*quote('\n'.join(entry['visible_text'])),'']
        else:lines+=['No forfeit label or native forfeit text was visible in the captured viewport around this event.','']
        if entry['related_status_text']:lines+=['Related captured status text (verbatim):','',*quote('\n'.join(entry['related_status_text'])),'']
        lines+=['Native forfeit text (verbatim; this is not evidence that the viewport displayed it):','',*quote(entry['native_text']),'']
    return lines


def entry_stream_timings(data,network,primary=None):
    from datetime import datetime
    def at(value):return datetime.fromisoformat(value.replace('Z','+00:00')).timestamp()
    rows=[]
    for event in data.get('events',[]):
        if event['kind']!='tournament.entry':continue
        e=json.loads(event['payload'])
        if primary and e.get('contestId')!=primary:continue
        outcome=e['outcome']
        work=next((w for w in data.get('work',[]) if w['work_id']==e['workId']),None)
        calls=sorted([a for a in data.get('attempts',[]) if a['work_id']==e['workId']],key=lambda a:a['attempt'])
        if not calls:continue
        start=at(calls[0]['started_at']);published=at(event['accepted_at']);attempts=[];all_requests=[]
        for i,a in enumerate(calls):
            first=at(a['started_at']);last=at(a['ended_at']) if a.get('ended_at') else published
            upper=min(last+.01,at(calls[i+1]['started_at'])-.000001) if i+1<len(calls) else last+.01
            requests=[r for r in network if r.get('stream') and r.get('model')==a['model'] and first-.01<=r.get('received_at',r.get('queued_at',0))<=upper]
            all_requests+=requests
            entry={'attempt':a['attempt'],'started_at':a['started_at'],'ended_at':a.get('ended_at'),'outcome':a['outcome'],'seconds':last-first,'requests':requests}
            for key in ('first_body_byte_at','first_reasoning_output_at','first_visible_output_at','first_keepalive_at'):
                values=[r[key] for r in requests if r.get('status')==200 and r.get(key) is not None and r[key]<=last+.01]
                entry[key.replace('_at','_seconds')]=min(values)-first if values else None
            attempts.append(entry)
        last=max((at(a['ended_at']) for a in calls if a.get('ended_at')),default=published)
        row={'round':e['round'],'entrant':e['entrant'],'work_id':e['workId'],'status':outcome['status'],
             'started_at':calls[0]['started_at'],'accepted_at':event['accepted_at'],'total_to_native_entry_seconds':published-start,
             'attempt_span_seconds':last-start,'native_publication_delay_seconds':published-last,'attempts':attempts,
             'native_forfeit_text':outcome.get('text') if outcome['status']=='forfeit' else None,
             'native_reason_code':outcome.get('reasonCode'),'work_error':json.loads(work['error_json']) if work and work.get('error_json') else None}
        for key in ('first_body_byte_at','first_reasoning_output_at','first_visible_output_at','first_keepalive_at'):
            values=[r[key] for r in all_requests if r.get('status')==200 and r.get(key) is not None and r[key]<=last+.01]
            row[key.replace('_at','_seconds')]=min(values)-start if values else None
        rows.append(row)
    return rows


def render_result(out,summary):
    from datetime import datetime
    def read(name,default):
        p=out/name
        return json.loads(p.read_text()) if p.exists() else default
    data=read('database.json',{});network=read('network-requests.json',[])
    stream_times=entry_stream_timings(data,network,read('guided-flow.json',{}).get('primary_contest_id'))
    (out/'entry-stream-timings.json').write_text(json.dumps({'measurement':'Relay receipt/forwarding timestamps for HTTP-200 model streams; error-response bodies are not model output. No payload or private reasoning retained. First visible text is provider output, not proof the TUI displayed it. Missing means no observed output. Totals include retries/waits; native publication may follow attempt termination.','entries':stream_times},indent=2)+'\n')
    events=[{**r,'payload':json.loads(r['payload'])} for r in data.get('events',[])]
    cast=out/'session.cast';origin=None
    if cast.exists():
        with cast.open() as f:origin=json.loads(next(f)).get('timestamp')
    def timestamp(value):
        if not origin:return 'setup'
        seconds=(value if isinstance(value,(int,float)) else datetime.fromisoformat(value.replace('Z','+00:00')).timestamp())-origin
        return f'{int(seconds//60):02d}:{seconds%60:04.1f}' if seconds>=0 else 'setup'
    models=read('models.json',[])
    smallest_context=min((m.get('context_length',0) for m in models),default=0)
    lines=[summary['verdict'],'',f"Candidate `{summary['product_commit']}`; {'live OpenRouter' if not summary['synthetic'] else 'OFFLINE synthetic fixture'}. Real TUI, 160×55 terminal, five entrants, `@peers`, default four rounds. The five original entrants vote in every round, including after elimination.",'',
           '[Recording](session.cast) · [Video](session.mp4) · [GIF](session.gif) · [Native saved report](report.md) · [Models and prices](models.json) · [Ballots](ballots.json) · [Database evidence](database.json)','']
    lines+=['smallest context in roster: '+str(smallest_context),'']
    admission=read('native-preflight.json',{})
    if admission:
        quote=admission['estimate']
        lines += [f"Squad admission: estimated ${quote.get('estimatedUsd')}; reserved ${quote.get('reservedUsd')}; confirmation required={admission.get('confirmationRequired')}. Native step input bounds: `{json.dumps(admission['settings'].get('stepInputBounds',{}),sort_keys=True)}`. These are input bounds, not the full context requirement. [Native admission data](native-preflight.json).",'']
    champion=summary.get('champion')
    if champion:
        lines+=['| Place | Entrant | OpenRouter model |','|---:|---|---|']
        for p in champion['placements']:
            model=next((m['id'] for m in models if m['nick']==p['nick']),p['nick'])
            lines.append(f"| {p['placement']} | {p['nick']} | `{model}` |")
    else:lines+=['No champion or placements were committed.']
    lines+=['','| Round | Seconds, including native waits | Ledger calls |','|---:|---:|---:|']
    for row in summary['rounds']:lines.append(f"| {row['round']} | {row.get('seconds',0):.3f} | {row['calls']} |")
    total_calls=summary['calls'];contest_calls=summary.get('tournament_calls',sum(r['calls'] for r in summary['rounds']))
    chat=[r for r in network if r['path'].endswith('/chat/completions') and r.get('started_at')]
    start_times=sorted(r['started_at'] for r in chat)
    max_minute=max((sum(t<=u<t+60 for u in start_times) for t in start_times),default=0)
    lines+=['',f"Ledger: **{total_calls}** generation attempts total, **{contest_calls}** tournament attempts; other attempts are setup pings. Relay: **{len(chat)}** actual upstream completion starts, maximum **{max_minute}** in any rolling 60 seconds. [Request timings/statuses](network-requests.json).",
            '',f"Saved **{summary['plans']}** full native entries in `plans/`; ballots contain every collected score and critique.",'']
    ledger=summary['ledger'];spent=sum(x.get('spent_micros',0) for x in ledger)/1e6
    reserve=sum(x.get('reserved_micros',0) for x in ledger)/1e6
    unknown=sum(x.get('unknown_calls',0) for x in ledger)
    usage=read('openrouter-usage-delta.json',{})
    lines += [f"Cost: Squad spent **${spent:.6f}**, reserved **${reserve:.6f}**, unknown calls **{unknown}**. OpenRouter key usage difference: `{json.dumps(usage.get('difference_usd',{}),sort_keys=True)}` USD. This is a key-wide difference; concurrent use cannot be excluded. [Usage evidence](openrouter-usage-delta.json).",'']
    if summary.get('problem'):lines+=['Harness/application failure: '+summary['problem'],'']
    if summary.get('entry_metrics') is not None:
        lines+=['Entry checks: `'+json.dumps(summary['entry_counts'],sort_keys=True)+'`.','',
                '| Round | Entrant | Words | Real plan | Reminded | Did not answer | Cut off | Cast time |',
                '|---:|---|---:|---|---|---|---|---|']
        for e in summary['entry_metrics']:
            lines.append(f"| {e['round']} | {e['entrant']} | {e['words']} | {e['real_plan']} | {e['reminded']} | {e['labelled_did_not_answer']} | {e['labelled_cut_off']} | {timestamp(e['accepted_at'])} |")
    if stream_times:
        lines+=['','## Entry stream timing','',
            'Seconds from the first native attempt start. Activity refers to HTTP-200 model streams, including body bytes/keep-alives; error-response bodies are excluded. Visible means nonempty text, with private reasoning timed separately. A blank value means no observed output. [Per-attempt requests and exact native forfeit causes](entry-stream-timings.json).','',
            '| Round | Entrant | First 200-stream activity | First reasoning | First visible text | Attempt span | Total to entry | Outcome |',
            '|---:|---|---:|---:|---:|---:|---:|---|']
        def seconds(value):return '—' if value is None else f'{value:.3f}'
        for e in stream_times:
            lines.append(f"| {e['round']} | {e['entrant']} | {seconds(e['first_body_byte_seconds'])} | {seconds(e['first_reasoning_output_seconds'])} | {seconds(e['first_visible_output_seconds'])} | {seconds(e['attempt_span_seconds'])} | {seconds(e['total_to_native_entry_seconds'])} | {e['status']} |")

    lines+=['Observed errors and odd behavior:','']
    short=summary.get('short_entries',[])
    if short:
        lines+=['Short or acknowledgement-like entries are preserved verbatim. Completed entries here may acknowledge feedback without writing a revised plan; forfeits instead preserve provider failure text. A champion alone does not establish successful planning.','',
                '| Round | Entrant | Outcome | Words | Cast time (approx.) |','|---:|---|---|---:|---|']
        for s in short:
            event=next(e for e in events if e['seq']==s['event_seq'])
            lines.append(f"| {s['round']} | {s['entrant']} | {event['payload']['outcome']['status']} | {s['words']} | {timestamp(event['accepted_at'])} |")
        lines+=['','The matching full texts are in `plans/`, with event sequence numbers in [summary.json](summary.json).']
    long_entries=[]
    for event in events:
        if event['kind']=='tournament.entry' and event['payload']['outcome']['status']=='completed':
            payload=event['payload'];words=len(payload['outcome']['content'].split())
            if words>500:long_entries.append((payload['round'],payload['entrant'],words,timestamp(event['accepted_at'])))
    if long_entries:
        lines+=['','Entries above 500 words (word count alone does not establish truncation):','',
                '| Round | Entrant | Words | Cast time (approx.) |','|---:|---|---:|---|']
        for n,nick,words,when in long_entries:lines.append(f'| {n} | {nick} | {words} | {when} |')
    room=out/'04-room.txt'
    if room.exists() and ', judge' in room.read_text():
        lines+=['','The FREE header includes a separate `judge` alongside the five selected members, despite peer voting. This is a display oddity; the tournament setup still has five entrants. [Startup screenshot](04-room.png).']
    http_errors=[r for r in network if r.get('status',0)>=400 or r.get('error_type')]
    if http_errors:
        lines+=['','| HTTP/error | Model or endpoint | Evidence |','|---|---|---|']
        for r in http_errors:
            when=timestamp(r['started_at'])
            evidence='[setup picker](02-picker.png)' if when=='setup' else 'cast '+when
            lines.append(f"| {r.get('status',r.get('error_type'))} | `{r.get('model') or r['path']}` | {evidence}; network-requests.json |")
    failed_ballots=[(r['round'],b) for r in read('ballots.json',[]) for b in r.get('ballots',[]) if b.get('failure')]
    if failed_ballots:
        lines+=['','Ballots missing from the accepted vote totals:']
        for n,b in failed_ballots:
            ranking=next((e for e in events if e['kind']=='tournament.ranking' and e['payload']['round']==n),None)
            when=timestamp(ranking['accepted_at']) if ranking else 'see database'
            lines.append(f"- Round {n}, voter {b['voter']}: {b['failure']}. Cast {when}; full record in ballots.json.")
    repairs=data.get('judge_repairs',[])
    if repairs:
        lines+=['','Rejected ballot/judge outputs required repair (full rejected text and validation errors are preserved in ballots.json and database.json):','',
                '| Work | Attempt | Validation errors | Cast time (approx.) |','|---|---:|---|---|']
        for r in repairs:
            attempt=next((a for a in data.get('attempts',[]) if a['work_id']==r['work_id'] and a['attempt']==r['attempt']),None)
            when=timestamp(attempt['started_at']) if attempt else 'see database'
            lines.append(f"| `{r['work_id']}` | {r['attempt']} | `{r['validation_errors_json']}` | {when} |")
    work_errors=[w for w in data.get('work',[]) if w.get('error_json')]
    if work_errors:
        lines+=['','Native work failures:']
        for w in work_errors:lines.append(f"- {w['target']}, round {w.get('round')}: `{w['error_json']}`. See work ID `{w['work_id']}` in database.json and the matching cast phase.")
    for i,r in enumerate(chat):
        if r.get('status')==429:
            retry=next((n for n in chat[i+1:] if n.get('model')==r.get('model')),None)
            if retry:
                lines+=['',f"After 429 for `{r['model']}`, the next same-model request reached the relay {retry['queued_at']-r.get('ended_at',r['started_at']):.3f}s after the error finished; its upstream start was {retry['started_at']-r['started_at']:.3f}s after the failed upstream start. The relay adds no backoff or pacing; the next same-model request can be a retry or different work."]
    if not short and not http_errors and not work_errors and not summary.get('problem'):lines+=['No errors or short-entry anomalies observed.']
    timeline=read('tournament.timeline.json',[])
    experience=waiting_experience(events,timeline,origin)
    (out/'waiting-experience.json').write_text(json.dumps(experience,indent=2)+'\n')
    (out/'visible-waits.json').write_text(json.dumps(experience['waiting_notices'],indent=2)+'\n')
    lines+=waiting_experience_markdown(experience)
    room_text=room.read_text() if room.exists() else ''
    lines+=['',f"Free-room copy at startup: no-charge wording={'Free models: no charge' in room_text}; separate judge in header={', judge' in room_text.splitlines()[0] if room_text else None}."]
    recovery=read('native-report-recovery.json',{})
    if recovery.get('success'):
        lines=[line.replace('[Native saved report]', '[Native offline export]') for line in lines]
        lines+=['','The run stopped before the live /save follow-up. The linked native report is an unmodified offline CLI export, not evidence that /save was exercised. No model calls were made for recovery.']
    if not (out/'report.md').exists():
        lines=[line.replace('[Native saved report](report.md) · ','') for line in lines]
    lines+=['','Setup screenshots precede the recorded resumed launch. The cast runs from that launch through quit; credential entry is excluded. The relay observes timing/status and forwards immediately without pacing, cooldown holds or queued-request drops. All waiting is native. More than six requests to the same model in a rolling 60 seconds after its first 429 aborts the run as a product retry-loop fault. [Screen/cast timeline](tournament.timeline.json), [capture index](index.json), [inputs and launch settings](actions.json), [credential audit](secret-audit.json), [cleanup proof](cleanup.json).','',
            'Only the reusable harness belongs in git. This run, its brief, plans and recordings remain in private storage.']
    (out/'result.md').write_text('\n'.join(lines)+'\n')


def allocate_run(base, commit):
    """Reserve the next number atomically across dates, candidates and tiers."""
    import fcntl
    from datetime import datetime
    base.mkdir(parents=True,exist_ok=True,mode=0o700)
    with (base/'.run-number.lock').open('a') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX)
        numbers=[int(m[1]) for child in base.iterdir()
                 if child.is_dir() and (m:=re.match(r'^run-(\d+)-',child.name))]
        number=max(numbers,default=0)+1
        out=base/f"run-{number:02d}-{datetime.now().astimezone():%Y-%m-%d}-{commit[:8]}"
        out.mkdir(mode=0o700)
        (out/'run.json').write_text(json.dumps({'number':number,'product_commit':commit},indent=2)+'\n')
        return out


def artifact_prefix(out):
    match=re.match(r'^(run-\d+)-',out.parent.name)
    if not match or not re.fullmatch(r'(?:free|paid|paid-cheap|paid-flagship)(?:-(?:[2-9]|[1-9][0-9]+))?',out.name):
        raise ValueError('Expected a numbered run directory and a tournament tier')
    return match[1]+'-'+out.name


def render_video(out):
    """Encode the complete terminal GIF as a portable silent H.264 video."""
    sp.run(['ffmpeg','-hide_banner','-loglevel','error','-nostdin','-ignore_loop','1',
            '-i',str(out/'session.gif'),'-vf','pad=ceil(iw/2)*2:ceil(ih/2)*2',
            '-c:v','libx264','-preset','veryfast','-crf','23','-pix_fmt','yuv420p',
            '-movflags','+faststart','-threads','2',str(out/'session.mp4')],check=True)


def name_artifacts(out):
    """Rename portable artifacts without changing native report/entry bytes."""
    prefix=artifact_prefix(out)
    mapping={'session.cast':prefix+'.cast','session.mp4':prefix+'.mp4',
             'session.gif':prefix+'.gif','report.md':prefix+'-report.md',
             'result.md':prefix+'-result.md'}
    plans=out/'plans'
    for plan in plans.glob('round-*.md'):
        mapping[str(plan.relative_to(out))]='plans/'+prefix+'-'+plan.name
    for old,new in mapping.items():
        source=out/old;target=out/new
        if source.exists():
            if target.exists():raise FileExistsError('Refusing to overwrite '+str(target))
            source.rename(target)
    gif=out/(prefix+'.gif')
    if gif.exists() and gif.stat().st_size>=25_000_000:gif.unlink()
    result=out/(prefix+'-result.md')
    if result.exists():
        text=result.read_text()
        for old,new in sorted(mapping.items(),key=lambda item:len(item[0]),reverse=True):
            text=text.replace(old,new)
        if not gif.exists():text=text.replace('[GIF]('+prefix+'.gif) · ','')
        result.write_text(text)
    return prefix


def recover_native_report(d):
    """Export a partial contest without starting a room, pings or model calls."""
    if (d.out/'report.md').exists() or (d.out/(artifact_prefix(d.out)+'-report.md')).exists():return
    data=database(d)
    if not data.get('contests'):return
    contest=json.loads(data['contests'][-1]['state_json'])['contestId']
    dbs=list((d.state/'data').rglob('squad.db'))
    if not dbs:return
    db=dbs[0]
    if db.parent.parent.name!='sessions':
        d.write('native-report-recovery.json',{'success':False,'reason':'Cannot safely select an existing session root'});return
    # Passing a leaf session as --data-dir would treat it as a legacy root and
    # migrate it. Select its real root and explicit session instead.
    root=db.parent.parent.parent;session=db.parent.name
    command=[str(ROOT/'target/debug/squad'),'--env-file','/dev/null','--data-dir',str(root),
        '--resume',session,'--no-ping','--no-catalog-update','export','tournament',contest,'-o',str(d.out/'report.md')]
    result=sp.run(command,capture_output=True,text=True,timeout=20,
        env={'PATH':os.environ.get('PATH',ENV['PATH']),'HOME':str(d.state/'home'),'LANG':'C.UTF-8'})
    output=(result.stdout+result.stderr).replace(d.secret,'<REDACTED>');d.check_key(output)
    d.write('native-report-recovery.json',{'success':result.returncode==0,'kind':'offline_export',
        'shareable_save_available':False,'model_calls':0,'command':command,'output':output})


def run_one(args,mode):
    budget=5 if mode=='paid-cheap' else args.paid_budget
    label=mode+(f'-{args.attempt}' if getattr(args,'attempt',1)>1 else '')
    out=(args.out/label).resolve()
    if out.exists():raise RuntimeError('Refusing to overwrite existing run: '+str(out))
    out.mkdir(parents=True,mode=0o700)
    with tempfile.TemporaryDirectory(prefix='squad-tournament-') as temp:
        d=Driver(out,Path(temp),not args.offline)
        d.cap=str(budget) if mode!='free' else '0'
        d.retain_requests=getattr(args,'guided',False)
        if d.live:d.provider=LiveProvider(Path(temp),secret=d.secret)
        elif getattr(args,'guided',False):
            d.fixture_backend=d.provider;d.provider=LiveProvider(Path(temp),upstream=d.fixture_backend.url,secret=d.secret)
        chosen=[];problem=None;summary=None
        try:
            catalog=json.loads(urllib.request.urlopen('https://openrouter.ai/api/v1/models',timeout=30).read())['data'] if d.live else json.loads((ROOT/'crates/squad-agents/src/catalog/builtin-models.json').read_text())['data']
            d.write('catalog.json',{'source':'https://openrouter.ai/api/v1/models' if d.live else 'offline builtin fixture','fetched_at':__import__('datetime').datetime.now(__import__('datetime').timezone.utc).isoformat(),'data':catalog})
            if mode!='free':
                chosen=pick_paid_cheap(catalog) if mode=='paid-cheap' else pick_paid(catalog)
                d.write('models.json',chosen)
                forecast=paid_estimate(chosen,budget)
                if getattr(args,'guided',False):
                    spec=importlib.util.spec_from_file_location('guided_flow',Path(__file__).with_name('shoe-guided-flow.py'))
                    guided=importlib.util.module_from_spec(spec);spec.loader.exec_module(guided)
                    forecast=guided.forecast(chosen,forecast)
                estimate=forecast['usd']
                d.write('estimate.json',forecast)
                d.write('selection.json',{'tier':mode,'source':'live OpenRouter public catalog' if d.live else 'offline builtin fixture','features':[{'id':m['id'],'coverage':m.get('coverage',{})} for m in chosen],
                    'latency':'No generation probes; reasoning coverage is catalog-based, not a measured latency guarantee.'})
                if estimate>budget:raise RuntimeError(f'Conservative paid estimate ${estimate:.2f} exceeds the ${budget:.2f} {mode} cap; no paid calls made')
                d.cap=str(budget)
            if d.live:d.usage()
            d.launch();d.paste_secret();d.send('Enter')
            d.wait(lambda t:'Scan models before choosing' in t,timeout=30)
            d.shot('01-scan-consent');d.send('f')
            d.wait(lambda t:'Choose models' in t,timeout=120)
            d.shot('02-picker')
            if mode=='free':
                text=d.pane()
                rows=re.findall(r'\[([x ])\]\s+(\w+)\s+(FREE|PAID)\s+([^\n]+)',text)
                eligible=[nick for check,nick,kind,detail in rows if kind=='FREE' and '✓' in detail]
                if len(eligible)<5:raise RuntimeError('Fewer than five free models passed Squad ping; no retry loop')
                wanted=eligible[:5]
                for _ in range(30):d.tm('send-keys','-t','evidence','Up')
                for check,nick,kind,detail in rows:
                    d.send() # allow the focused detail to update
                    if (check=='x') != (nick in wanted):d.send('Space')
                    if nick in wanted:
                        detail=d.pane()
                        ids=[m for m in catalog if m['id'] in detail and float(m.get('pricing',{}).get('prompt',1))==0 and float(m.get('pricing',{}).get('completion',1))==0]
                        if not ids:raise RuntimeError('Selected model missing zero-price catalog match: '+nick)
                        m=max(ids,key=lambda m:len(m['id']))
                        if float(m.get('pricing',{}).get('request',0))!=0:raise RuntimeError('Nonzero per-request price')
                        chosen.append({'nick':nick,'id':m['id'],'pricing':m['pricing'],'context_length':model_context(m),'reason':f'Wizard-ranked successful free ping #{wanted.index(nick)+1}; preferred wizard quality ordering, verified live zero prompt/completion/request prices.'})
                    d.send('Down')
                d.shot('03-five-selected')
            d.send('Enter');d.wait(lambda t:'F1 help' in t,timeout=45)
            if mode!='free':
                # Save the key with the wizard, then configure a clean exact paid roster.
                d.send('C-c');time.sleep(.5)
                settings=d.state/'settings.conf'
                lines=[l for l in settings.read_text().splitlines() if not l.startswith(('SQUAD_MODEL_','SQUAD_JUDGE_MODEL=','SQUAD_JUDGE_FALLBACKS='))]
                lines += [f"SQUAD_MODEL_{m['nick'].upper()}={m['id']}" for m in chosen]
                lines += ['SQUAD_JUDGE_FALLBACKS='+','.join(m['nick'] for m in chosen[:2]),'SQUAD_JUDGE_MODEL='+chosen[0]['id'],'SQUAD_REASONING_EFFORT=medium','SQUAD_JUDGE_REASONING_EFFORT=medium']
                settings.write_text('\n'.join(lines)+'\n');settings.chmod(0o600)
                import shutil
                d.write('setup-database.json',database(d))
                shutil.rmtree(d.state/'data')
            else:d.send('C-c');time.sleep(.5)
            d.write('models.json',chosen)
            d.record=True;d.launch((['-r'] if mode=='free' else [])+(['--guided'] if getattr(args,'guided',False) else []))
            d.wait(lambda t:'F1 help' in t,timeout=180)
            d.shot('04-room')
            brief=args.prompt_file.read_text().rstrip('\n')
            d.start_watch('tournament')
            if getattr(args,'guided',False):
                spec=importlib.util.spec_from_file_location('guided_flow',Path(__file__).with_name('shoe-guided-flow.py'))
                guided=importlib.util.module_from_spec(spec);spec.loader.exec_module(guided)
                guided.run(d,args,chosen,database,submit)
                d.send('C-c');time.sleep(1)
                if d.live:d.usage(after=True)
            else:
                submitted_at=time.monotonic()
                submit(d,'@all $tournament '+brief+' @peers')
                last_round=None;last_screen_check=0;paid_confirmation_sent=False;last_usage_check=0
                while True:
                    d.check_retry_loop()
                    if time.monotonic()-last_screen_check>1:
                        if '[PROCESS EXIT' in d.pane():raise RuntimeError('Application exited before terminal tournament state')
                        screen=d.pane()
                        if 'DAILY_MAX_REACHED' in screen or 'reservation exceeds the remaining' in screen or 'Search charges have no documented per-request bound' in screen or ('Contest step does not fit the model context' in screen and not database(d).get('contests')):
                            problem='Squad admission refused the single tournament submission; no resubmission (see admission-refusal capture)'
                            d.shot('admission-refusal');d.write('admission-refusal.txt',screen)
                            break
                        if time.monotonic()-submitted_at>90 and not database(d).get('contests'):
                            problem='No tournament was admitted after the single submission'
                            d.shot('submission-result');d.write('submission-result.txt',screen)
                            break
                        last_screen_check=time.monotonic()
                    data=database(d)
                    contests=data.get('contests',[])
                    if contests:
                        state=json.loads(contests[-1]['state_json'])
                        if state.get('state') in ('COMPLETE','FAILED','STOPPED'):break
                        if mode!='free' and not paid_confirmation_sent and state.get('state')=='PREFLIGHT' and 'Y Confirm' in d.pane():
                            d.shot('paid-cost-confirmation');d.send('y');paid_confirmation_sent=True
                    attempts=data.get('attempts',[])
                    spent=sum(float(r.get('spent_micros',0))/1e6 for r in data.get('spend_daily',[]))
                    if mode!='free' and spent>budget:raise RuntimeError('Spend passed the configured paid cap')
                    if mode!='free' and d.live and time.monotonic()-last_usage_check>30:
                        last_usage_check=time.monotonic()
                        with contextlib.suppress(urllib.error.URLError):
                            delta=d.usage(after=True)
                            if delta.get('usage',0)>budget:raise RuntimeError('OpenRouter key usage difference passed the configured paid cap')
                    rounds=len(data.get('tournament_rounds',[]))
                    if rounds!=last_round:
                        print(json.dumps({'mode':mode,'round_records':rounds,'calls':len(attempts)}),flush=True);last_round=rounds
                    time.sleep(.05)
                # Keep the screen timeline through result/menu and local follow-ups.
                d.shot('05-terminal')
                if database(d).get('contests'):
                    d.send('Escape');submit(d,'/save');time.sleep(2);d.shot('06-saved')
                    saved=list((d.state/'home').glob('*.md'))
                    if len(saved)!=1:raise RuntimeError('Expected exactly one native saved report')
                    d.write('report.md',saved[0].read_text())
                else:d.write('report-unavailable.txt','Squad created no tournament, so no native tournament report is available. See refusal/submission capture.\n')
                d.send('Escape','C-c');time.sleep(1)
                if d.live:d.usage(after=True)
        except Exception as e:
            problem=str(e).replace(d.secret,'<REDACTED>');print(json.dumps({'error':problem}),flush=True)
            with contextlib.suppress(Exception):d.shot('error')
            with contextlib.suppress(Exception):d.send('Escape','C-c');time.sleep(1)
            if d.live and d.usage_before is not None:
                with contextlib.suppress(Exception):d.usage(after=True)
        finally:
            native_log=d.state/'data/logs/squad.jsonl'
            if native_log.exists():d.write('native-log.jsonl',native_log.read_text())
            guard=getattr(d.provider,'guard',None)
            if guard is not None and guard.fault:
                problem=guard.fault['text'];d.write('retry-loop.json',guard.fault)
            if problem:
                with contextlib.suppress(Exception):recover_native_report(d)
            summary=export_run(d,mode,chosen,problem)
            summary['tier']=mode;summary['mode']=label
            if getattr(args,'guided',False):
                flow=getattr(d,'guided_flow',{});summary['guided']=flow
                if not flow.get('completed'):summary['verdict']='did not work'
                if 'guided' in locals():guided.audit(out,flow,getattr(d.provider,'payloads',[]),database(d),args.prompt_file.read_text().rstrip('\n'))
            d.write('summary.json',summary)
            # Keep native SQLite state for an honest future resume after interruption.
            for source in (d.state/'data').rglob('squad.db'):
                target=out/'native-state'/source.relative_to(d.state/'data');target.parent.mkdir(parents=True,exist_ok=True)
                with contextlib.closing(sqlite3.connect(source)) as src, contextlib.closing(sqlite3.connect(target)) as dst:src.backup(dst)
                if d.secret.encode() in target.read_bytes() or d.secret[:8].encode() in target.read_bytes():
                    target.unlink();raise RuntimeError('Credential in native backup; deleted')
            d.close()
            cast=out/'session.cast'
            if cast.exists() and (d.secret[:8].encode() in cast.read_bytes() or b'sk-or-' in cast.read_bytes()):
                cast.unlink();raise RuntimeError('Cast contained key prefix: deleted')
            if cast.exists() and __import__('shutil').which('agg'):
                sp.run(['agg','--speed','4','--idle-time-limit','2',str(cast),str(out/'session.gif')],check=True)
                render_video(out)
            render_result(out,summary)
            if getattr(args,'guided',False) and (out/'guided-flow.json').exists() and (out/'followup-context-audit.json').exists():guided.report(out)
            name_artifacts(out)
            sp.run([sys.executable,str(Path(__file__).with_name('tournament-review-bundle.py')),str(out)],check=True)
            for path in (out/'review').glob('*.md'):d.check_key(path.read_text())
            d.check_key((out/'review/transcript.txt').read_text())
            print(json.dumps({'output':str(out),'summary':summary}),flush=True)
    return summary


def append_run_index(readme, out, summary, synthetic=False):
    """Insert into the run table even when explanatory notes follow it."""
    lines=readme.read_text().splitlines()
    headers=[(i,[cell.strip() for cell in line.strip('|').split('|')])
             for i,line in enumerate(lines) if line.startswith('|')]
    table=next(((i,cells) for i,cells in headers if cells[:2]==['Run','Date (Central)']),None)
    if table is None:
        table=next(((i,cells) for i,cells in headers if cells==['Date','Version','Tier','Verdict','Run']),None)
    mode=summary['mode'];tier=mode+(' (offline)' if synthetic else '')
    link=f"[{out.name}/{mode}]({out.name}/{mode}/{artifact_prefix(out/mode)}-result.md)"
    date=__import__('datetime').datetime.now().astimezone().isoformat()
    if table is None:
        lines+=['','## Runs','','| Run | Date (Central) | Candidate | Tier | Verdict | Placements | Ledger / actual calls | Ledger / OpenRouter cost | Report |',
                '|---|---|---|---|---|---|---|---|---|']
        table=(len(lines)-2,['Run','Date (Central)'])
    start,cells=table
    if cells[0]=='Date':
        values=[date,summary['product_commit'][:12],tier,summary['verdict'],link]
    else:
        def read(name,default):
            path=out/mode/name
            return json.loads(path.read_text()) if path.exists() else default
        match=re.match(r'run-(\d+)-(\d{4}-\d{2}-\d{2})-',out.name)
        placements=', '.join(p['nick'] for p in (summary.get('champion') or {}).get('placements',[])) or 'none'
        actual=sum(r['path'].endswith('/chat/completions') and bool(r.get('started_at'))
                   for r in read('network-requests.json',[]))
        ledger=sum(r.get('spent_micros',0) for r in summary.get('ledger',[]))/1e6
        usage=read('openrouter-usage-delta.json',{}).get('difference_usd',{}).get('usage')
        cost=f'${ledger:.6f} / '+(f'${usage:.9f} key-wide' if usage is not None else 'unavailable')
        values=[match[1] if match else out.name,match[2] if match else date,summary['product_commit'][:8],tier,
                summary['verdict'],placements,f"{summary['calls']} / {actual}",cost,link]
    end=start+1
    while end<len(lines) and lines[end].startswith('|'):end+=1
    lines.insert(end,'| '+' | '.join(values)+' |')
    readme.write_text('\n'.join(lines)+'\n')


def main():
    p=argparse.ArgumentParser(description='Recorded real TUI peer tournament; private brief and outputs stay outside git.')
    p.add_argument('mode',choices=['free','paid-cheap','paid-flagship','both'],help='both runs paid-cheap then free; flagship requires its explicit name');p.add_argument('--out',type=Path,required=True,help='Private run root; allocates run-NN-DATE-SHA automatically')
    p.add_argument('--guided',action='store_true',help='Drive startup, tournament, attack, Nancy, patch and free expert menus')
    p.add_argument('--expert-prompt-file',type=Path,help='Short private expert test prompt; defaults beside prompt-file as expert-prompt.txt')
    p.add_argument('--run-dir',type=Path,help='Append a separately numbered attempt to an existing run on the same candidate')
    p.add_argument('--attempt',type=int,default=1,help='Attempt suffix within an existing run; refuses existing output folders')
    p.add_argument('--prompt-file',type=Path,required=True);p.add_argument('--offline',action='store_true')
    p.add_argument('--paid-budget',type=float,help='Flagship cap, at most $50 (default $50); cheap/both cap is fixed at $5')
    args=p.parse_args();args.out=args.out.resolve();args.prompt_file=args.prompt_file.resolve()
    if args.out.is_relative_to(ROOT) or args.prompt_file.is_relative_to(ROOT):p.error('Outputs and prompt must be outside the public checkout')
    if args.mode in ('both','paid-cheap'):
        if args.paid_budget is not None and args.paid_budget!=5:p.error('paid-cheap/both has a fixed $5 cap; use paid-flagship only when explicitly requested')
        args.paid_budget=5
    else:args.paid_budget=50 if args.paid_budget is None else args.paid_budget
    if not math.isfinite(args.paid_budget) or not 0<args.paid_budget<=50:p.error('Paid budget must be positive and at most $50')
    if not args.prompt_file.is_file():p.error('Prompt file does not exist')
    args.expert_prompt_file=(args.expert_prompt_file or args.prompt_file.with_name('expert-prompt.txt')).resolve()
    if args.guided and args.mode in ('free','both') and not args.expert_prompt_file.is_file():p.error('Guided free needs a short private --expert-prompt-file')
    for cmd in ('asciinema','agg','ffmpeg','tmux','xterm','xdotool','import','tesseract'):
        if not __import__('shutil').which(cmd):p.error('Required tool missing: '+cmd)
    sp.run([sys.executable,str(Path(__file__).with_name('tournament-review-bundle.py')),'--check'],check=True)
    commit=BASE.run('git','-C',ROOT,'rev-parse','HEAD').strip()
    stamp=ROOT/'target/shoe-tournament-build.txt'
    if not stamp.exists() or stamp.read_text().strip()!=commit or not (ROOT/'target/debug/squad').exists():
        if BASE.run('hostname').strip()=='dev1':p.error('Build this candidate on dev2 or dev3 before running the harness')
        while int(next(l.split()[1] for l in Path('/proc/meminfo').read_text().splitlines() if l.startswith('MemAvailable:'))) < 12*1024*1024:
            print('Waiting for 12 GiB available before the four-job build',flush=True);time.sleep(30)
        sp.run(['cargo','build','-p','squad-cli','--bin','squad','--example','mock_openrouter'],cwd=ROOT,
               env={**os.environ,'CARGO_BUILD_JOBS':os.environ.get('CARGO_BUILD_JOBS','4')},check=True)
        stamp.write_text(commit+'\n')
    if args.attempt<1:p.error('Attempt must be positive')
    if args.run_dir:
        existing=args.run_dir.resolve()
        if existing.parent!=args.out or not (existing/'run.json').is_file():p.error('Existing run must be directly inside --out and contain run.json')
        if json.loads((existing/'run.json').read_text()).get('product_commit')!=commit:p.error('Existing run candidate differs from this checkout')
        args.out=existing
    else:
        if args.attempt!=1:p.error('--attempt requires --run-dir')
        args.out=allocate_run(args.out,commit)
    print(json.dumps({'run_directory':str(args.out)}),flush=True)
    summaries=[]
    for mode in (['paid-cheap','free'] if args.mode=='both' else [args.mode]):
        summary=run_one(args,mode);summaries.append(summary)
        readme=args.out.parent/'README.md'
        if not readme.exists():
            readme.write_text('# Recorded tournament regression test\n\nFive models write successive plans and vote on their peers; one entrant is eliminated in each of four default rounds. The private brief and all run artifacts remain outside the public repository. Free models use the wizard ranking among successful zero-price pings. paid-cheap selects five inexpensive makers with pricing/reasoning coverage and a fixed $5 cap. both runs paid-cheap then free. paid-flagship retains the five full flagships and must be named explicitly, only when requested; its cap is at most $50.\n\nThe runner builds the candidate with four Cargo jobs when HEAD changes. Pass the parent directory to --out; it atomically reserves run-NN-DATE-SHA across dates and candidates, using the same number for both tiers. Then run:\n\n```sh\nscripts/shoe-tournament-test.sh both --out /absolute/private/runs --prompt-file /absolute/private/prompt.txt\n```\n\nUse `free`, `paid-cheap` or explicitly requested `paid-flagship` for one tier, `--offline` for synthetic rehearsal. Requires tmux, X11 DISPLAY=:1, xterm, xdotool, ImageMagick, Tesseract, asciinema, agg and ffmpeg for portable recordings. Live credentials are read through `aigate-key openrouter`, stored only in a temporary wizard configuration, and deleted after cleanup. The recording starts at a fresh launch after setup, so no credential input is recorded. Screenshots cover setup. A loopback relay observes real HTTPS without delaying or dropping requests. Native backoff and Retry-After headers pass through. The only relay safety intervention aborts a run if one model receives more than six requests in a rolling 60 seconds after its first 429. The relay never records bodies or credentials; sanitized HTTP timings are in network-requests.json. Costs include a key-wide OpenRouter difference whose concurrent usage cannot be excluded. No harness retry loop.\n\n`run-NN-TIER-report.md` is the native saved report; plans and ballots come from the native database. `run-NN-TIER.cast`, `.mp4`, and a GIF under 25 MB use the same number. Plan files are `plans/run-NN-TIER-round-R-model.md`; the write-up is `run-NN-TIER-result.md`. `database.json`, `summary.json`, timeline and screenshots preserve evidence. A complete tournament with brief acknowledgement entries is marked **did not work**. New paid folders/file prefixes name paid-cheap or paid-flagship; historical paid folders are flagship evidence. Review bundles are generated for every tier.\n\n| Run | Date (Central) | Candidate | Tier | Verdict | Placements | Ledger / actual calls | Ledger / OpenRouter cost | Report |\n|---|---|---|---|---|---|---|---|---|\n')
        append_run_index(readme,args.out,summary,args.offline)
    if any(s['problem'] or (not args.offline and s['verdict']!='worked') for s in summaries):raise SystemExit(1)

if __name__=='__main__':main()
