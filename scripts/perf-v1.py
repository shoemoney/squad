#!/usr/bin/env python3
"""Offline release measurements using the review kit's owned fixture and tmux.
Run with the review-kit Python dependencies (pyte/Pillow); no native captures.
"""
import hashlib, json, os, shlex, sqlite3, subprocess as sp, sys, time
from pathlib import Path
from datetime import datetime
sys.path.insert(0,str(Path(__file__).resolve().parent/'review-kit/v2'))
from harness import Run
from transcript import squad_session

binary=Path(sys.argv[1]).resolve(); out=Path(sys.argv[2]).resolve(); out.mkdir()
measurements=[]
def host_context():
    return dict(observed_at=datetime.now().astimezone().isoformat(),load=os.getloadavg(),ci_worker=sp.run(['pgrep','-x','Runner.Worker'],stdout=sp.DEVNULL,stderr=sp.DEVNULL).returncode==0)
def require_no_ci(stage):
    context=host_context()
    with (out/'host-checks.jsonl').open('a') as f:
        f.write(json.dumps(dict(stage=stage,uptime=sp.check_output(['uptime'],text=True).strip(),**context))+'\n')
    if context['ci_worker']: raise RuntimeError('CI job is active; preserve this run and repeat timings in a new directory when idle')
(out/'manifest.json').write_text(json.dumps(dict(binary=str(binary),sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),bytes=binary.stat().st_size,source=sp.check_output(['git','rev-parse','HEAD'],text=True).strip(),machine=os.uname().nodename,load=os.getloadavg(),dirty=bool(sp.check_output(['git','status','--porcelain'],text=True).strip())),indent=2))
def emit(**row):
    row.update(host_context())
    measurements.append(row); (out/'measurements.json').write_text(json.dumps(measurements,indent=2)); print(json.dumps(row),flush=True)
    if row['ci_worker']: raise RuntimeError('CI started during this measurement; repeat this run when idle')
def frames(r):
    p=r.out/'frames.jsonl'; return p.read_text().splitlines() if p.exists() else []
def ps(r,field): return sp.check_output(['ps','-p',str(r.pid),'-o',field+'='],text=True).strip()
def cpu(r):
    parts=ps(r,'time').replace('-',':').split(':'); value=0
    for part in parts: value=value*60+float(part)
    return value
def precise_cpu(pid):
    # macOS SDK: sys/proc_info.h, PROC_PIDTASKINFO (4), six uint64s + 12 int32s.
    # The optional all-eight probe validates its units against process_time first.
    import ctypes
    if not hasattr(precise_cpu,'lib'):
        if sys.platform!='darwin': raise RuntimeError('precise active-window probe requires macOS')
        class TaskInfo(ctypes.Structure):
            _fields_=[(n,ctypes.c_uint64) for n in ('virtual','resident','user','system','threads_user','threads_system')]+[('counters',ctypes.c_int32*12)]
        precise_cpu.Info=TaskInfo
        precise_cpu.lib=ctypes.CDLL('/usr/lib/libproc.dylib')
        precise_cpu.lib.proc_pidinfo.argtypes=[ctypes.c_int,ctypes.c_int,ctypes.c_uint64,ctypes.c_void_p,ctypes.c_int]
        precise_cpu.lib.proc_pidinfo.restype=ctypes.c_int
        class Timebase(ctypes.Structure):
            _fields_=[('numer',ctypes.c_uint32),('denom',ctypes.c_uint32)]
        system=ctypes.CDLL('/usr/lib/libSystem.B.dylib')
        system.mach_timebase_info.argtypes=[ctypes.c_void_p]
        system.mach_timebase_info.restype=ctypes.c_int
        base=Timebase()
        if system.mach_timebase_info(ctypes.byref(base))!=0 or base.denom==0: raise RuntimeError('Mach timebase unavailable')
        precise_cpu.seconds_per_tick=base.numer/base.denom/1e9
    info=precise_cpu.Info(); size=ctypes.sizeof(info)
    if precise_cpu.lib.proc_pidinfo(pid,4,0,ctypes.byref(info),size)!=size: raise RuntimeError('proc_pidinfo failed')
    return (info.user+info.system)*precise_cpu.seconds_per_tick

