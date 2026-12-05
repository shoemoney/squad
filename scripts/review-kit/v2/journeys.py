"""Executable offline review suite. No screen-prose waits or silent skips."""
import contextlib, hashlib, json, os, signal, sqlite3, subprocess as sp, sys, time, traceback
from pathlib import Path
from harness import Run
import mac_capture
from core import acknowledge
from transcript import squad_session

class AppDefect(AssertionError): pass

def require(value,message):
    if not value: raise AppDefect(message)

def ready(r):
    r.launch(); r.wait('wizard.start'); r.shot('root')

def setup_ready(r,bad=False,paid=False,all_fail=False,empty=False):
    r.launch(); r.wait('setup.key'); r.shot('no-key')
    if empty:
        r.send('Enter',label='submit-without-key')
        r.wait(lambda s:s.get('id')=='setup.key' and s.get('problem')); r.shot('missing-credential-recovery')
    if bad:
        r.send(text='bad-fixture-key',label='masked-bad-credential'); r.send('Enter',label='check-bad')
        r.wait(lambda s:s.get('id')=='setup.key' and s.get('problem')); r.shot('rejected-credential')
    r.send(text='fixture-key',label='masked-good-credential'); r.send('Enter',label='check-good')
    if paid:
        r.wait('setup.consent'); r.shot('paid-consent'); r.send('a',label='approve-paid')
    r.wait('setup.picker',35); r.shot('model-picker')
    if all_fail:
        require(r.state().get('problem'),'All-fail fixture did not expose setup recovery')
        r.fixture.restart('wizard-free'); r.send('r',label='retry-working-provider')
        # Low-ready screen owns r differently; use the explicit choose-key path if still there.
        if r.state().get('problem'):
            r.send('a',label='change-key'); r.wait('setup.key'); r.send('Enter',label='validate-retained-key')
        r.wait(lambda s:s.get('id')=='setup.picker' and not s.get('problem'),35)
    if paid:
        with sqlite3.connect(r.state_dir/'data/model-ping.db') as db:
            checked=[row[0] for row in db.execute('SELECT model FROM model_ping')]
        paid_checked=[model for model in checked if not model.endswith(':free') and model!='openrouter/free']
        require(bool(paid_checked),'Paid approval did not establish any paid model reachability')
        (r.out/'paid-scan-proof.json').write_text(json.dumps(dict(paid_models_checked=paid_checked,total_checked=len(checked),explicit_approval=True),indent=2))
    r.send('Enter',label='save-roster'); r.wait('wizard.start',35); r.shot('ready-room')

def no_judge(r):
    r.env={k:v for k,v in r.env.items() if not k.startswith('SQUAD_MODEL_')}
    r.env.update(SQUAD_MODEL_MEMBER0='fixture/member0',SQUAD_MODEL_MEMBER1='fixture/member1',SQUAD_JUDGE_FALLBACKS='')
    ready(r); r.send('c',label='chat'); r.command('@member0 @member1 $debate Compare bounded queues @judge')
    s=r.wait(lambda s:s.get('id') in ('failure.ready','decision.ready')); require(s.get('error') or s.get('outcome')=='Failed','No-judge input did not produce a recoverable refusal'); r.shot('no-judge-recovery')

def one_member(r):
    ready(r); r.send('c',label='chat'); r.command('@all $debate Compare bounded queues @judge')
    r.wait('failure.ready'); r.shot('one-member-recovery')

