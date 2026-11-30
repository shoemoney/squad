import pathlib,subprocess as sp,tempfile,time,os,shlex,signal,json,urllib.request,sqlite3
E=pathlib.Path.cwd()/'docs/reports/ux-rounds/round-5-fixes-evidence';repo=pathlib.Path.cwd();state=pathlib.Path(tempfile.mkdtemp(prefix='r5-launcher-state-',dir='/var/tmp'))
def start():
 out=sp.check_output(['env','SQUAD_THEME=dark',str(repo/'scripts/offline-room.sh'),'--run','--scenario','stream-barrier','--state-dir',str(state),'--tmux','80x24'],text=True)
 words=shlex.split(out.strip().splitlines()[-1]);socket=words[words.index('-L')+1];session=words[words.index('-t')+1]
 return socket,session
socket,session=start()
def tm(*args):return sp.check_output(['tmux','-L',socket,*args],text=True)
def wait(text):
 for _ in range(400):
  try:pane=tm('capture-pane','-p','-t',session)
  except sp.CalledProcessError:time.sleep(.1);continue
  if text in pane:return pane
  time.sleep(.1)
 raise AssertionError('missing '+text)
def cap(label):
 for ext,args in [('txt',[]),('ansi',['-e'])]:(E/(label+'.'+ext)).write_text(tm('capture-pane','-p',*args,'-t',session))
 with (E/'actions.jsonl').open('a') as f:f.write(json.dumps({'time':time.time(),'launcher_capture':label,'socket':socket,'session':session,'state_dir':str(state),'geometry':tm('display-message','-p','-t',session,'#{pane_width}x#{pane_height}').strip()})+'\n')
try:
 wait('INPUT');tm('send-keys','-t',session,'-l','@member0 persistent launcher recovery');tm('send-keys','-t',session,'Enter');wait('FIRST_TOKEN');cap('after-launcher-first-token')
 parent=tm('display-message','-p','-t',session,'#{pane_pid}').strip();pid=int(sp.check_output(['pgrep','-P',parent,'-x','squad'],text=True).strip());os.kill(pid,signal.SIGKILL);time.sleep(1)
 assert state.joinpath('.squad-fixture').exists();socket,session=start();wait('FIRST_TOKEN');cap('after-launcher-resumed')
 env=dict(line.removeprefix('export ').split('=',1) for line in (state/'environment').read_text().splitlines());base=env['OPENROUTER_BASE_URL'].strip("'");urllib.request.urlopen(base.replace('api/v1/','fixture/release')).read();wait('completion after release');cap('after-launcher-released')
 db=sqlite3.connect(next((state/'data/sessions').glob('*/squad.db')));rows=db.execute('select status,count(*) from work group by status').fetchall();assert rows==[('completed',1)],rows
 with (E/'actions.jsonl').open('a') as f:f.write(json.dumps({'time':time.time(),'persistent_launcher_work':rows,'state_dir':str(state)})+'\n')
 tm('send-keys','-t',session,'C-c');time.sleep(1)
finally:
 try:sp.run(['tmux','-L',socket,'kill-session','-t',session],capture_output=True)
 except:pass
