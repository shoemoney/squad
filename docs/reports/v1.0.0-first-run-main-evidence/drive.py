"""Live ordinary binary in owned tmux; screen capture never logs credentials.

No model, provider, config, fixture, data-dir or budget overrides. Control over
private Unix socket. SQLite checkpoints retain rejected replies and diagnostics.
"""
import pathlib as P, subprocess as S, socket, json, os, time, threading
import sqlite3, contextlib, hashlib, math, datetime as D
import shutil
from PIL import Image, ImageDraw, ImageFont

OUT=P.Path(__file__).resolve().parent
BASE=P.Path('/home/shoemoney/.t3/scratch/first-run-main')
HOME=BASE/'home';WORK=BASE/'work';WORK.mkdir(exist_ok=True)
BIN=HOME/'.local/bin/squad';SOCK=str(BASE/'control.sock');TM='squad-first-run-main'
KEY=S.check_output(['aigate-key','openrouter'],text=True).strip()
assert KEY and '\n' not in KEY
lock=threading.RLock();alive=False;done=False;size=(80,24);counter=0
started=time.monotonic();last='';last_frame=0;last_cp=0;checks=0;launches=0
if (OUT/'recorder-reconnect.json').exists():
    reconnect=json.loads((OUT/'recorder-reconnect.json').read_text())
    counter=reconnect['counter'];launches=reconnect['launches'];checks=reconnect['checks']
    started=time.monotonic()-(time.time()-reconnect['started_epoch']);alive=True
font=ImageFont.truetype('/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf',14)

def clean(s):
    assert KEY not in s and ('sk-'+'or-') not in s,'Secret refused by capture guard'
    return s
def save(p,obj):
    text=clean(json.dumps(obj,indent=2) if not isinstance(obj,str) else obj)
    p.write_text(text)
def tm(*args,input=None):
    return S.check_output(['tmux','-L',TM,*args],text=True,input=input,stderr=S.DEVNULL)
def log(kind,**data):
    with (OUT/'actions.jsonl').open('a') as f:
        f.write(clean(json.dumps(dict(t=round(time.monotonic()-started,3),utc=D.datetime.now(D.timezone.utc).isoformat(),kind=kind,**data)))+'\n')
        f.flush();os.fsync(f.fileno())
def body():return clean(tm('capture-pane','-p','-t','run'))
def capture(label,png=True):
    global counter
    counter+=1;stem=OUT/f'{counter:04d}-{label}-{size[0]}x{size[1]}'
    text=body();save(stem.with_suffix('.txt'),text)
    save(stem.with_suffix('.ansi'),tm('capture-pane','-p','-e','-t','run'))
    if png:
        im=Image.new('RGB',(size[0]*9,size[1]*18+25),'#10141c');d=ImageDraw.Draw(im)
        d.text((2,1),'RASTERISED REAL TMUX PTY — '+label,font=font,fill='white')
        for y,line in enumerate(text.splitlines()):d.text((0,25+y*18),line,font=font,fill='#e5e9f0')
        im.save(stem.with_suffix('.png'))
    log('capture',path=stem.name,size=size)
    return text
def resize(w,h):
    global size
    tm('resize-window','-t','run','-x',str(w),'-y',str(h));size=(w,h);time.sleep(.25)
def input_key(k):tm('send-keys','-t','run',k)
def input_text(s):
    clean(s);tm('load-buffer','-b','input','-',input=s);tm('paste-buffer','-d','-b','input','-t','run')
def isolated(source):
    """Never open SQLite against the running app's files. Copy live fds first."""
    folder=BASE/'isolated'/str(hashlib.sha256(str(source).encode()).hexdigest()[:12]);folder.mkdir(parents=True,exist_ok=True)
    for p in folder.iterdir():p.unlink()
    shutil.copyfile(source,folder/source.name)
    found=set()
    try:
        pid=int(tm('display-message','-p','-t','run','#{pane_pid}').strip())
        for fd in P.Path(f'/proc/{pid}/fd').iterdir():
            try:target=os.readlink(fd).removesuffix(' (deleted)')
            except OSError:continue
            if target in [str(source)+'-wal',str(source)+'-shm']:
                shutil.copyfile(fd,folder/P.Path(target).name);found.add(P.Path(target).name)
    except (S.CalledProcessError,ValueError):pass
    for suffix in ['-wal','-shm']:
        p=P.Path(str(source)+suffix)
        if p.exists() and p.name not in found:shutil.copyfile(p,folder/p.name)
    return folder/source.name