def malformed(r):
    ready(r)
    s = r.contest()
    require(s.get('outcome', '').startswith('Complete'), 'Malformed ballots prevented the safe fallback')
    text = r.tm('capture-pane', '-p', '-t', 'review')
    require('did not contribute' in text, 'Fallback did not disclose invalid ballots')
    database = next((r.state_dir / 'data' / 'sessions').glob('*/squad.db'))
    with contextlib.closing(sqlite3.connect(database)) as db:
        kinds = db.execute("SELECT DISTINCT status, json_extract(error_json, '$.code') FROM work WHERE kind='judge.tournament'").fetchall()
        assert kinds == [('failed', 'JUDGE_INVALID_VERDICT')], kinds
        ranked, scored = db.execute("SELECT count(*), count(score) FROM tournament_results").fetchone()
        assert ranked > 0 and scored == 0, (ranked, scored)
    r.fixture.restart('happy')
    r.send('q', label='leave-fallback-result')
    if r.state().get('id') == 'wizard.start':
        r.send('c', label='open-composer')
    r.command('@all $tournament Compare bounded queue designs after the ballot failure @judge')
    s = r.settled()
    require(s.get('outcome', '').startswith('Complete'), 'Healthy fresh Tournament did not complete')
    with contextlib.closing(sqlite3.connect(database)) as db:
        assert db.execute("SELECT count(*) FROM tournament_results WHERE score IS NOT NULL").fetchone()[0] > 0

def save_repair(r):
    ready(r); r.results.chmod(0o500)
    try: s=r.contest(); require(s.get('save_failed'),'Read-only directory did not produce save failure')
    finally: r.results.chmod(0o700)
    destination=r.results/'chosen-recovery.md'
    r.send('Escape',label='back-to-room'); r.send('c',label='chat'); r.command('/save '+str(destination))
    end=time.monotonic()+10
    while not destination.exists() and time.monotonic()<end: time.sleep(.03)
    require(destination.exists() and destination.stat().st_size>0,'Saving to chosen path failed')
    r.shot('save-recovered')

def credential_repair(r):
    ready(r); s=r.contest(); require(s.get('error') or s.get('outcome')=='Failed','401 fixture was not exposed')
    r.send('c',label='credential-repair-instructions'); r.shot('repair-path')
    r.quit(); r.env['OPENROUTER_API_KEY']='repaired-fixture-credential'
    r.launch(resume=True); r.wait(lambda s:s.get('id') in ('decision.ready','room.ready','wizard.start'))
    # Resume keeps the failed result. Follow its explicit route back to the draft,
    # then resubmit under the repaired credential instead of bypassing a disabled retry.
    r.send('Escape',label='return-to-draft')
    if r.state().get('id')=='wizard.start': r.send('c',label='chat')
    r.command('@all $tournament Design a synthetic bounded queue'); s=r.settled()
    require(s.get('outcome') in ('Complete','Complete with open items','Complete · unjudged'),'Credential repair resubmission did not succeed')
    statuses=r.fixture.credential_statuses
    require(401 in statuses and 200 in statuses,'Credential gate did not observe rejection and acceptance')
    (r.out/'credential-proof.json').write_text(json.dumps({'completion_statuses':statuses,'same_endpoint':True,'credential_rotated':True},indent=2))

def cost_confirmation(r):
    ready(r); r.send('c',label='chat'); r.command('@all $tournament Design a synthetic bounded queue')
    r.wait('cost.confirmation'); r.shot('real-cost-confirmation'); r.send('y',label='authorize-cost')
    s=r.settled(); require(s.get('outcome') in ('Complete','Complete with open items','Complete · unjudged'),'Authorized contest did not succeed')

