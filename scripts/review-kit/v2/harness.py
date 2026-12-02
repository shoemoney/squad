"""Owned offline processes, structural waits, explicit rasterized captures."""
import contextlib, hashlib, json, os, re, shlex, signal, sqlite3, subprocess as sp, sys, time
from pathlib import Path
import pyte
from PIL import Image, ImageDraw, ImageFont
from core import Journal, Segments
HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[2]

class Fixture:
    def __init__(self,binary,root,scenario="happy",members=4):
        self.binary,self.root,self.members=Path(binary),root,members
        self.port=0; self.start(scenario)
    def start(self,scenario):
        self.scenario=scenario
        self.log=open(self.root/"fixture-exports.private","w+")
        self.proc=sp.Popen([str(self.binary),"--scenario",scenario,"--members",str(self.members),"--delay-ms","50","--port",str(self.port)],stdout=self.log,stderr=sp.DEVNULL,env={"PATH":os.environ["PATH"]})
        end=time.monotonic()+10
        while time.monotonic()<end:
            self.log.seek(0); text=self.log.read()
            if match:=re.search(r"http://127.0.0.1:(\d+)/api/v1/",text):
                self.port=int(match[1]); self.env={}
                for line in text.splitlines():
                    if line.startswith("export "):
                        key,value=line[7:].split("=",1); self.env[key]=shlex.split(value)[0]
                return
            if self.proc.poll() is not None: raise RuntimeError("Fixture exited: "+scenario)
            time.sleep(.02)
        raise TimeoutError("Fixture startup: "+scenario)
    def restart(self,scenario):
        self.close(); self.start(scenario)
    def close(self):
        if self.proc.poll() is None: self.proc.terminate()
        self.proc.wait(timeout=5); self.log.close()

COLORS=dict(zip(['black','red','green','brown','blue','magenta','cyan','white','brightblack','brightred','brightgreen','brightbrown','brightblue','brightmagenta','brightcyan','brightwhite'],['000000','aa0000','00aa00','aa5500','0000aa','aa00aa','00aaaa','dddddd','555555','ff5555','55ff55','ffff55','5555ff','ff55ff','55ffff','ffffff']))
def raster(ansi,path,w,h):
    screen=pyte.Screen(w,h); pyte.Stream(screen).feed(ansi.rstrip("\n").replace("\n","\r\n"))
    im=Image.new("RGB",(w*9,h*19+24),"#10141c"); draw=ImageDraw.Draw(im)
    font=ImageFont.truetype("/System/Library/Fonts/Menlo.ttc",14)
    draw.text((3,1),"RASTERISED PTY — NOT A NATIVE SCREENSHOT",font=font,fill="#ffffff")
    def color(c,default): return '#'+(default if c=='default' else COLORS.get(c,c))
    for y in range(h):
        for x in range(w):
            c=screen.buffer[y][x]; fg,bg=color(c.fg,'e5e9f0'),color(c.bg,'10141c')
            if c.reverse: fg,bg=bg,fg
            draw.rectangle((x*9,y*19+24,x*9+8,y*19+42),fill=bg)
            draw.text((x*9,y*19+24),c.data,font=font,fill=fg)
    im.save(path)

