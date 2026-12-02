import sys, os, json, time, shlex, subprocess as sp, re, hashlib, importlib.util
from pathlib import Path
ROOT=Path.cwd(); OUT=ROOT/'docs/reports/ux-rounds/round-8-evidence'; TEMP=Path('/tmp/squad-ux8'); TEMP.mkdir(exist_ok=True)
sys.path[:0]=[str(ROOT/'scripts/review-kit/v2'),str(ROOT/'scripts/review-kit')]
from core import States, Journal, Segments, help_contract, visible_controls, acknowledge
from provider import Provider
import pyte
from PIL import Image,ImageDraw,ImageFont
BIN=Path.home()/'squad-targets/ux8/release/squad'; MOCK=BIN.parent/'examples/mock_openrouter'
P=None; C=None; audits=[]
class Capture:
 def __init__(self,name,size='80x24',theme='dark',setup=False,extra=None,flags=()):
  global P
  self.name=name; self.w,self.h=map(int,size.split('x')); self.theme=theme; self.out=OUT/name; self.out.mkdir(exist_ok=False)
  self.socket='ux8-'+str(os.getpid()); self.seq=0; self.statepath=self.out/'states.jsonl'; self.journal=Journal(self.out/'events.jsonl')
  self.home=TEMP/name; self.home.mkdir(exist_ok=True); (self.home/'data').mkdir(exist_ok=True)
  env={'PATH':os.environ['PATH'],'HOME':str(self.home),'XDG_CONFIG_HOME':str(self.home/'config'),'XDG_DATA_HOME':str(self.home/'local'),'TERM':'xterm-256color','COLORTERM':'truecolor','LANG':'en_US.UTF-8','SQUAD_FX':'off','SQUAD_REVIEW_STATE':str(self.statepath),'SQUAD_THEME':theme,**P.exports}
  if setup: env={k:v for k,v in env.items() if k not in ('OPENROUTER_API_KEY',) and not k.startswith('SQUAD_MODEL_') and k!='SQUAD_JUDGE_MODEL'}
  if theme=='mono': env['NO_COLOR']='1'
  env.update(extra or {})
  env.update(DYLD_INSERT_LIBRARIES='/tmp/squad-ux8-egress.dylib',KIT2_EGRESS_LOG=str(self.out/'egress.jsonl'),KIT2_ALLOWED_DESTINATIONS=f'127.0.0.1:{P.server.server_port}')
  self.tm('new-session','-d','-s','review','-x',str(self.w),'-y',str(self.h),'-c',str(self.home),'sleep 86400');self.tm('set-option','-g','status','off');self.tm('set-option','-g','remain-on-exit','on')
  Segments(self.journal,self.out,self.tm,self.w,self.h).attach('review',ROOT/'scripts/review-kit/record.py',sys.executable)
  cmd=['env','-i',*[f'{k}={v}' for k,v in env.items()],str(BIN),'--env-file','/dev/null','--data-dir',str(self.home/'data'),*flags]
  self.tm('respawn-pane','-k','-t','review',shlex.join(cmd)); time.sleep(.4)
  self.states=States(self.statepath)
 def tm(self,*a): return sp.check_output(['tmux','-L',self.socket,*a],text=True,stderr=sp.DEVNULL)
 def text(self): return self.tm('capture-pane','-p','-t','review')
 def state(self):
  try:return json.loads(self.statepath.read_text().splitlines()[-1])['state']
  except:return {}
 def wait(self,id,timeout=30):
  end=time.monotonic()+timeout
  while time.monotonic()<end:
   if self.state().get('id')==id and self.state().get('surface')!='help': time.sleep(.1); return self.state()
   time.sleep(.02)
  self.shot('TIMEOUT-'+id);raise TimeoutError(id)
 def send(self,key,delay=.15):
  self.journal.emit('input',key=key);self.tm('send-keys','-t','review',key);time.sleep(delay)
 def paste(self,text):
  self.journal.emit('paste',text='<synthetic-key>' if 'key' in text else text);self.tm('send-keys','-t','review','-l',text);time.sleep(.12)
 def command(self,text):self.paste(text);self.send('Enter')
 def shot(self,label):
  self.seq+=1; stem=f'{self.seq:03d}-{label}';text=self.text();ansi=self.tm('capture-pane','-p','-e','-t','review')
  (self.out/(stem+'.txt')).write_text(text);(self.out/(stem+'.ansi')).write_text(ansi)
  screen=pyte.Screen(self.w,self.h);stream=pyte.Stream(screen);stream.feed(ansi.replace('\n','\r\n'))
  im=Image.new('RGB',(self.w*10,self.h*20+24),'#ffffff' if self.theme=='light' else '#10141c');draw=ImageDraw.Draw(im);font=ImageFont.truetype('/System/Library/Fonts/Menlo.ttc',14)
  colors={'black':'#000000','red':'#aa0000','green':'#00aa00','brown':'#aa5500','blue':'#0000aa','magenta':'#aa00aa','cyan':'#00aaaa','white':'#dddddd','brightblack':'#555555','brightred':'#ff5555','brightgreen':'#55ff55','brightbrown':'#ffff55','brightblue':'#5555ff','brightmagenta':'#ff55ff','brightcyan':'#55ffff','brightwhite':'#ffffff'}
  def color(c,bg=False):
   if c=='default': return ('#ffffff' if bg else '#111111') if self.theme=='light' else ('#10141c' if bg else '#e5e9f0')
   return '#'+c if re.fullmatch('[0-9a-f]{6}',c) else colors.get(c,'#888888')
  draw.text((4,1),'RASTERISED PTY • NOT A NATIVE SCREENSHOT',font=font,fill='#888888')
  for y in range(self.h):
   for x in range(self.w):
    ch=screen.buffer[y][x];fg,bg=color(ch.fg),color(ch.bg,True)
    if ch.reverse:fg,bg=bg,fg
    draw.rectangle((x*10,y*20+24,x*10+9,y*20+43),fill=bg);draw.text((x*10,y*20+24),ch.data,font=font,fill=fg)
  im.save(self.out/(stem+'.png'));self.journal.emit('capture',frame=stem,state=self.state(),geometry=f'{self.w}x{self.h}',backend='labelled ANSI rasteriser');print(self.name,stem,self.state(),flush=True);return text
 def resize(self,w,h):self.tm('resize-window','-t','review','-x',str(w),'-y',str(h));self.w=w;self.h=h;time.sleep(.2)
 def audit(self,label):
  origin=self.state();before=self.text();self.shot(label+'-origin');results=[]
  for k in ['?','F1']:
   self.send(k);opened=self.state().get('surface')=='help';helptext=self.shot(label+'-help-'+('question' if k=='?' else 'F1'));self.send('Escape' if opened else 'BSpace');after=self.state();restored=after==origin
   results.append({'key':k,'opened':opened,'structural_restored':restored,'text_restored':self.text()==before,'topic':helptext})
  audits.append({'label':label,'run':self.name,'origin':origin,'results':results});(OUT/'help-live.json').write_text(json.dumps(audits,indent=2))
 def close(self):
  self.tm('kill-server');self.journal.close()
def start_provider(scenario='happy'):
 global P
 if P:P.close()
 path=TEMP/('provider-'+str(time.time_ns()));path.mkdir();P=Provider(MOCK,path,scenario)
def start(name,**kw):
 global C
 if C:C.close()
 C=Capture(name,**kw);return C
print('Harness ready',flush=True)
