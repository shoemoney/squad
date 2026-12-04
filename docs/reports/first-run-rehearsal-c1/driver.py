"""Real release PTY, empty HOME/work, screen-only capture; no input secrets logged.

Use a private Unix socket to issue JSON start/send/shot/typed_key/status/finish.
No provider URL, model, judge, config, data-dir, or env-file overrides.
"""
import os, sys, json, time, socket, subprocess, pty, fcntl, termios, struct
import threading, sqlite3, pathlib, hashlib, gzip, shutil, signal
import contextlib
from types import SimpleNamespace
import pyte
from PIL import Image, ImageDraw, ImageFont

ROOT = pathlib.Path(__file__).resolve().parent
SCRATCH = pathlib.Path('/home/shoemoney/.t3/scratch/first-run-rehearsal-c1')
BINARY = SCRATCH / 'bin/squad'
SOCKET = str(SCRATCH / 'control.sock')
key = subprocess.check_output(['aigate-key', 'openrouter'], text=True).strip()
assert key and '\n' not in key
runs = {}; active = None; stop = False
for launch_dir in ROOT.iterdir():
    base=SCRATCH/launch_dir.name
    launches=sorted(launch_dir.glob('launch-*.json')) if launch_dir.is_dir() else []
    if not launches or not base.is_dir():continue
    original=json.loads(launches[0].read_text())
    began=time.monotonic()-(time.time()-time.mktime(time.strptime(original['started_utc'],'%Y-%m-%dT%H:%M:%SZ'))+time.timezone)
    numbers=[int(p.name.split('-')[0]) for p in launch_dir.glob('*.txt') if p.name.split('-')[0].isdigit()]
    actions=[json.loads(l) for l in (launch_dir/'actions.jsonl').read_text().splitlines()] if (launch_dir/'actions.jsonl').exists() else []
    runs[launch_dir.name]={'name':launch_dir.name,'base':base,'out':launch_dir,'w':original['size'][0],'h':original['size'][1],
        'began':began,'n':max(numbers,default=0),'validations':sum(a.get('label') in ['check-environment-key','check-typed-key','check-key-at-120x36'] for a in actions),
        'socket':'first-run-c1-'+launch_dir.name,'alive':False,'frames':None}
lock = threading.RLock()

def safe(text):
    text = text.replace(key, '[REDACTED]')
    if ('sk-'+'or-') in text:
        raise RuntimeError('Credential prefix refused by capture guard')
    return text

def write(path, value):
    path.write_text(safe(json.dumps(value, indent=2) if not isinstance(value,str) else value))

def accounts():
    result = {}; total = 0
    for name, run in runs.items():
        databases = []
        for p in run['base'].rglob('*.db'):
            try:
                db = sqlite3.connect(f'file:{p}?mode=ro', uri=True, timeout=.2)
                tables = {x[0] for x in db.execute("select name from sqlite_master where type='table'")}
                item = {'path': str(p.relative_to(run['base']))}
                if 'attempts' in tables:
                    db.row_factory = sqlite3.Row
                    item['attempts'] = [dict(r) for r in db.execute('select work_id,attempt,model,started_at,ended_at,outcome,reported_cost_micros,unresolved from attempts')]
                    total += len(item['attempts'])
                if 'spend_daily' in tables:
                    item['spend'] = [dict(zip([x[0] for x in c.description],r)) for c in [db.execute('select * from spend_daily')] for r in c]
                item['quick_check'] = db.execute('pragma quick_check').fetchone()[0]
                databases.append(item); db.close()
            except sqlite3.Error:
                continue
        result[name] = {'databases': databases, 'elapsed_seconds':round(time.monotonic()-run['began'],2), 'validation_actions':run['validations']}
    result['generation_attempts'] = total
    # Stop well below the cap, reserving forty slots for metadata/key requests
    # and concurrent requests already being recorded by the app.
    result['attempt_stop_threshold'] = 160
    return result

