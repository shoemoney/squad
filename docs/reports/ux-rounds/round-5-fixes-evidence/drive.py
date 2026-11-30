import subprocess as sp, pathlib, time, json, tempfile, os, shlex, signal
E=pathlib.Path.cwd()/'docs/reports/ux-rounds/round-5-fixes-evidence'
REPO=pathlib.Path.cwd(); SOCK='ux5-recover-'+str(os.getpid())
def log(**kw):
 with (E/'actions.jsonl').open('a') as f:f.write(json.dumps({'time':time.time(),**kw})+'\n')
def tm(*a,input=None):return sp.run(['tmux','-L',SOCK,*a],input=input,text=True,capture_output=True,check=(a[0]!='kill-session')).stdout
def cap(s,label):
 log(geometry=tm('display-message','-p','-t',s,'#{pane_width}x#{pane_height}').strip(),label=label)
 for ext,args in [('txt',[]),('ansi',['-e'])]:
  (E/(label+'.'+ext)).write_text(tm('capture-pane','-p',*args,'-t',s))
 log(session=s,capture=label)
def key(s,*keys):
 tm('send-keys','-t',s,*keys);log(session=s,keys=keys)
def text(s,t):
 tm('send-keys','-t',s,'-l',t);log(session=s,text=t)
def enter(s,t):text(s,t);key(s,'Enter')
class Room:
 def __init__(self,scenario,size=(80,24),delay=None):
  self.root=pathlib.Path(tempfile.mkdtemp(prefix='ux5-recover-',dir='/var/tmp')); self.scenario=scenario
  self.envout=(self.root/'environment').open('w');cmd=[str(REPO/'target/debug/examples/mock_openrouter'),'--scenario',scenario]
  if delay:cmd+=['--delay-ms',str(delay)]
  self.p=sp.Popen(cmd,stdout=self.envout);self.s='r'+str(self.p.pid)
  for _ in range(200):
   lines=(self.root/'environment').read_text().splitlines()
   if lines and lines[-1]=='export SQUAD_DEBATE_CONFIRM_USD=100':break
   time.sleep(.05)
  self.env={'PATH':os.environ['PATH'],'HOME':str(self.root/'home'),'TERM':'xterm-256color','SQUAD_THEME':'dark'}
  for line in lines:
   if line.startswith('export '):k,v=line[7:].split('=',1);self.env[k]=v.strip("'")
  (self.root/'home').mkdir();(self.root/'data').mkdir();self.launch(size=size)
  log(start=scenario,session=self.s,root=str(self.root),provider=self.p.pid,size=size)
 def launch(self,resume=False,size=(80,24),prefix=[]):
  args=prefix+['env','-i']+[k+'='+v for k,v in self.env.items()]+[str(REPO/'target/debug/squad'),'--env-file','/dev/null','--data-dir',str(self.root/'data')]+(['-r'] if resume else [])
  self.script=self.root/'launch.sh';self.script.write_text('#!/bin/bash\ncd '+shlex.quote(str(self.root/'home'))+'\n'+shlex.join(args)+'\nprintf "\\nEXIT %s\\n" "$?"\nsleep 120\n')
  tm('new-session','-d','-s',self.s,'-x',str(size[0]),'-y',str(size[1]),'bash '+str(self.script));tm('set-option','-g','status','off');tm('resize-window','-t',self.s,'-x',str(size[0]),'-y',str(size[1]));time.sleep(2)
  for _ in range(400):
   if 'INPUT' in tm('capture-pane','-p','-t',self.s):break
   time.sleep(.1)
  else:raise RuntimeError('TUI did not reach composer')
 def close(self):
  try:tm('kill-session','-t',self.s)
  except:pass
  self.p.terminate();self.p.wait(timeout=5);self.envout.close()
 def pid(self):
  # Identify only a child started by this room's pane shell.
  shell=int(tm('display-message','-p','-t',self.s,'#{pane_pid}').strip())
  return int(sp.check_output(['pgrep','-P',str(shell),'-x','squad'],text=True).strip())