def chaos(r):
    ready(r)
    r.send('Enter',label='default-build'); r.send('Enter',label='default-tournament')
    r.send(text='Design a synthetic bounded queue',label='brief')
    r.send('Enter',label='default-participants'); r.send('Enter',label='default-start')
    r.wait('cost.confirmation')
    quote = r.tm('capture-pane', '-p', '-t', 'review')
    require('Full ceiling $0.000000' in quote and 'Enter/Y: Run (recommended)' in quote, quote)
    r.send('Enter', label='default-free-preflight')
    s=r.settled(); trail=[]
    for i in range(12):
        trail.append(s); r.shot('chain-step-'+str(i))
        if s.get('id')=='reader.ready': break
        require(s.get('id')=='decision.ready','Chaos chain entered a refusal instead of a labelled decision')
        r.send('Enter',label='default-next-'+str(i))
        # A follow-up quote/admission is also advanced with Enter only.
        end=time.monotonic()+40
        while time.monotonic()<end:
            s=r.state()
            if s.get('id') in ('decision.admission','cost.confirmation'): r.send('Enter',label='default-admit-'+str(i))
            elif s.get('id') in ('decision.ready','reader.ready') and not s.get('saving'): break
            time.sleep(.04)
        else: raise TimeoutError('Chaos step did not settle')
    require(s.get('id')=='reader.ready','Enter-only chaos chain did not reach the PRD reader')
    require(any(p.stat().st_size for p in r.results.glob('*prd*.md')),'Chaos chain did not save a PRD')
    (r.out/'chain-trail.json').write_text(json.dumps(trail,indent=2))
    databases=list((r.state_dir/'data').glob('sessions/*/squad.db')); assert len(databases)==1
    groups={}
    with sqlite3.connect(databases[0]) as db:
        for (raw,) in db.execute("SELECT payload FROM events WHERE kind='work.state' ORDER BY seq"):
            work=json.loads(raw)
            if work.get('status')=='failed': groups.setdefault(work.get('contestId','patch-reply'),set()).add(work['target'])
    def matching(rows,used=()):
        if not rows: return list(used)
        for nick in sorted(rows[0]-set(used)):
            if result:=matching(rows[1:],(*used,nick)): return result
        return None
    # Peer voting starts with four entrants by default. The fixture's
    # tournament failure is the distinct honorary judge, while later stages
    # still require distinct member failures.
    distinct=matching(list(groups.values()))
    if len(groups)<5 or distinct is None: raise RuntimeError('Chaos fixture did not establish distinct failing models across five chain steps')
    dispatch=[json.loads(line) for line in (r.out/'events.jsonl').read_text().splitlines() if json.loads(line)['kind']=='dispatch']
    require(all(row.get('key') in (None,'Enter') for row in dispatch),'Chaos chain used a shortcut other than Enter')
    (r.out/'chaos-proof.json').write_text(json.dumps(dict(failing_targets_by_step=[sorted(v) for v in groups.values()],distinct_assignment=distinct,enter_only=True),indent=2))
    r.send('Enter',label='default-leave-reader')

def lifecycle(r,kind):
    if kind=='error-after-init':
        r.env['SQUAD_REVIEW_FAULT']='after-init'; r.launch()
    else:
        ready(r)
        if kind=='interrupt-running':
            r.send('c',label='chat'); r.command('@all $tournament Design a synthetic bounded queue'); r.wait('contest.running'); r.send('C-c',label='interrupt-working')
            r.wait(lambda s:s.get('id')!='contest.running',10)
        elif kind=='normal': r.send('q',label='normal-quit')
        elif kind=='interrupt-idle': r.send('C-c',label='interrupt-idle')
        elif kind=='sigterm':
            shell=int(r.tm('display-message','-p','-t','review','#{pane_pid}').strip())
            children=sp.check_output(['pgrep','-P',str(shell)],text=True).split()
            require(bool(children),'No owned app child found for SIGTERM')
            for child in children: os.kill(int(child),signal.SIGTERM)
    if kind in ('normal','interrupt-idle','sigterm','error-after-init'):
        end=time.monotonic()+5
        while not (r.out/'exit-code').exists() and time.monotonic()<end: time.sleep(.03)
        require((r.out/'exit-code').exists(),kind+' did not exit')
        status=int((r.out/'exit-code').read_text().strip())
        if kind=='error-after-init': require(status!=0, 'Post-init fault unexpectedly exited successfully')
        (r.out/'lifecycle.json').write_text(json.dumps({'kind':kind,'exit_code':status},indent=2))
    r.shot('exit'); r.restore()