def checkpoint(label):
    folder=OUT/'checkpoints'/f'{counter:04d}-{label}';folder.mkdir(parents=True,exist_ok=True)
    for source in HOME.rglob('*.db'):
        dest=folder/source.relative_to(HOME);dest.parent.mkdir(parents=True,exist_ok=True)
        try:
            db=sqlite3.connect(isolated(source),timeout=.2)
            backup=sqlite3.connect(dest);db.backup(backup);backup.close();db.close()
        except sqlite3.Error as e:log('checkpoint-error',path=str(source.relative_to(HOME)),error=str(e))
    results=folder/'working-results';results.mkdir(exist_ok=True)
    for p in WORK.glob('*.md'):save(results/p.name,p.read_text())
    log('checkpoint',path=str(folder.relative_to(OUT)))
def accounting():
    # Count actual durable physical sends, plus legacy attempts with no matching
    # physical row. Never sum both representations of the same generation.
    total=4;dbs=[];receipt_bound=0
    for p in HOME.rglob('squad.db'):
        db=sqlite3.connect(isolated(p),timeout=.2);db.row_factory=sqlite3.Row
        tables={r[0] for r in db.execute("select name from sqlite_master where type='table'")}
        starts=[dict(r) for r in db.execute('select * from admission_starts')] if 'admission_starts' in tables else []
        attempts=[dict(r) for r in db.execute('select * from attempts')]
        linked={(s.get('generation_work_id') or s.get('work_id'),s.get('generation_attempt') or s.get('attempt')) for s in starts if s.get('sent_at')}
        physical=[s for s in starts if s.get('sent_at')]
        unlinked=[a for a in attempts if (a['work_id'],a['attempt']) not in linked]
        count=len(physical)+len(unlinked);total+=count
        missing={};known={}
        for created,raw in db.execute("select created_at,payload from events where kind='usage.record' order by seq"):
            r=json.loads(raw);ident=(r.get('workId'),r.get('attempt'));u=r.get('usage') or {}
            if r.get('endedAt') and r.get('providerRequestId') and u.get('costUsd') is None:missing.setdefault(ident,D.datetime.fromisoformat(r['endedAt'].replace('Z','+00:00')))
            if u.get('costUsd') is not None or (r.get('providerMetadata') or {}).get('authoritative_cost_usd') is not None:known.setdefault(ident,D.datetime.fromisoformat(created))
        receipts=[]
        for ident,began in missing.items():
            end=known.get(ident,D.datetime.now(D.timezone.utc));bound=math.ceil(max(0,(end-began).total_seconds())/5)+3
            receipt_bound+=bound;receipts.append({'work':ident,'upper':bound,'settled':ident in known})
        dbs.append({'path':str(p.relative_to(HOME)),'physical_sends':physical,'unlinked_attempts':unlinked,
            'logical_attempts':attempts,'counted_requests':count,'delayed_receipts':receipts,
            'spend':[dict(r) for r in db.execute('select * from spend_daily')],
            'quick_check':db.execute('pragma quick_check').fetchone()[0]})
        db.close()
    # Reserve catalog/key HTTP slots, including up to3 resolver tries per open.
    metadata=4+checks+4+launches*3
    return dict(provider_model_requests=total,metadata_GET_upper=metadata,
        receipt_GET_upper=receipt_bound,provider_HTTP_upper=total+metadata+receipt_bound,
        prior_wrong_binary_paid_requests=4,hard_cap=200,stop_at_HTTP_upper=185,databases=dbs)

def watch():
    global alive,last,last_frame,last_cp
    while not done:
        with lock:
            if alive:
                try:
                    text=body()
                    if text!=last and time.monotonic()-last_frame>.3:
                        with (OUT/'frames.jsonl').open('a') as f:
                            f.write(clean(json.dumps({'t':round(time.monotonic()-started,3),'size':size,'screen':text}))+'\n');f.flush()
                        last=text;last_frame=time.monotonic()
                    status=tm('display-message','-p','-t','run','#{pane_dead}:#{pane_dead_status}').strip()
                    if status.startswith('1:'):alive=False;log('exit',status=status)
                    a=accounting();save(OUT/'accounting.json',a)
                    if a['provider_HTTP_upper']>=185 and not (OUT/'guard-stop.json').exists():
                        capture('request-guard');save(OUT/'guard-stop.json',a);input_key('C-c');log('request-guard-stop')
                    if time.monotonic()-last_cp>30:checkpoint('periodic');last_cp=time.monotonic()
                except Exception as e:log('watch-error',type=type(e).__name__,error=str(e))
        time.sleep(.3)

