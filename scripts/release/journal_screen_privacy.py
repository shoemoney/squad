#!/usr/bin/env python3
"""Exhaustive supplied-binary journal screen probe. Missing screens fail, never waive."""
import argparse,hashlib,json,os,re,sys,time,subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
sys.path[:0]=[str(ROOT/'scripts/e2e'),str(ROOT/'scripts/review-kit/v2')]
import tui,journeys,tui_slice_a,tui_slice_c,tui_quota_setup
from harness import Run, cost_key
from journal_screen_contract import SENTINELS, required_screens as producer_screens, scan, matches
class Captured(BaseException):pass

def required_screens():return producer_screens(ROOT)

class Probe(Run):
    def __init__(self,*args,target,**kwargs):
        self.target=target;self.probing=False;self.proof=None
        super().__init__(*args,**kwargs)
        self.env['SQUAD_REVIEW_FRAMES']=str(self.out/'frames.jsonl')
    def command(self,text):
        self.tm('send-keys','-t','review','C-u')
        paste(self,text)
        self.wait(lambda state:state.get('input_length')==len(text),10)
        return self.send('Enter',label='submit')
    def close(self):
        self.probing=True
        try:
            if hasattr(self,'env') and (self.out/'states.jsonl').exists():self.quit()
        finally:
            super().close()
        # Wait for the app's final shutdown records, not merely tmux's exit.
        previous=None;stable=0;end=time.monotonic()+5
        while time.monotonic()<end:
            files=sorted([*self.out.glob('states*.jsonl'),self.out/'frames.jsonl'])
            current=[(str(p),p.stat().st_size,p.stat().st_mtime_ns) for p in files if p.exists()]
            stable=stable+1 if current==previous else 0
            if stable>=5:break
            previous=current;time.sleep(.1)
    def state(self):
        state=super().state()
        if not self.probing and matches(state,self.target):
            self.probing=True
            before=(self.out/'states.jsonl').stat().st_size
            frames_before=(self.out/'frames.jsonl').stat().st_size
            self.shot('privacy-before')
            self.tm('set-buffer',' '.join(SENTINELS.values()))
            self.tm('paste-buffer','-p','-r','-t','review')
            # F1 is a real UI synchronization event. A read-only screen may
            # intentionally ignore paste and produce no changed-state record.
            self.tm('send-keys','-t','review','F1')
            end=time.monotonic()+4
            while (self.out/'states.jsonl').stat().st_size<=before and (self.out/'frames.jsonl').stat().st_size<=frames_before and time.monotonic()<end:time.sleep(.02)
            time.sleep(.2)
            records=[]
            with (self.out/'states.jsonl').open() as f:
                f.seek(before)
                for line in f:
                    if line.endswith('\n'):records.append(json.loads(line))
            assert records or (self.out/'frames.jsonl').stat().st_size>frames_before,'no observed event after paste on '+self.target
            self.shot('privacy-after')
            files=[*self.out.glob('states*.jsonl'),self.out/'frames.jsonl']
            assert all(p.exists() for p in files)
            scan(files)
            self.proof=dict(screen=self.target,status='PASS',before_state=state,after_state=super().state(),input_delivery='one bracketed paste on the captured screen; menus may ignore it or leave the screen',typed_categories=list(SENTINELS),six_character_matches=0,journals=[dict(path=str(p),sha256=hashlib.sha256(p.read_bytes()).hexdigest(),bytes=p.stat().st_size) for p in files])
            raise Captured()
        return state

def guided(r):
    journeys.ready(r);r.send('Enter');r.wait('wizard.modes');r.send('Enter');r.wait('wizard.input')
    paste(r,' '.join(SENTINELS.values()));r.wait(lambda s:s.get('input_length')==len(' '.join(SENTINELS.values())));r.send('Enter');r.wait('wizard.participants')
def paste(r,text):
    r.tm('set-buffer',text);r.tm('paste-buffer','-p','-r','-t','review');time.sleep(.2)
def room(r):journeys.ready(r);r.send('c');r.wait('room.ready')
def models(r):room(r);r.send('F8');r.wait('models.details')
def status(r):room(r);r.send('F7');r.wait('details.status')
def quitting(r):room(r);r.send(text=SENTINELS['question']);r.send('C-c');r.wait('quit.confirmation')
def offer(r):
    for base in (r.state_dir/'data',):
        base.mkdir(parents=True,exist_ok=True)
        (base/'menu-preferences.json').write_text(json.dumps(dict(guided=True,expertOfferAnswered=False,completedContests=['one','two','three'])))
    r.launch();r.wait('wizard.expert_offer')
def review(r):
    room(r);r.command('@all $tournament '+' '.join(SENTINELS.values()));r.settled()
    r.send('v');r.wait('reader.ready');r.send('Escape');r.send('w');r.wait('decision.admission')
def failure(r):room(r);r.command('@member0 '+SENTINELS['question']);r.wait('failure.ready')
def running(r,cancel=False):
    gate=tui_slice_a.Gate(r,'/chat/completions')
    try:
        room(r);r.command('@all $tournament '+SENTINELS['question'])
        end=time.monotonic()+25
        while time.monotonic()<end:
            state=r.state()
            if state.get('id')=='contest.running':break
            if state.get('id')=='cost.confirmation':
                key=cost_key(r.tm('capture-pane','-p','-t','review'))
                if key:r.send(key)
            time.sleep(.02)
        else:raise AssertionError('held contest did not start')
        if cancel:r.send('Escape');r.wait(lambda s:s.get('surface')=='cancellation')
    finally:gate.close()