def transcript(r):
    r.env={k:v for k,v in r.env.items() if not k.startswith('SQUAD_MODEL_')}; r.env['SQUAD_MODEL_MEMBER0']='fixture/member0'
    proof=squad_session(r.binary,r.state_dir/'data',r.env,r.results)
    (r.out/'transcript-proof.json').write_text(json.dumps(proof,indent=2))
    r.launch(resume=True); r.wait(lambda s:s.get('id') in ('wizard.start','room.ready')); r.send('c',label='read-session')
    r.send('C-u',label='clear-input'); samples=[]
    cursor=lambda:r.tm('display-message','-p','-t','review','#{cursor_x},#{cursor_y}')
    for _ in range(20):
        samples.append(acknowledge(lambda k:r.tm('send-keys','-t','review','-l',k),cursor,'Z'))
        acknowledge(lambda k:r.tm('send-keys','-t','review',k),cursor,'BSpace')
    r.send('F6',label='transcript-focus')
    body=lambda:'\n'.join(r.tm('capture-pane','-p','-t','review').splitlines()[2:-3])
    scroll=[]
    for _ in range(10): scroll.append(acknowledge(lambda k:r.tm('send-keys','-t','review',k),body,'PPage'))
    r.shot('unique-scroll-markers')
    require('SCROLL-' in body(),'Persisted exact-size session was not rendered by the app')
    (r.out/'latency.json').write_text(json.dumps(dict(cursor_ack_ms=samples,body_scroll_ack_ms=scroll,method='tmux body/cursor state; not optical scanout'),indent=2))

KEYS=['q','Escape','C-c','?','F1']
KINDS=['root','submenu','input','participants','running','result','reader','failure','help','palette','theme','setup-key','setup-consent','setup-picker']
def prepare(r,kind):
    if kind.startswith('setup-'):
        r.launch(); r.wait('setup.key')
        if kind!='setup-key':
            r.send(text='fixture-key',label='credential'); r.send('Enter',label='validate')
            r.wait('setup.consent')
            if kind=='setup-picker': r.send('a',label='approve'); r.wait('setup.picker',35)
        return
    ready(r)
    if kind=='submenu': r.send('p',label='build-menu')
    elif kind in ('input','participants'):
        r.send('p',label='build-menu'); r.send('a',label='material')
        if kind=='participants': r.send(text='Design a synthetic bounded queue',label='brief'); r.send('Enter',label='participants')
    elif kind in ('running','result','reader','failure'):
        if kind=='running': r.send('c',label='chat'); r.command('@all $tournament Design a synthetic bounded queue'); r.wait('contest.running')
        else:
            r.contest()
            if kind=='reader': r.send('v',label='read-result'); r.wait('reader.ready')
    elif kind=='help': r.send('F1',label='help')
    elif kind=='palette': r.send('C-p',label='palette')
    elif kind=='theme': r.send('c',label='chat'); r.command('/theme'); r.wait(lambda s:s.get('surface')=='theme')

def matrix_case(r,kind,key):
    prepare(r,kind); before=r.shot('before-key'); r.send(key,label='key-dispatched')
    # A key can initiate asynchronous shutdown without another state-channel row.
    # Observe the owned process receipt as well as state, before recording after.
    deadline=time.monotonic()+1
    while time.monotonic()<deadline and not (r.out/'exit-code').exists(): time.sleep(.02)
    after=r.shot('after-key')
    exited=(r.out/'exit-code').exists()
    row=dict(kind=kind,key=key,before=before,after=after,exited=exited,observation_window_seconds=1)
    (r.out/'key-result.json').write_text(json.dumps(row,indent=2))
    if key=='F1':
        opened=after.get('help_open') if kind.startswith('setup-') else after.get('help') is not None
        require(not opened if kind=='help' else opened,'F1 did not '+('close' if kind=='help' else 'open')+' help in '+kind)
    if kind=='help' and key in ('q','Escape','?'):
        require(after.get('help') is None,'Help close binding did not close help: '+key)
    return row

SCENARIOS={
 'no-judge':('happy',no_judge,{'SQUAD_JUDGE_MODEL':'fixture/member0'}),
 'one-member':('happy',one_member,{}),
 'malformed':('malformed',malformed,{}),
 'setup-all-fail':('wizard-all-fail',lambda r:setup_ready(r,all_fail=True),{}),
 'paid-scan':('wizard-paid',lambda r:setup_ready(r,paid=True),{}),
 'save-repair':('happy',save_repair,{}),
 'credential-repair':('auth-401',credential_repair,{}),
 'cost-confirmation':('happy',cost_confirmation,{'SQUAD_DEBATE_CONFIRM_USD':'0.000001'}),
 'post-init-panic':('happy',lambda r:lifecycle(r,'error-after-init'),{}),
 'chaos-chain':('chaos-chain',chaos,{}),
 'setup-no-key':('wizard-free',lambda r:setup_ready(r,empty=True),{}),
 'setup-bad-key':('wizard-free',lambda r:setup_ready(r,bad=True),{}),
 'setup-good-key':('wizard-free',lambda r:setup_ready(r),{}),
 'transcript-65536':('happy',transcript,{})}