def shot(run, label, image=True):
    run['screen'].display=tm(run,'capture-pane','-p','-t','run').splitlines()
    run['n'] += 1
    stem = run['out'] / f"{run['n']:03d}-{label}"
    text = safe('\n'.join(run['screen'].display)+'\n')
    stem.with_suffix('.txt').write_text(text)
    if image:
        im=Image.new('RGB',(run['w']*9,run['h']*18+25),'#10141c')
        d=ImageDraw.Draw(im); font=ImageFont.truetype('/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf',14)
        d.text((3,1),'RASTERISED REAL PTY — '+run['name'],font=font,fill='white')
        for y,line in enumerate(text.splitlines()): d.text((0,25+y*18),line,font=font,fill='#e5e9f0')
        im.save(stem.with_suffix('.png'))
    return text

def tm(run,*args,input=None):
    return subprocess.check_output(['/usr/bin/tmux','-L',run['socket'],*args],input=input,text=True,stderr=subprocess.DEVNULL)

def launch(name,w,h,envkey=False,setup=False,restart=False):
    global active
    if not restart:
        base = SCRATCH / name; base.mkdir(); (base/'home').mkdir(); (base/'work').mkdir()
        out=ROOT/name; out.mkdir()
        run={'name':name,'base':base,'out':out,'w':w,'h':h,'n':0,'began':time.monotonic(),'validations':0}
        runs[name]=run
    else: run=runs[name]
    screen=SimpleNamespace(display=['']*h)
    env={'PATH':'/usr/bin:/bin','HOME':str(run['base']/'home'),'TERM':'xterm-256color','LANG':'C.UTF-8'}
    if envkey: env['OPENROUTER_API_KEY']=key
    run['socket']='first-run-c1-'+name
    if not restart:
        subprocess.check_call(['/usr/bin/tmux','-L',run['socket'],'-f','/dev/null','new-session','-d','-s','run','-x',str(w),'-y',str(h),'-c',str(run['base']/'work'),'sleep','86400'],env=env)
        tm(run,'set-option','-g','status','off');tm(run,'set-option','-g','remain-on-exit','on')
    if restart:
        try:tm(run,'list-sessions')
        except subprocess.CalledProcessError:
            subprocess.check_call(['/usr/bin/tmux','-L',run['socket'],'-f','/dev/null','new-session','-d','-s','run','-x',str(w),'-y',str(h),'-c',str(run['base']/'work'),'sleep','86400'],env=env)
            tm(run,'set-option','-g','status','off');tm(run,'set-option','-g','remain-on-exit','on')
    tm(run,'respawn-pane','-k','-t','run','-c',str(run['base']/'work'),str(BINARY),*(['setup'] if setup else []),*(['-r'] if restart and name=='A-80x24' else []))
    run.update(w=w,h=h)
    run.update(screen=screen,alive=True,last='',last_frame=0)
    run['frames']=gzip.open(run['out']/f"frames-{int(time.time())}.jsonl.gz",'wt')
    active=run
    write(run['out']/f"launch-{int(time.time())}.json",dict(binary=str(BINARY),args=(['setup'] if setup else [])+(['-r'] if restart and name=='A-80x24' else []),env={k:('[in-memory credential]' if k=='OPENROUTER_API_KEY' else v) for k,v in env.items()},size=[w,h],fresh=not restart,started_utc=time.strftime('%Y-%m-%dT%H:%M:%SZ',time.gmtime())))
    return 'launched'

