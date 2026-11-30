#!/usr/bin/env python3
"""Review driver. Only fixture-owned configuration enters the app."""
import os,sys,json,subprocess as sp,tempfile,time,pathlib,shlex
repo=pathlib.Path(__file__).resolve().parents[5]
ev=pathlib.Path(__file__).resolve().parent
state=pathlib.Path('/tmp/squad-journey-state.json')
def run(args,**kw): return sp.run(args,text=True,capture_output=True,**kw)
def log(action,**kw):
 with (ev/'actions.jsonl').open('a') as f:f.write(json.dumps(dict(time=time.time(),action=action,**kw))+'\n')
def tm(*args):
 r=run(['tmux','-L','journey-r5',*args]);
 if r.returncode: raise RuntimeError(r.stderr)
 return r.stdout
cmd=sys.argv[1]; a=sys.argv[2:]
if cmd=='start':
 root=pathlib.Path(tempfile.mkdtemp(prefix='squad-journey-')); (root/'home').mkdir();(root/'data').mkdir()
 out=(root/'provider.txt').open('w')
 provider=sp.Popen([str(repo/'target/debug/examples/mock_openrouter'),'--scenario',a[0] if a else 'happy','--members','12'],stdout=out,start_new_session=True)
 for _ in range(100):
  raw=(root/'provider.txt').read_text()
  if raw.endswith('export SQUAD_DEBATE_CONFIRM_USD=100\n'):break
  time.sleep(.1)
 env={'PATH':os.environ['PATH'],'HOME':str(root/'home'),'TERM':'xterm-256color','COLORTERM':'truecolor'}
 for line in raw.splitlines():
  k,v=line.removeprefix('export ').split('=',1);env[k]=shlex.split(v)[0]
 s=dict(root=str(root),env=env,provider=provider.pid)
 state.write_text(json.dumps(s));state.chmod(0o600)
 launch=root/'launch.sh';launch.write_text('#!/bin/bash\ncd '+shlex.quote(str(root/'home'))+'\nexec env -i '+ ' '.join(shlex.quote(k+'='+v) for k,v in env.items())+' '+shlex.quote(str(repo/'target/debug/squad'))+' --env-file /dev/null --data-dir '+shlex.quote(str(root/'data'))+' "$@"\n');launch.chmod(0o700)
 tm('new-session','-d','-s','review','-x','80','-y','24',str(launch))
 sp.Popen(['xterm','-T','Squad journey round 5','-fa','DejaVu Sans Mono','-fs','11','-geometry','80x24','-e','tmux','-L','journey-r5','attach','-t','review'],env={**os.environ,'DISPLAY':':1'},stdout=sp.DEVNULL,stderr=sp.DEVNULL)
 log('start',scenario=a or ['happy'],size='80x24',members=12);time.sleep(2)
else:
 s=json.loads(state.read_text());root=pathlib.Path(s['root'])
 if cmd=='text':tm('send-keys','-t','review','-l',a[0]);log('literal',text=a[0],keystrokes=len(a[0]))
 elif cmd=='key':tm('send-keys','-t','review',*a);log('keys',keys=a,keystrokes=len(a))
 elif cmd=='paste':
  tm('set-buffer',a[0]);tm('paste-buffer','-p','-r','-t','review');log('bracketed paste',text=a[0],keystrokes=1)
 elif cmd=='cap':
  (ev/(a[0]+'.txt')).write_text(tm('capture-pane','-p','-t','review'))
  (ev/(a[0]+'.ansi')).write_text(tm('capture-pane','-p','-e','-t','review'))
  wid=run(['xdotool','search','--name','^Squad journey round 5$'],env={**os.environ,'DISPLAY':':1'}).stdout.splitlines()
  if wid:run(['import','-display',':1','-window',wid[-1],str(ev/(a[0]+'.png'))])
  log('capture',name=a[0]);print((ev/(a[0]+'.txt')).read_text())
 elif cmd=='xkey':
  wid=run(['xdotool','search','--name','^Squad journey round 5$'],env={**os.environ,'DISPLAY':':1'}).stdout.splitlines()[-1]
  print(run(['xdotool','key','--window',wid,*a],env={**os.environ,'DISPLAY':':1'}).stderr);log('X11 keys',keys=a,keystrokes=len(a))
 elif cmd=='resize':
  wid=run(['xdotool','search','--name','^Squad journey round 5$'],env={**os.environ,'DISPLAY':':1'}).stdout.splitlines()[-1]
  run(['xdotool','windowsize','--usehints',wid,*a],env={**os.environ,'DISPLAY':':1'});log('resize',size=a)
 elif cmd=='cli':
  r=run([str(repo/'target/debug/squad'),'--env-file','/dev/null','--data-dir',str(root/'data'),*a],env=s['env'],cwd=root/'home',timeout=40)
  name='cli-'+('-'.join(a).replace('/','_') or 'default');(ev/(name+'.txt')).write_text(r.stdout+r.stderr+'\nexit='+str(r.returncode));print(r.stdout+r.stderr);log('CLI',args=a,exit=r.returncode)
