"""Mac adaptation of review-kit Capture. PNGs are ANSI rasterizations, not screenshots.
Run with /tmp/squad-ux7-python/bin/python. Only synthetic loopback providers.
"""
import os, sys, time, json, shlex, hashlib, subprocess as sp
from pathlib import Path
from types import SimpleNamespace
ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT/'scripts/review-kit'))
from drive import Capture, decision_ready
import pyte
from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).resolve().parent
BIN = Path.home()/'squad-targets/ux7/release/squad'
PROVIDER = BIN.parent/'examples/mock_openrouter'
FONT = ImageFont.truetype('/System/Library/Fonts/Menlo.ttc', 14)
ANSI = {'black':'000000','red':'aa0000','green':'00aa00','brown':'aa5500','blue':'0000aa','magenta':'aa00aa','cyan':'00aaaa','white':'dddddd','brightblack':'555555','brightred':'ff5555','brightgreen':'55ff55','brightbrown':'ffff55','brightblue':'5555ff','brightmagenta':'ff55ff','brightcyan':'55ffff','brightwhite':'ffffff'}

def raster(ansi, path, width, height, theme):
    screen = pyte.Screen(width,height)
    pyte.Stream(screen).feed(ansi.rstrip("\n").replace('\n','\r\n'))
    fg,bg = ('10141c','e5e9f0') if theme == 'light' else ('e5e9f0','10141c')
    def rgb(s, fallback): return '#'+(fallback if s == 'default' else ANSI.get(s,s))
    im=Image.new('RGB',(width*9,height*19),'#'+bg); draw=ImageDraw.Draw(im)
    for y in range(height):
        for x in range(width):
            c=screen.buffer[y][x]; f,b=rgb(c.fg,fg),rgb(c.bg,bg)
            if c.reverse: f,b=b,f
            if getattr(c, "dim", False):
                f='#'+''.join(f'{int(f[i:i+2],16)//2:02x}' for i in (1,3,5))
            draw.rectangle((x*9,y*19,x*9+8,y*19+18),fill=b)
            draw.text((x*9,y*19),c.data,font=FONT,fill=f)
    im.save(path)

class Native(Capture):
    def __init__(self, name, size='80x24', theme='dark', scenario='happy', extra=None, no_key=False):
        self.extra=extra or {}; self.no_key=no_key
        super().__init__(SimpleNamespace(output=OUT/name, size=size,theme=theme,scenario=scenario,binary=BIN,provider=PROVIDER,source_commit=sp.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip()))
    def emit(self,event):
        if event.get('type')=='manifest':
            event.update(network='loopback fixture URLs, clean environment; NO OS network sandbox on macOS',capture='private tmux real PTY text/ANSI; pyte/Pillow Menlo rasterized PNG, not native screenshot',font='Menlo 14; 9x19 cells',display=None,settle='identical tmux text+SGR for 0.4s; poll 25ms; cap 2s; ignore numeric latency estimate when settled=false')
        super().emit(event)
    def launch(self,resume=False):
        env={'PATH':os.environ['PATH'],'HOME':str(self.state/'home'),'XDG_CONFIG_HOME':str(self.state/'home/config'),'XDG_DATA_HOME':str(self.state/'home/data'),'TERM':'xterm-256color','COLORTERM':'truecolor','LANG':'en_US.UTF-8','SQUAD_THEME':self.args.theme,'SQUAD_FX':'off',**self.provider.exports,**self.extra}
        if self.no_key: env.pop('OPENROUTER_API_KEY',None)
        if self.args.theme=='mono': env['NO_COLOR']='1'
        envfile=str(self.state/'home/review.settings') if self.no_key else '/dev/null'
        command=['env','-i',*[f'{k}={v}' for k,v in env.items()],str(BIN),'--env-file',envfile,'--data-dir',str(self.state/'data'),'--theme',self.args.theme]
        if resume: command.append('-r')
        wrapper=self.state/'launch.sh'; wrapper.write_text('#!/bin/sh\nstty -echo\nexec '+shlex.join(command)+'\n'); wrapper.chmod(0o700)
        if not resume:
            w,h=self.args.size.split('x')
            self.tm('new-session','-d','-s','review','-x',w,'-y',h,'-c',self.state/'results','sleep 86400')
            self.tm('set-option','-g','status','off'); self.tm('set-option','-g','remain-on-exit','on')
            self.tm('pipe-pane','-O','-t','review',shlex.join([sys.executable,str(ROOT/'scripts/review-kit/record.py'),str(self.out/'session.cast'),str(self.origin),w,h,str(self.out/'recorder-ready')]))
        self.tm('respawn-pane','-k','-t','review','-c',str(self.state/'results'),str(wrapper))
        time.sleep(.3)
        self.shot('resume' if resume else 'start',None,time.monotonic())
    def shot(self,label,key=None,sent=None):
        sent=sent or time.monotonic(); last=None; changed=time.monotonic(); deadline=sent+2
        while time.monotonic()<deadline:
            current=self.pane(True)
            if current!=last: last=current; changed=time.monotonic()
            if time.monotonic()-changed>=.4: break
            time.sleep(.025)
        self.n+=1; stem=f'{self.n:03d}-{label}'
        text=self.pane(); ansi=self.pane(True)
        (self.out/(stem+'.txt')).write_text(text); (self.out/(stem+'.ansi')).write_text(ansi)
        w,h=map(int,self.tm('display-message','-p','-t','review','#{pane_width}x#{pane_height}').strip().split('x'))
        raster(ansi,self.out/(stem+'.png'),w,h,self.args.theme)
        self.emit({'type':'step','key':key,'label':label,'sent_t':sent-self.origin,'settled':time.monotonic()-changed>=.4,'key_to_settled_seconds':changed-sent+.4,'frame':stem,'capture_t':time.monotonic()-self.origin})
        return text
    def help(self,label,key='F1'):
        self.send(key,label=label+'-help'); self.send('Escape',label=label+'-help-close')
    def command(self,text):
        self.tm('send-keys','-t','review','C-u')
        super().command(text)
    def close(self):
        super().close()
        # Do not commit disposable databases, launch environments or synthetic key exports.
        import shutil
        shutil.rmtree(self.state)
        (self.out/'provider.log').unlink(missing_ok=True)
        (self.out/'recorder-ready').unlink(missing_ok=True)

if __name__=='__main__':
    name=sys.argv[1]; size=sys.argv[2] if len(sys.argv)>2 else '80x24'
    c=Native(name,size,scenario=name.split('-80x')[0])
    try: c.scenario()
    finally: c.close()