def idle(r,label,seconds=2):
    require_no_ci('idle-'+label)
    before=cpu(r); n=len(frames(r)); start=time.monotonic(); time.sleep(seconds)
    emit(metric='idle',screen=label,cpu_percent=round(100*(cpu(r)-before)/(time.monotonic()-start),3),draws=len(frames(r))-n,rss_kib=int(ps(r,'rss')))
class MeasuredRun(Run):
    def launch(self,resume=False,extra_args=()):
        require_no_ci('launch-'+self.out.name)
        self.env['SQUAD_REVIEW_FRAMES']=str(self.out/'frames.jsonl')
        self.env['COLORFGBG']='15;0'
        command=['env','-i',*[f'{k}={v}' for k,v in self.env.items()],str(self.binary),'--env-file','/dev/null','--data-dir',str(self.state_dir/'data'),'--no-ping',*extra_args]
        if resume: command.append('-r')
        start=time.monotonic(); self.tm('respawn-pane','-k','-t','review','-c',str(self.results),'exec '+shlex.join(command))
        self.pid=int(self.tm('display-message','-p','-t','review','#{pane_pid}'))
        sampler=None
        if self.out.name=='resume-5000000' and os.environ.get('PERF_SAMPLE'):
            sampler=sp.Popen(['sample',str(self.pid),'5','1','-file',str(self.out/'sample.txt')],stdout=sp.DEVNULL,stderr=sp.DEVNULL)
        deadline=time.monotonic()+30
        while not self.tm('capture-pane','-p','-t','review').strip():
            if time.monotonic()>deadline: raise TimeoutError('first visible frame')
            time.sleep(.001)
        first_visible=(time.monotonic()-start)*1000
        while not frames(self):
            if time.monotonic()>deadline: raise TimeoutError('first frame '+json.dumps(self.state()))
            time.sleep(.001)
        elapsed=(time.monotonic()-start)*1000
        if sampler:sampler.wait()
        emit(metric='startup',case=self.out.name,first_visible_ms=round(first_visible,3),room_ready_ms=round(elapsed,3),rss_kib=int(ps(self,'rss')))
    def shot(self,label): return self.state()
    def send(self,key=None,text=None,label='input'):
        require_no_ci('send-'+label)
        before=self.state(); n=len(frames(self)); start=time.monotonic()
        if text is None:self.tm('send-keys','-t','review',key)
        else:self.tm('send-keys','-t','review','-l',text)
        deadline=time.monotonic()+5
        transition=key=='Enter' and before.get('id') in ('wizard.start','wizard.modes','wizard.input','wizard.participants','decision.ready','decision.admission','cost.confirmation','reader.ready','wizard.expert_offer')
        while True:
            rows=frames(self)
            last=json.loads(rows[-1]) if rows else {}
            if len(rows)>n and (not transition or 'state' not in last or last['state']!=before.get('id')): break
            if time.monotonic()>deadline: raise TimeoutError('no completed next-screen frame: '+label)
            time.sleep(.001)
        if key=='Enter': emit(metric='enter',label=label,origin=before.get('id'),next=last.get('state',self.state().get('id')),ms=round((time.monotonic()-start)*1000,3))
        time.sleep(.15)
        return self.state()
    def close(self):
        # Only this run's private tmux server and fixture are owned here.
        try:self.tm('kill-server')
        except Exception:pass
        if self.fixture:self.fixture.close()
        if self.journal:self.journal.close()

