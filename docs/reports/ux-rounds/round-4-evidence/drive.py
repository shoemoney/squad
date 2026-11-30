"""Review-only driver. Uses the real offline launcher and private tmux r4.
Run helpers via: exec(open(...).read()); launch(...); keys(...); capture(...).
Captures include plain and ANSI cells; actions.jsonl records exact input.
"""
import os, subprocess as s, time, json, pathlib
E=pathlib.Path('docs/reports/ux-rounds/round-4-evidence').resolve()
ROOT=E.parents[3]
def record(**kw):
    with (E/'actions.jsonl').open('a') as f: f.write(json.dumps(dict(t=time.time(),**kw))+'\n')
def tm(*a): return s.check_output(['/usr/bin/tmux','-L','r4',*map(str,a)],text=True)
def launch(name,scenario='happy',size='100x30',**presentation):
    env=os.environ.copy()
    for k in ['NO_COLOR','COLORTERM','SQUAD_THEME']: env.pop(k,None)
    env.update(presentation); env['PATH']='/tmp/r4bin:'+env['PATH']
    out=s.check_output(['scripts/offline-room.sh','--run','--scenario',scenario,'--tmux',size],env=env,text=True)
    target=out.strip().split()[-1]; tm('rename-session','-t',target,name)
    record(action='launch',target=name,scenario=scenario,size=size,presentation=presentation,command=out.strip())
    time.sleep(1.5); capture(name,'initial'); return name
def keys(target,*k,wait=.2):
    
    for key in k:
        tm('send-keys','-t',target,key); time.sleep(.15)
    record(action='keys',target=target,keys=k); time.sleep(wait)
def text(target,value,wait=.15):
    tm('send-keys','-t',target,'-l',value); record(action='literal',target=target,value=value); time.sleep(wait)
def command(target,value,wait=1): text(target,value); keys(target,'Enter',wait=wait)
def capture(target,label):
    stem=E/(target+'--'+label)
    stem.with_suffix('.txt').write_text(tm('capture-pane','-p','-t',target))
    stem.with_suffix('.ansi').write_text(tm('capture-pane','-p','-e','-t',target))
    record(action='capture',target=target,label=label)
    return stem.with_suffix('.txt').read_text()
def resize(target,w,h):
    tm('resize-window','-t',target,'-x',w,'-y',h);record(action='resize',target=target,width=w,height=h);time.sleep(.3)
def paste(target,value):
    f=E/'paste-input.txt';f.write_text(value);tm('load-buffer',str(f));tm('paste-buffer','-p','-r','-t',target);record(action='paste',target=target,value=value);time.sleep(.3)
