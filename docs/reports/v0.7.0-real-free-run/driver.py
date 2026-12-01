#!/usr/bin/env python3
"""Interactive, secret-safe real terminal evidence driver. No product changes.

Build squad/mock_openrouter first. Run `python3 driver.py --offline` to rehearse,
then `python3 driver.py --live`. Feed JSON commands on stdin; see dispatch().
Only --live reads aigate-key. Credentials stay in memory, tmux paste buffer (then
deleted), and the app's private temporary configuration, never this report tree.
"""
import argparse
import contextlib
import importlib.util
import json
import os
from pathlib import Path
import re
import shlex
import signal
import sqlite3
import subprocess as sp
import tempfile
import time
import threading
import urllib.request

ROOT = Path(__file__).resolve().parents[3]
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
             'COLORTERM':'truecolor','SQUAD_DAILY_MAX_USD':'0'}
        if self.provider:
            env.update(OPENROUTER_BASE_URL=self.provider.url,
                SQUAD_TEST_CATALOG_MODELS_URL=self.provider.url.removesuffix('/api/v1/')+'/test-catalog/models',
                SQUAD_TEST_CATALOG_HINTS_URL=self.provider.url.removesuffix('/api/v1/')+'/test-catalog/catalog.json')
        cmd=['env','-i',*[f'{k}={v}' for k,v in env.items()],str(ROOT/'target/debug/squad'),
             '--env-file',str(self.state/'settings.conf'),'--data-dir',str(self.state/'data')]
        if doctor:cmd+=['doctor']
        cmd+=list(flags)
        wrapper=self.state/'launch.sh'
        wrapper.write_text('#!/bin/sh\nstty -echo\n'+shlex.join(cmd)+'\ncode=$?\nprintf "\\n[PROCESS EXIT %s]\\n" "$code"\nexec /bin/sleep infinity\n')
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
        time.sleep(.15)
        text=self.pane();ansi=self.tm('capture-pane','-p','-e','-t','evidence')
        history=self.tm('capture-pane','-p','-S','-','-t','evidence')
        for s in (text,ansi,history):self.check_key(s)
        png=self.temp/(name+'.png')
        BASE.run('import','-display',':1','-window',self.window,png,env=ENV)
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
            with sqlite3.connect(path.as_uri()+'?mode=ro',uri=True) as db:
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
            if self.secret[:8].encode() in path.read_bytes():bad.append(path.name)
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
            self.write('fixture-requests.json',self.provider.requests)
            self.provider.close()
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


def main():
    p=argparse.ArgumentParser(description=__doc__)
    g=p.add_mutually_exclusive_group(required=True);g.add_argument('--live',action='store_true');g.add_argument('--offline',action='store_true')
    p.add_argument('--output',type=Path)
    args=p.parse_args()
    out=(args.output or Path(__file__).parent/('live' if args.live else 'rehearsal')).resolve();out.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='squad-real-free-') as temp:
        d=Driver(out,Path(temp),args.live)
        try:
            for line in __import__('sys').stdin:
                try:
                    c=json.loads(line);result=d.dispatch(c);print(json.dumps({'result':result}),flush=True)
                    if c['op']=='close':break
                except Exception as e:
                    # Exception text from HTTP clients must never include secrets.
                    msg=str(e).replace(d.secret,'<REDACTED>');d.check_key(msg)
                    print(json.dumps({'error':type(e).__name__,'message':msg}),flush=True)
        finally:d.close()

if __name__=='__main__':main()