def streams():
    r=MeasuredRun(binary,out/'eight-streams',(120,36),scenario='slow',members=7,extra={'SQUAD_FX':os.environ.get('PERF_FX','off')})
    try:
        r.launch(); r.wait('wizard.start'); r.send('c',label='chat')
        if r.env['SQUAD_FX']=='full': time.sleep(3)
        idle(r,'room.ready')
        dbpath=next((r.state_dir/'data').glob('sessions/*/squad.db'))
        def finals():
            with sqlite3.connect(dbpath) as db:return db.execute("SELECT count(*) FROM events WHERE kind='message.final'").fetchone()[0]
        require_no_ci('eight-streams-start')
        original=finals(); start=time.monotonic(); before=cpu(r); n=len(frames(r))
        active_seconds=active_cpu=0.; active_windows=0
        def active():
            with sqlite3.connect(dbpath) as db:return db.execute('SELECT count(*) FROM attempts WHERE ended_at IS NULL').fetchone()[0]
        sampler=None
        if os.environ.get('PERF_SAMPLE'):
            sampler=sp.Popen(['sample',str(r.pid),'5','1','-file',str(r.out/'sample.txt')],stdout=sp.DEVNULL,stderr=sp.DEVNULL)
        for wave in range(20):
            r.send(text='@all Explain a bounded queue'); r.send('Enter',label='eight-streams-'+str(wave))
            end=time.monotonic()+15
            while finals()<original+(wave+1)*8:
                if time.monotonic()>end:raise TimeoutError('eight finals not durable')
                if os.environ.get('PERF_ACTIVE_EIGHT') and active()==8:
                    c0=precise_cpu(r.pid); t0=time.monotonic(); time.sleep(.02)
                    c1=precise_cpu(r.pid); t1=time.monotonic()
                    # Each wave has eight successful single attempts. Eight at both
                    # endpoints brackets a window wholly inside their overlap.
                    if active()==8:
                        active_seconds+=t1-t0; active_cpu+=c1-c0; active_windows+=1
                else: time.sleep(.01)
        elapsed=time.monotonic()-start
        cpu_used=cpu(r)-before
        if sampler:sampler.wait()
        assert finals()-original==160, 'fixture roster must complete exactly eight replies per wave'
        with sqlite3.connect(dbpath) as db:
            attempts=db.execute('SELECT started_at,ended_at,target,attempt FROM attempts').fetchall()
        assert len(attempts)==160, 'overlap proof requires one attempt per durable reply'
        edges=[]
        for begin,end,member,attempt in attempts:
            assert attempt==1, 'a retried wave does not prove continuous eight-attempt overlap'
            assert end is not None
            edges.extend([(datetime.fromisoformat(begin),1),(datetime.fromisoformat(end),-1)])
        active=peak=0
        for _,delta in sorted(edges): active+=delta; peak=max(peak,active)
        assert peak==8,(peak,'expected eight overlapping provider attempts')
        assert len({row[2] for row in attempts})==8
        overlap={}
        if os.environ.get('PERF_ACTIVE_EIGHT'):
            assert active_seconds>.2, 'not enough time with all eight attempts active'
            overlap=dict(active_eight_seconds=round(active_seconds,6),active_eight_cpu_seconds=round(active_cpu,6),active_eight_cpu_percent=round(100*active_cpu/active_seconds,3),active_eight_windows=active_windows,cpu_counter='proc_pidinfo/PROC_PIDTASKINFO')
        emit(**overlap,metric='eight_streams',fx=r.env['SQUAD_FX'],peak_overlapping_attempts=peak,waves=20,completed=finals()-original,seconds=round(elapsed,3),cpu_percent=round(100*cpu_used/elapsed,3),frames=len(frames(r))-n,rss_kib=int(ps(r,'rss')))
        if r.env['SQUAD_FX']=='full':
            time.sleep(3); idle(r,'room.ready.after-streams')
    finally:r.close()