def reader():
    last_accounting=0
    while not stop:
        with lock:
            for run in runs.values():
                if not run.get('alive'): continue
                try:
                    run['screen'].display=tm(run,'capture-pane','-p','-t','run').splitlines()
                    dead=tm(run,'display-message','-p','-t','run','#{pane_dead}:#{pane_dead_status}').strip()
                    if dead.startswith('1:'):
                        run['alive']=False;write(run['out']/'exit.json',{'tmux_pane':dead,'elapsed_seconds':round(time.monotonic()-run['began'],3)})
                except subprocess.CalledProcessError: run['alive']=False
                text=safe('\n'.join(run['screen'].display))
                if text!=run['last'] and time.monotonic()-run['last_frame']>.2:
                    run['frames'].write(json.dumps({'t':round(time.monotonic()-run['began'],3),'screen':text})+'\n');run['frames'].flush()
                    run['last']=text;run['last_frame']=time.monotonic()
            if time.monotonic()-last_accounting>0.25:
                last_accounting=time.monotonic()
                audit=accounts()
                if audit['generation_attempts']>=160:
                    write(ROOT/'request-guard-stop.json',audit)
                    for r in runs.values():
                        if r.get('alive'):
                            shot(r,'request-guard-stop')
                            tm(r,'send-keys','-t','run','C-c')
                            r['alive']=False
        time.sleep(.025)

def dispatch(c):
    global active, stop
    op=c['op']
    if op=='start': return launch(c['name'],c['w'],c['h'],c.get('envkey',False),c.get('setup',False),c.get('restart',False))
    if op=='select': active=runs[c['name']]; return 'selected'
    if op=='accounting':
        a=accounts();write(ROOT/'accounting.json',a);return a
    if op=='status': return {'alive':active['alive'],'screen':'\n'.join(active['screen'].display)}
    if op=='shot': return shot(active,c['label'])
    if op in ('send','typed_key'):
        before=shot(active,c.get('label','before-input'))
        value=key if op=='typed_key' else c['text']
        if op=='typed_key': assert 'key' in before.lower()
        if value in ('\r','\x1b','\x03'):
            tm(active,'send-keys','-t','run',{'\r':'Enter','\x1b':'Escape','\x03':'C-c'}[value])
        else:
            tm(active,'load-buffer','-b','private-input','-',input=value)
            tm(active,'paste-buffer','-d','-b','private-input','-t','run')
        with (active['out']/'actions.jsonl').open('a') as f:
            f.write(json.dumps({'t':round(time.monotonic()-active['began'],3),'input':'[private typed key]' if op=='typed_key' else value,'label':c.get('label','')})+'\n')
        if c.get('validation'): active['validations']+=1
        return 'sent'
    if op=='finish':
        a=accounts();write(ROOT/'accounting.json',a)
        for name,r in runs.items():
            with contextlib.suppress(subprocess.CalledProcessError):tm(r,'kill-server')
            if r.get('frames'):r['frames'].close()
            outputs=r['out']/'saved';outputs.mkdir(exist_ok=True)
            for p in (r['base']/'work').glob('*.md'): shutil.copyfile(p,outputs/p.name)
            metadata=[]
            for p in r['base'].rglob('.env'):
                s=p.stat();metadata.append({'path':str(p.relative_to(r['base'])),'mode':oct(s.st_mode&0o777),'uid':s.st_uid,'current_uid':os.getuid(),'contents_read':False})
            write(r['out']/'credential-metadata.json',metadata)
            shutil.rmtree(r['base'])
        stop=True;return 'finished, homes removed'
    raise ValueError(op)

threading.Thread(target=reader,daemon=True).start()
sock=socket.socket(socket.AF_UNIX)
if pathlib.Path(SOCKET).exists():pathlib.Path(SOCKET).unlink()
sock.bind(SOCKET);os.chmod(SOCKET,0o600);sock.listen()
print('driver ready',flush=True)
while not stop:
    conn,_=sock.accept()
    try:
        c=json.loads(conn.recv(65536));
        with lock: result=dispatch(c)
        conn.sendall(safe(json.dumps(result)).encode())
    except Exception as e: conn.sendall(json.dumps({'error':str(e)}).encode())
    finally: conn.close()
sock.close();os.unlink(SOCKET)