class Suite:
    def __init__(self,binary,out):
        self.binary=binary; self.out=Path(out); self.out.mkdir(parents=True,exist_ok=False)
        self.rows=[]; self.keys=[]; self.started=time.monotonic()
        requested=os.environ.get('SQUAD_REVIEW_CAPTURE','auto')
        if requested not in ('auto','native','rasterised'): raise ValueError('SQUAD_REVIEW_CAPTURE must be auto, native or rasterised')
        self.capture_backend='rasterised'; self.capture_reason='explicit rasterised selection'
        if requested!='rasterised':
            window=None
            try:
                mac_capture.permission(); window=mac_capture.launch('/usr/bin/true',80,24)
                info=mac_capture.metadata(window)
                if info['geometry']!='80x24': raise RuntimeError('Native preflight geometry mismatch')
                mac_capture.capture(window,self.out/'native-preflight.png')
                self.capture_backend='native'; self.capture_reason='Screen Recording and Automation preflight succeeded'
                info['window_id']=window
                (self.out/'native-preflight.json').write_text(json.dumps(info,indent=2))
            except Exception as error:
                if requested=='native': raise
                self.capture_reason='Native preflight unavailable; explicitly labelled raster fallback: '+str(error)
            finally:
                if window is not None: mac_capture.close(window)
        manifest=dict(binary_sha256=hashlib.sha256(Path(binary).read_bytes()).hexdigest(),source_commit=sp.check_output(['git','rev-parse','HEAD'],cwd=Path(__file__).resolve().parents[3],text=True).strip(),capture_backend=self.capture_backend,capture_reason=self.capture_reason,font='recorded per native window; Menlo 14 for labelled raster fallback',started_utc=time.strftime('%Y-%m-%dT%H:%M:%SZ',time.gmtime()))
        (self.out/'manifest.json').write_text(json.dumps(manifest,indent=2))
    def execute(self,name,size,scenario,fn,extra=None,setup=False,members=4):
        folder=self.out/(f'{size[0]}x{size[1]}')/name; r=None; row=dict(journey=name,size=list(size),path=str(folder.relative_to(self.out)))
        try:
            if time.monotonic()-self.started>24*60: raise RuntimeError('Suite exceeded 24-minute execution budget')
            r=Run(self.binary,folder,size,scenario,setup,extra,members,capture_backend=self.capture_backend)
            if name=='one-member':
                r.env={k:v for k,v in r.env.items() if not k.startswith('SQUAD_MODEL_')}; r.env['SQUAD_MODEL_MEMBER0']='fixture/member0'
            result=fn(r)
            if name.startswith('key-'): self.keys.append(dict(size=list(size),case_path=row['path'],**result))
            row['result']='pass'
        except AppDefect as error: row.update(result='app-defect',error=str(error))
        except Exception as error: row.update(result='kit-error',error=str(error)); folder.mkdir(parents=True,exist_ok=True); (folder/'traceback.txt').write_text(traceback.format_exc())
        finally:
            if r:
                try: r.shot('final')
                except Exception as error:
                    if row.get('result')=='pass': row.update(result='kit-error',error='Final capture failed: '+str(error))
                    else: row['capture_error']=str(error)
                try: r.close()
                except Exception as error:
                    if row.get('result')=='pass': row.update(result='kit-error',error='Cleanup failed: '+str(error))
                    else: row['cleanup_error']=str(error)
            if name.startswith('key-') and not any(k.get('case_path')==row['path'] for k in self.keys):
                result_file=folder/'key-result.json'
                if result_file.exists(): self.keys.append(dict(size=list(size),case_path=row['path'],**json.loads(result_file.read_text())))
        self.rows.append(row); self.index()
        print(json.dumps(row),flush=True)
    def index(self):
        (self.out/'results.json').write_text(json.dumps(self.rows,indent=2))
        (self.out/'summary.json').write_text(json.dumps(dict(elapsed_seconds=time.monotonic()-self.started,journeys=len(self.rows),passed=sum(r['result']=='pass' for r in self.rows),app_defects=sum(r['result']=='app-defect' for r in self.rows),kit_errors=sum(r['result']=='kit-error' for r in self.rows)),indent=2))
        (self.out/'key-matrix.json').write_text(json.dumps(self.keys,indent=2))
        lines=['# Offline review kit run','', f'**Capture backend: {self.capture_backend}. {self.capture_reason}**','', '## App defects for fixers','']
        lines += [f"- {r['journey']} ({r['size']}): {r['error']}" for r in self.rows if r['result']=='app-defect'] or ['None established by completed assertions.']
        lines+=['','## Journeys in execution order','','| Journey | Size | Result | Evidence |','|---|---|---|---|']
        for r in self.rows:
            folder=self.out/r['path']; frames=sorted(folder.glob('[0-9]*.png'))
            links=' · '.join(f'[{p.stem}]({r["path"]}/{p.name}) ([text]({r["path"]}/{p.with_suffix(".txt").name})) ([ANSI]({r["path"]}/{p.with_suffix(".ansi").name}))' for p in frames)
            lines.append(f"| {r['journey']} | {r['size']} | {r['result']} {r.get('error','')} | [state trail]({r['path']}/states.jsonl) · [events]({r['path']}/events.jsonl) · {links} |")
        lines+=['','## Key matrix','','| Size | State | Key | Before | After | Exited |','|---|---|---|---|---|---|']
        for r in self.keys: lines.append(f"| {r['size']} | {r['kind']} | {r['key']} | {r['before'].get('id')} / {r['before'].get('surface')} | {r['after'].get('id')} / {r['after'].get('surface')} | {r['exited']} |")
        (self.out/'index.md').write_text('\n'.join(lines)+'\n')
    def run(self):
        for size in [(80,24),(120,36)]:
            for name,(scenario,fn,extra) in SCENARIOS.items(): self.execute(name,size,scenario,fn,extra,setup=name.startswith('setup-') or name=='paid-scan')
            for kind in ['normal','interrupt-idle','interrupt-running','sigterm','error-after-init']:
                self.execute('lifecycle-'+kind,size,'slow' if kind=='interrupt-running' else 'happy',lambda r,k=kind:lifecycle(r,k))
            for kind in KINDS:
                for key in KEYS:
                    self.execute('key-'+kind+'-'+key.replace('?','question'),size,'wizard-paid' if kind.startswith('setup-') else 'slow' if kind=='running' else 'auth-401' if kind=='failure' else 'happy',lambda r,k=kind,key=key:matrix_case(r,k,key),setup=kind.startswith('setup-'))
        if self.capture_backend=='native':
            import re
            raw=sp.check_output(['osascript','-e','tell application "Terminal" to get id of every window'],text=True,timeout=15)
            live=set(map(int,re.findall(r'\d+',raw)))
            owned=set()
            for path in [self.out/'native-preflight.json',*self.out.glob('*/*/native-metadata.json')]:
                if path.exists() and (window:=json.loads(path.read_text()).get('window_id')) is not None: owned.add(window)
            remaining=sorted(owned & live)
            (self.out/'window-cleanup.json').write_text(json.dumps(dict(owned_windows=len(owned),remaining_owned_window_ids=remaining,closed=not remaining),indent=2))
            if remaining: self.rows.append(dict(journey='native-window-cleanup',size=[],path='.',result='kit-error',error='Owned windows still open: '+str(remaining)))
        self.index(); return int(any(r['result']!='pass' for r in self.rows))

if __name__=='__main__':
    if len(sys.argv)!=3: raise SystemExit('Usage: journeys.py <binary> <new-output>')
    raise SystemExit(Suite(Path(sys.argv[1]).resolve(),sys.argv[2]).run())