class Run:
    def __init__(self,binary,out,size,scenario="happy",setup=False,extra=None,members=4):
        self.binary=Path(binary).resolve(); self.out=Path(out); self.out.mkdir(parents=True,exist_ok=False)
        self.state_dir=self.out/"private"; self.state_dir.mkdir(mode=0o700)
        self.results=self.state_dir/"results"; self.results.mkdir()
        self.home=self.state_dir/"home"; self.home.mkdir()
        self.fixture=Fixture(self.binary.parent/"examples/mock_openrouter",self.state_dir,scenario,members)
        self.w,self.h=size; self.socket="kit3-"+str(os.getpid())+'-'+str(time.monotonic_ns()); self.n=0
        self.journal=Journal(self.out/"events.jsonl"); self.segments=Segments(self.journal,self.out,self.tm,self.w,self.h)
        self.env={"PATH":os.environ["PATH"],"HOME":str(self.home),"XDG_CONFIG_HOME":str(self.home/"config"),"XDG_DATA_HOME":str(self.home/"data"),"TERM":"xterm-256color","LANG":"en_US.UTF-8","COLORTERM":"truecolor","SQUAD_REVIEW_STATE":str(self.out/"states.jsonl"),"SQUAD_FX":"off",**self.fixture.env,**(extra or {})}
        if setup: self.env.pop("OPENROUTER_API_KEY",None)
        self.setup=setup
        self.tm("new-session","-d","-s","review","-x",str(self.w),"-y",str(self.h),"sleep 86400")
        self.tm("set-option","-g","status","off"); self.tm("set-option","-g","remain-on-exit","on")
    def tm(self,*args): return sp.check_output(["tmux","-L",self.socket,*args],text=True,stderr=sp.DEVNULL)
    def launch(self,resume=False,extra_args=()):
        command=['env','-i',*[f'{k}={v}' for k,v in self.env.items()],str(self.binary),'--env-file',str(self.home/'review.settings') if self.setup else '/dev/null','--data-dir',str(self.state_dir/'data'),*extra_args]
        if not self.setup: command.append('--no-ping')
        if resume: command.append('-r')
        wrapper=self.state_dir/'launch.sh'
        wrapper.write_text('#!/bin/sh\nsleep 0.15\nstty -g > '+shlex.quote(str(self.out/'stty-before'))+'\n'+shlex.join(command)+'\nkit_rc=$?\nstty -g > '+shlex.quote(str(self.out/'stty-after'))+'\nprintf "%s" "$kit_rc" > '+shlex.quote(str(self.out/'exit-code'))+'\nexit "$kit_rc"\n')
        wrapper.chmod(0o700)
        self.tm('respawn-pane','-k','-t','review','-c',str(self.results),str(wrapper))
        self.segments.attach('review',HERE.parent/'record.py',sys.executable)
        self.wait(lambda s:bool(s),15)
    def state(self):
        path=self.out/'states.jsonl'
        if not path.exists(): return {}
        rows=path.read_text().splitlines()
        for line in reversed(rows):
            try: return json.loads(line)['state']
            except (ValueError,KeyError): continue
        return {}
    def wait(self,predicate,timeout=20):
        if isinstance(predicate,str): identifier=predicate; predicate=lambda s:s.get('id')==identifier
        end=time.monotonic()+timeout
        while time.monotonic()<end:
            state=self.state()
            if predicate(state): return state
            if (self.out/'exit-code').exists(): raise RuntimeError('App exited before expected state; code '+(self.out/'exit-code').read_text())
            time.sleep(.02)
        raise TimeoutError('Structural state expectation missed; last='+json.dumps(self.state()))
    def send(self,key=None,text=None,label='input'):
        before=self.state(); self.journal.emit('dispatch',key=key,text_bytes=len(text.encode()) if text else 0,before=before)
        if text is None: self.tm('send-keys','-t','review',key)
        else: self.tm('send-keys','-t','review','-l',text)
        time.sleep(.10)
        return self.shot(label)
    def shot(self,label):
        time.sleep(.035); self.n+=1; stem=f'{self.n:03d}-{label}'
        text=self.tm('capture-pane','-p','-t','review'); ansi=self.tm('capture-pane','-p','-e','-t','review')
        (self.out/(stem+'.txt')).write_text(text); (self.out/(stem+'.ansi')).write_text(ansi)
        raster(ansi,self.out/(stem+'.png'),self.w,self.h)
        self.journal.emit('capture',frame=stem,state=self.state(),backend='rasterised')
        return self.state()
    def command(self,text):
        self.tm('send-keys','-t','review','C-u'); self.send(text=text,label='draft'); return self.send('Enter',label='submit')
    def contest(self):
        self.wait('wizard.start'); self.send('c',label='chat'); self.command('@all $tournament Design a synthetic bounded queue')
        return self.settled()
    def settled(self):
        end=time.monotonic()+35
        while time.monotonic()<end:
            state=self.state()
            if state.get('id') in ('decision.ready','failure.ready'): self.shot('decision'); return state
            if state.get('id') in ('decision.admission','cost.confirmation'): self.send('Enter',label='admit')
            time.sleep(.03)
        raise TimeoutError('Contest did not reach structural decision: '+json.dumps(self.state()))
    def quit(self):
        if not (self.out/'exit-code').exists():
            self.send('C-c',label='interrupt')
            if self.state().get('id')=='contest.running': self.wait(lambda s:s.get('id')!='contest.running',10)
            if not (self.out/'exit-code').exists(): self.send('C-c',label='quit')
        end=time.monotonic()+5
        while not (self.out/'exit-code').exists() and time.monotonic()<end: time.sleep(.02)
    def restore(self):
        self.quit(); before=(self.out/'stty-before').read_text(); after=(self.out/'stty-after').read_text()
        # Recorder drains asynchronously after the application exits.
        time.sleep(.15)
        output=''.join(json.loads(l)[2] for p in sorted(self.out.glob('segment-*.cast')) for l in p.read_text().splitlines()[1:])
        result={'stty_equal':before==after,'alternate_screen_left':'\x1b[?1049l' in output,'cursor_shown':'\x1b[?25h' in output}
        (self.out/'restoration.json').write_text(json.dumps(result,indent=2))
        assert all(result.values()),result
        return result
    def close(self):
        with contextlib.suppress(Exception): self.tm('kill-server')
        self.fixture.close(); self.journal.close()
        self.results.chmod(0o700)