def dispatch(c):
    global alive,done,checks,launches
    op=c['op']
    if op=='launch':
        launches+=1;resume=c.get('resume',False)
        env={'HOME':str(HOME),'PATH':str(HOME/'.local/bin')+':/usr/bin:/bin','TERM':'xterm-256color','LANG':'C.UTF-8','OPENROUTER_API_KEY':KEY}
        if launches==1:
            S.check_call(['tmux','-L',TM,'-f','/dev/null','new-session','-d','-s','run','-x',str(size[0]),'-y',str(size[1]),'-c',str(WORK),'sleep','86400'],env=env)
            tm('set-option','-g','status','off');tm('set-option','-g','remain-on-exit','on')
        cmd=['squad']+(['-r'] if resume else [])
        # Multiple argv makes tmux exec directly; a single command invokes the
        # user's shell, which can replace PATH and select a different Squad.
        tm('respawn-pane','-k','-t','run','-c',str(WORK),'/usr/bin/env',
            'HOME='+str(HOME),'PATH='+env['PATH'],'TERM='+env['TERM'],'LANG='+env['LANG'],*cmd);alive=True
        time.sleep(.2)
        pane_pid=int(tm('display-message','-p','-t','run','#{pane_pid}').strip())
        executable=os.readlink('/proc/'+str(pane_pid)+'/exe')
        if executable!=str(BIN):
            input_key('C-c');raise RuntimeError('Wrong executable: '+executable)
        log('executable-verified',pid=pane_pid,executable=executable,sha256=hashlib.sha256(BIN.read_bytes()).hexdigest())
        log('launch',command=cmd,environment={'HOME':str(HOME),'PATH':env['PATH'],'TERM':env['TERM'],'LANG':env['LANG'],'OPENROUTER_API_KEY':'[in-memory environment credential]'},resume=resume)
        return 'launched'
    if op=='status':return {'alive':alive,'screen':body()}
    if op=='shot':return capture(c['label'])
    if op=='resize':resize(c['w'],c['h']);return capture(c['label'])
    if op=='help_pair':
        reports=[]
        for w,h in [(80,24),(120,36)]:
            resize(w,h);before=capture(c['label']+'-before-help');input_key('F1');time.sleep(.2)
            help_text=capture(c['label']+'-help');input_key('Escape');time.sleep(.2)
            after=capture(c['label']+'-after-help')
            reports.append(dict(size=[w,h],help_changed=before!=help_text,restored_exactly=before==after))
        resize(80,24);checkpoint(c['label']);log('help-check',label=c['label'],results=reports)
        return reports
    if op=='send':
        capture(c['label']+'-before');checkpoint(c['label'])
        if c.get('validation'):checks+=1
        if 'key' in c:input_key(c['key']);log('key',key=c['key'],label=c['label'])
        else:input_text(c['text']);log('text',text=c['text'],label=c['label'])
        return 'sent'
    if op=='checkpoint':checkpoint(c['label']);return accounting()
    if op=='finish':
        if alive:raise ValueError('Quit app before cleanup')
        checkpoint('final');a=accounting();save(OUT/'accounting.json',a)
        meta=[]
        for p in HOME.rglob('.env'):
            s=p.stat();meta.append(dict(path=str(p.relative_to(HOME)),mode=oct(s.st_mode&0o777),uid=s.st_uid,owner=os.getuid(),contents_read=False))
        save(OUT/'credential-metadata.json',meta)
        with contextlib.suppress(S.CalledProcessError):tm('kill-server')
        done=True;return a
    raise ValueError(op)

threading.Thread(target=watch,daemon=True).start()
sock=socket.socket(socket.AF_UNIX)
if P.Path(SOCK).exists():P.Path(SOCK).unlink()
sock.bind(SOCK);os.chmod(SOCK,0o600);sock.listen();print('driver ready',flush=True)
while not done:
    conn,_=sock.accept()
    try:
        c=json.loads(conn.recv(65536))
        with lock:r=dispatch(c)
        conn.sendall(clean(json.dumps(r)).encode())
    except Exception as e:conn.sendall(json.dumps({'error':str(e)}).encode())
    finally:conn.close()
sock.close();os.unlink(SOCK)