def cancellation(r):running(r,True)
def scanning(r):
    gate=tui_slice_a.Gate(r,'/chat/completions')
    try:journeys.setup_ready(r)
    finally:gate.close()
def search(r):room(r);r.send('C-f');r.wait(lambda s:s.get('surface')=='search')
def key_check(r):
    gate=tui_slice_a.Gate(r,'/key')
    try:
        r.launch();r.wait('setup.key');r.send(text=SENTINELS['key']);r.send('Enter');r.wait('setup.key-check')
    finally:gate.close()
def setup_quit(r):
    r.launch();r.wait('setup.key');r.send(text=SENTINELS['key']);r.send('Escape');r.wait('setup.quit')

def plans(target):
    # Each plan reaches a real UI state; none constructs or injects a snapshot.
    if target in ('wizard.start','room.ready','palette','theme.picker','terminal.small','surface:help'):return [('navigation','happy',False,{},tui.navigation)]
    if target in ('wizard.modes','wizard.input','wizard.participants'):return [('guided','happy',False,{},guided)]
    if target=='wizard.expert_offer':return [('expert-offer','happy',False,{},offer)]
    if target=='models.details':return [('models','happy',False,{},models)]
    if target=='details.status':return [('status','happy',False,{},status)]
    if target=='quit.confirmation':return [('quit','happy',False,{},quitting)]
    if target=='surface:search':return [('search','happy',False,{},search)]
    if target=='contest.running':return [('running','happy',False,{},running)]
    if target in ('decision.ready','reader.ready','decision.admission'):return [('review','happy',False,{},review)]
    if target=='cost.confirmation':return [('cost','happy',False,{'SQUAD_DEBATE_CONFIRM_USD':'0.000001'},journeys.cost_confirmation)]
    if target=='setup.key-check':return [('key-check','wizard-free',True,{},key_check)]
    if target=='setup.quit':return [('setup-quit','wizard-free',True,{},setup_quit)]
    if target=='setup.scan':return [('scan','wizard-free',True,{},scanning)]
    if target in ('setup.key','setup.picker'):return [('setup','wizard-free',True,{},lambda r:journeys.setup_ready(r))]
    if target=='setup.consent':return [('paid-scan','wizard-paid',True,{},lambda r:journeys.setup_ready(r,paid=True))]
    if target=='failure.ready':return [('failure','server-500',False,{},failure)]
    if target=='surface:cancellation':return [('cancel','slow',False,{},cancellation)]
    if target=='setup.destination':return [('destination','wizard-free',True,{},tui_quota_setup.destination)]
    if target=='setup.unavailable':return [('unavailable','wizard-free-account-quota',True,{},tui_quota_setup.unavailable)]
    # A new producer or an unsupported screen remains an explicit failed test.
    return []

if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('binary',type=Path);parser.add_argument('--provider',type=Path,required=True);parser.add_argument('--output',type=Path,required=True);parser.add_argument('--only',nargs='+');parser.add_argument('--tools-manifest',type=Path,required=True);args=parser.parse_args()
    binary=args.binary.resolve();os.environ['SQUAD_E2E_PROVIDER']=str(args.provider.resolve())
    args.output.mkdir(parents=True,exist_ok=False);rows=[];expected=required_screens()
    from verify_release import embedded_commit
    version=subprocess.check_output([str(binary),'--version'],text=True,cwd=args.output,env=dict(PATH='/usr/bin:/bin:/usr/sbin:/sbin',HOME=str(args.output)))
    source=embedded_commit(version)
    receipt=json.loads(args.tools_manifest.read_text())
    provider_sha=hashlib.sha256(args.provider.read_bytes()).hexdigest()
    assert receipt['sourceCommit']==source,'fixture and shipping source commits differ'
    assert receipt['artifacts']['fixture']['sha256']==provider_sha,'fixture differs from pinned helper receipt'
    identity=dict(source_commit=source,version=version.strip(),provider_sha256=provider_sha,helper_receipt_sha256=hashlib.sha256(args.tools_manifest.read_bytes()).hexdigest())
    for target in sorted(expected if not args.only else set(args.only)):
        attempts=[];proof=None
        for name,scenario,setup,extra,fn in plans(target):
            r=None
            try:
                r=Probe(binary,args.output/(target.replace(':','-')+'-'+name),(80,24),scenario,setup,extra,target=target)
                fn(r);attempts.append(dict(plan=name,error='journey finished without observing target'))
            except Captured:proof=r.proof;break
            except Exception as error:attempts.append(dict(plan=name,error=str(error)))
            finally:
                if r is not None:r.close()
        if proof:
            try:
                files=[*r.out.glob('states*.jsonl'),r.out/'frames.jsonl'];scan(files)
                proof['journals']=[dict(path=str(p),sha256=hashlib.sha256(p.read_bytes()).hexdigest(),bytes=p.stat().st_size) for p in files]
            except Exception as error:
                proof=None;attempts.append(dict(plan='final closed-file scan',error=str(error)))
        row=proof or dict(screen=target,status='FAIL',attempts=attempts,reason='screen not actually exercised; no privacy waiver')
        rows.append(row);print(target,row['status'],flush=True)
        (args.output/'results.json').write_text(json.dumps(dict(**identity,binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),required_screens=sorted(expected),complete=not bool(args.only),rows=rows),indent=2)+'\n')
    raise SystemExit(0 if not args.only and {r['screen'] for r in rows}==expected and all(r['status']=='PASS' for r in rows) else 1)