def chain():
    r=MeasuredRun(binary,out/'chain',(120,36),scenario='chaos-chain',members=8)
    try:
        r.launch(); r.wait('wizard.start'); idle(r,'wizard.start')
        r.send('F1',label='help'); idle(r,'help'); r.send('F1',label='close-help')
        for label in ['build','tournament']:
            r.send('Enter',label=label); idle(r,r.state()['id'])
        r.send(text='Design a synthetic bounded queue'); r.send('Enter',label='brief'); idle(r,'wizard.participants')
        r.send('Enter',label='start'); r.settled(); idle(r,'decision.ready')
        for i in range(12):
            s=r.state()
            if s.get('id')=='reader.ready':break
            r.send('Enter',label='chain-'+str(i))
            end=time.monotonic()+40
            while time.monotonic()<end:
                s=r.state()
                if s.get('id') in ('decision.admission','cost.confirmation'):
                    if i==0 and os.environ.get('PERF_ADMISSION_IDLE'): idle(r,s['id'])
                    r.send('Enter',label='admission-'+str(i))
                elif s.get('id') in ('decision.ready','reader.ready') and not s.get('saving'):break
                time.sleep(.005)
            else:raise TimeoutError('chain step '+json.dumps(s))
        assert r.state().get('id')=='reader.ready',r.state()
        idle(r,'reader.ready'); emit(metric='chain_memory',rss_kib=int(ps(r,'rss')))
        r.send('Enter',label='leave-reader'); idle(r,'wizard.expert_offer'); r.send('Enter',label='keep-guidance')
        r.wait('wizard.start'); r.send('c',label='chat')
        idle(r,'room.ready')
    finally:r.close()
if os.environ.get('PERF_ACTIVE_EIGHT'):
    require_no_ci('native-cpu-counter-check')
    native0=precise_cpu(os.getpid()); cpu0=time.process_time()
    while time.process_time()-cpu0<.03: pass
    native_delta=precise_cpu(os.getpid())-native0; process_delta=time.process_time()-cpu0
    assert abs(native_delta-process_delta)<.01, (native_delta,process_delta,'CPU counter units differ')
    emit(metric='counter_calibration',native_seconds=native_delta,process_seconds=process_delta)
for name in ([] if os.environ.get('PERF_SKIP_STARTUP') or os.environ.get('PERF_ONLY_STREAMS') else ['first-process-filesystem-cold-uncontrolled','warm-1','warm-2','warm-3']):
    r=MeasuredRun(binary,out/name,(120,36),members=8)
    try:r.launch()
    finally:r.close()
if not os.environ.get('PERF_SKIP_CHAIN') and not os.environ.get('PERF_ONLY_STREAMS'): chain()
if not os.environ.get('PERF_SKIP_STREAMS'): streams()
for size in ([] if os.environ.get('PERF_ONLY_STREAMS') or os.environ.get('PERF_SKIP_RESUME') else [65536,5000000]):
    r=MeasuredRun(binary,out/('resume-'+str(size)),(120,36),members=8)
    try:
        proof=squad_session(binary,r.state_dir/'data',r.env,r.results)
        if size!=65536:
            dbpath=next((r.state_dir/'data').glob('sessions/*/squad.db'))
            body=('SCROLL bounded queue evidence.\n'*200000)[:size-64]
            with sqlite3.connect(dbpath) as db:
                seq,raw=db.execute("SELECT seq,payload FROM events WHERE kind='message.final'").fetchone(); payload=json.loads(raw);payload['content']=body
                db.execute('UPDATE events SET payload=? WHERE seq=?',(json.dumps(payload),seq));db.execute('UPDATE history SET content=? WHERE event_seq=?',(body,seq));db.commit()
        dbpath=next((r.state_dir/'data').glob('sessions/*/squad.db'))
        with sqlite3.connect(dbpath) as db:
            canonical=sum(len((json.loads(raw)['body'] if kind=='user.message' else json.loads(raw)['content']).encode()) for kind,raw in db.execute("SELECT kind,payload FROM events WHERE kind IN ('user.message','message.final')"))
            assert canonical==size,(canonical,size)
            assert db.execute('PRAGMA integrity_check').fetchone()[0]=='ok'
        r.launch(resume=True); r.send('c',label='resume-chat'); idle(r,'resume-'+str(size))
    finally:r.close()
