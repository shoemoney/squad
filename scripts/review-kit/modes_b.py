#!/usr/bin/env python3
"""Offline, text-only mode-B journeys; requires a review-state candidate build.

Run inside a loopback-only network namespace. Never loads the caller's app config.
Every dispatched key and distinct observed pane is retained, including failures.
"""
import argparse
import hashlib
import json
import os
import re
from pathlib import Path
import shlex
import subprocess as sp
import sys
import time

from modes_b_provider import ModeProvider

BUILD = ['tournament','forge','debate','decide','forecast','bass_ackwards_prd','negotiate','rank','survey','census']
BREAK = ['blow_it_up','negative_nancy','grill','debug','trace','probe','crosscheck','readback','tune']
MATERIAL = 'Keep jobs in a bounded queue. Authenticate requests. Retry failed jobs and retain a daily backup.'

class Journey:
    def __init__(self, args):
        self.a=args; self.out=Path(args.output).resolve(); self.out.mkdir(parents=True,exist_ok=False)
        self.p=ModeProvider(Path(args.provider).resolve(),self.out)
        self.socket=f'modes-b-{os.getpid()}'; self.n=0; self.previous=None
        self.log=open(self.out/'events.jsonl','w')
        self.emit('manifest',binary_sha256=hashlib.sha256(Path(args.binary).read_bytes()).hexdigest(),source=getattr(args,'source_commit',None) or sp.check_output(['git','rev-parse','HEAD'],text=True).strip(),driver_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),provider_sha256=hashlib.sha256(Path(args.provider).read_bytes()).hexdigest(),size=args.size,mode=args.mode,fault=args.fault,followup=args.followup)
        self.home=self.out/'home'; self.home.mkdir()
    def emit(self,kind,**kw):
        self.log.write(json.dumps(dict(time=time.monotonic(),kind=kind,**kw))+'\n'); self.log.flush()
    def tm(self,*args): return sp.check_output(['tmux','-L',self.socket,*args],text=True,stderr=sp.DEVNULL)
    def state(self):
        path=self.out/'state.jsonl'
        try: return json.loads(path.read_text().splitlines()[-1])['state']
        except (FileNotFoundError,IndexError,json.JSONDecodeError): return {}
    def capture(self,label):
        pane=self.tm('capture-pane','-p','-t','review')
        if pane!=self.previous:
            self.n+=1; name=f'{self.n:03d}-{label}.txt'; (self.out/name).write_text(pane)
            self.emit('screen',file=name,state=self.state(),pane_dead=self.tm('display-message','-p','-t','review','#{pane_dead}').strip()=='1'); self.previous=pane
        return pane
    def wait(self,predicate,timeout=30):
        deadline=time.monotonic()+timeout
        while time.monotonic()<deadline:
            text=self.capture('observe')
            if predicate(self.state(),text): return
            time.sleep(.12)
        raise TimeoutError(f'Unreached state: {self.state()}')
    def key(self,*keys):
        self.emit('keys',keys=keys); self.tm('send-keys','-t','review',*keys);time.sleep(.15);self.capture('key')
    def text(self,text):
        self.emit('synthetic-input',text=text)
        for i,line in enumerate(text.split('\n')):
            if i:self.key('C-j')
            self.tm('send-keys','-t','review','-l','--',line)
        time.sleep(.15); self.capture('input')
    def launch(self,resume=False):
        env={'PATH':os.environ['PATH'],'HOME':str(self.home),'XDG_CONFIG_HOME':str(self.home/'config'),'XDG_DATA_HOME':str(self.home/'data'),'TERM':'xterm-256color','SQUAD_FX':'off','SQUAD_REVIEW_STATE':str(self.out/'state.jsonl'),**self.p.exports}
        cmd=['env','-i',*[f'{k}={v}' for k,v in env.items()],str(Path(self.a.binary).resolve()),'--env-file','/dev/null','--data-dir',str(getattr(self,'resume_data',self.out/'data'))]
        if resume:cmd+=['-r']
        else:
            w,h=self.a.size.split('x'); self.tm('new-session','-d','-s','review','-x',w,'-y',h,'-c',str(self.out),'sleep infinity');self.tm('set-option','-g','status','off');self.tm('set-option','-g','remain-on-exit','on')
        self.tm('respawn-pane','-k','-t','review',shlex.join(cmd));time.sleep(.8)
        self.capture('resume' if resume else 'startup')
    def guided(self,mode):
        self.wait(lambda s,t:s.get('id')=='wizard.start')
        if mode in BREAK:self.key('Down')
        self.key('Enter'); self.wait(lambda s,t:s.get('id')=='wizard.modes')
        index=(BREAK if mode in BREAK else BUILD).index(mode)
        for _ in range(index):self.key('Down')
        self.key('Enter'); self.wait(lambda s,t:s.get('id')=='wizard.input')
        self.key('F1');self.key('NPage');self.key('Escape')
        material='impact for effort\n--\nFix data loss\nImprove search\nAdd icons' if mode=='rank' else MATERIAL
        self.text(material);self.key('Enter');self.wait(lambda s,t:s.get('id')=='wizard.participants')
        self.p.fault=self.a.fault if not self.a.followup else 'none'
        self.key('Enter')
    def finish(self):
        deadline=time.monotonic()+90; last_enter=0; continued=False
        while time.monotonic()<deadline:
            t=self.capture('running');s=self.state()
            if s.get('id')=='decision.ready' and s.get('surface')=='decision' and 'Saving result' not in t and ('Now what?' in t or 'Suggested path:' in t):return
            # Telemetry has no pause/preflight IDs. Use only explicit visible default controls.
            if time.monotonic()-last_enter>1 and any(x in t for x in ['Enter approves','Enter: approve','Enter confirms','Enter: continue','Enter chooses','Enter: choose','Enter accepts']):
                self.key('Enter');last_enter=time.monotonic()
            elif '/continue keeps this plan' in t and not continued:
                self.text('/continue');self.key('Enter');last_enter=time.monotonic();continued=True
            elif 'Choose 1 @names' in t and time.monotonic()-last_enter>1:
                pick=re.search(r'▸ (@[A-Za-z0-9_]+) · answered · eligible',t)
                if not pick:raise RuntimeError('No eligible Grill leader is visible')
                self.text(pick[1]);self.key('Enter');last_enter=time.monotonic()
            time.sleep(.15)
        raise TimeoutError(f'Contest did not reach result: {self.state()}')
    def run(self):
        self.launch(); self.guided('tournament' if self.a.followup else self.a.mode)
        if self.a.followup:
            self.finish(); self.p.fault=self.a.fault;self.key({'blow_it_up':'b','negative_nancy':'n','grill':'g'}[self.a.mode]);self.key('Enter')
        if self.a.fault=='cancel':
            self.p.fault='cancel'
            self.wait(lambda s,t:s.get('id')=='contest.running' and any(r.get('fault')=='cancel' for r in self.p.requests),10);self.key('C-c');self.finish();self.p.fault='none'
        else:self.finish()
        self.emit('result-menu',state=self.state())
        if self.a.fault!='cancel':
            self.key('Enter');self.capture('default-action');self.key('Escape')
        self.key('F1');self.key('NPage');self.key('Escape')
        # Read result via its labelled action; retain the initial default in telemetry.
        can_read='Read the result' in self.tm('capture-pane','-p','-t','review')
        if self.a.fault=='none':assert can_read, 'Finished result has no reader action'
        if can_read:
            self.key('v');self.wait(lambda s,t:s.get('surface')=='reader',5)
            self.capture('reader-title')
            for _ in range(100):
                before=self.tm('capture-pane','-p','-t','review');self.key('NPage')
                if self.tm('capture-pane','-p','-t','review')==before:break
            self.key('Escape')
        else:self.emit('no-readable-result',reason='No partial result offered after interruption or failure')
        self.key('Escape');self.text('/save');self.key('Enter');time.sleep(.4);self.capture('save')
        self.key('Escape');self.text(f'/export {self.a.mode}');self.key('Enter');self.key('Enter');self.wait(lambda s,t:(self.out/'squad-export.md').exists(),5);self.capture('export')
        assert (self.out/'squad-export.md').exists(), 'Export did not save a file'
        saved=[p for p in self.out.glob('*.md') if p.name!='squad-export.md']
        assert saved or not can_read, 'No saved result'
        assert all(p.read_text().startswith('# ') for p in saved), 'Saved result has no title'
        self.key('Escape');self.key('C-c')
        self.wait(lambda s,t:self.tm('display-message','-p','-t','review','#{pane_dead}').strip()=='1',10)
        exit_status=self.tm('display-message','-p','-t','review','#{pane_dead_status}').strip()
        assert exit_status=='0', f'App did not quit cleanly: {exit_status}'
        self.emit('clean-quit',exit_status=exit_status)
        self.launch(True);self.wait(lambda s,t:s.get('id') in ('room.ready','decision.ready','wizard.start') and 'Opening your room' not in t and ('SQUAD' in t or s.get('surface')=='decision'),10);self.capture('resumed')
        if self.a.fault in ('rate','format'):
            injected=[r for r in self.p.requests if r.get('fault')==self.a.fault]
            assert injected and all(r['model']=='fixture/member0' for r in injected), 'Member fault not exercised'
        self.emit('complete')
    def close(self):
        (self.out/'requests.json').write_text(json.dumps(self.p.requests,indent=2))
        sp.run(['tmux','-L',self.socket,'kill-server'],capture_output=True);self.p.close();self.log.close();(self.out/'provider.log').unlink(missing_ok=True)

def main():
    p=argparse.ArgumentParser();p.add_argument('--binary',required=True);p.add_argument('--provider',required=True);p.add_argument('--output',required=True);p.add_argument('--mode',required=True,choices=BUILD+BREAK);p.add_argument('--size',default='80x24');p.add_argument('--fault',default='none',choices=['none','cancel','rate','format']);p.add_argument('--followup',action='store_true');p.add_argument('--source-commit');a=p.parse_args()
    j=Journey(a)
    try:j.run()
    except Exception as error:j.capture('failure');j.emit('failure',error=str(error));raise
    finally:j.close()
if __name__=='__main__':main()
