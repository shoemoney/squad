import subprocess as sp, pathlib, time, json, tempfile, os, shlex, signal
E=pathlib.Path(__file__).resolve().parent
REPO=pathlib.Path.cwd(); SOCK='ux5-recover-'+str(os.getpid())
def log(**kw):
 with (E/'actions.jsonl').open('a') as f:f.write(json.dumps({'time':time.time(),**kw})+'\n')
def tm(*a,input=None):return sp.run(['tmux','-L',SOCK,*a],input=input,text=True,capture_output=True,check=(a[0]!='kill-session')).stdout
def cap(s,label):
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
  self.env={'PATH':os.environ['PATH'],'HOME':str(self.root/'home'),'TERM':'xterm-256color'}
  for line in lines:
   if line.startswith('export '):k,v=line[7:].split('=',1);self.env[k]=v.strip("'")
  (self.root/'home').mkdir();(self.root/'data').mkdir();self.launch(size=size)
  log(start=scenario,session=self.s,root=str(self.root),provider=self.p.pid,size=size)
 def launch(self,resume=False,size=(80,24),prefix=[]):
  args=prefix+['env','-i']+[k+'='+v for k,v in self.env.items()]+[str(REPO/'target/debug/squad'),'--env-file','/dev/null','--data-dir',str(self.root/'data')]+(['-r'] if resume else [])
  self.script=self.root/'launch.sh';self.script.write_text('#!/bin/bash\ncd '+shlex.quote(str(self.root/'home'))+'\n'+shlex.join(args)+'\nprintf "\\nEXIT %s\\n" "$?"\nsleep 120\n')
  tm('new-session','-d','-s',self.s,'-x',str(size[0]),'-y',str(size[1]),'bash '+str(self.script));time.sleep(2)
 def close(self):
  try:tm('kill-session','-t',self.s)
  except:pass
  self.p.terminate();self.p.wait(timeout=5);self.envout.close()
 def pid(self):
  # Identify only a child started by this room's pane shell.
  shell=int(tm('display-message','-p','-t',self.s,'#{pane_pid}').strip())
  return int(sp.check_output(['pgrep','-P',str(shell),'-x','squad'],text=True).strip())
if __name__=='__main__':
 for sc in ['auth-401','rate-429','server-500','partial-stream','one-member-offline','fail-once-429','fail-once-500','accounting-timeout','catalog-down','malformed','happy','slow']:
  r=Room(sc,size=(140,42) if sc in ['malformed','happy','slow'] else (80,24));s=r.s
  try:
   cap(s,sc+'--start')
   if sc=='catalog-down':continue
   prompt='@member0 @member1 Why test software?'
   if sc=='malformed':prompt='@all $rank prioritize by user impact\n--\nRepair data loss\nImprove search\nRefresh icons'
   if '\n' in prompt:
    tm('load-buffer','-',input=prompt);tm('paste-buffer','-p','-r','-t',s);log(session=s,paste=prompt);key(s,'Enter')
   else:enter(s,prompt)
   time.sleep(.6);cap(s,sc+'--working');time.sleep(9 if sc!='accounting-timeout' else 18);cap(s,sc+'--settled')
   if sc in ['fail-once-429','fail-once-500','auth-401','partial-stream']:
    key(s,'F6','Home');time.sleep(.3);cap(s,sc+'--selected');key(s,'t');time.sleep(.2);cap(s,sc+'--retrying');time.sleep(5);cap(s,sc+'--retried')
  finally:r.close()
