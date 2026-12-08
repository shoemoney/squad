from drive import *
import sqlite3,urllib.request,fcntl

def pane(s):return tm('capture-pane','-p','-t',s)
def wait(s,phrase,timeout=15):
 start=time.time()
 while time.time()-start<timeout:
  if phrase in pane(s):return
  time.sleep(.15)
 raise AssertionError('Missing '+phrase+' in '+pane(s))
def paste(s,p):tm('load-buffer','-',input=p);tm('paste-buffer','-p','-r','-t',s);key(s,'Enter')
def palette(s,query):key(s,'C-p');time.sleep(.1);text(s,query);time.sleep(.15)
def quitpane(r,label=None):
 key(r.s,'C-c');time.sleep(1)
 if label:cap(r.s,label)
 tm('kill-session','-t',r.s)

r=Room('happy');s=r.s
try:
 cap(s,'after-empty');enter(s,'/help commands');time.sleep(.3);cap(s,'after-commands');key(s,'PageDown');time.sleep(.2);cap(s,'after-commands-scopes');key(s,'Escape')
 palette(s,'');cap(s,'after-palette');key(s,'Escape')
 palette(s,'session');cap(s,'after-session-palette');key(s,'Enter');time.sleep(.3);cap(s,'after-session-picker-one');key(s,'Escape')
 key(s,'F8');time.sleep(.2);cap(s,'after-models');key(s,'q');key(s,'F12');time.sleep(.2);cap(s,'after-diagnostics');key(s,'q');key(s,'F1');time.sleep(.2);cap(s,'after-help-close');key(s,'q')
 enter(s,'@all $debate tabs or spaces');wait(s,'Choose',20);key(s,'F1');time.sleep(.2);cap(s,'after-pick-help');key(s,'Escape')
 # Exercise the real doctor and help routes without inherited secrets.
 for cmd in [['help','--help'],['doctor','--online']]:
  out=sp.run([str(REPO/'target/debug/squad'),'--env-file','/dev/null','--data-dir',str(r.root/'cli'),*cmd],env=r.env,cwd=r.root/'home',text=True,capture_output=True)
  (E/('after-cli-'+cmd[0]+'.txt')).write_text(out.stdout+out.stderr+'\nEXIT '+str(out.returncode));assert out.returncode==0
finally:r.close()

r=Room('accounting-timeout');s=r.s
try:
 enter(s,'@member0 Why test software?');time.sleep(17);cap(s,'after-accounting');enter(s,'/help participants');time.sleep(.3);cap(s,'after-budget-help')
finally:r.close()

# Two real rooms, a locked target, then round-trip draft preservation.
r=Room('happy');s=r.s
try:
 enter(s,'@member0 FIRST session marker');wait(s,'SOURCE_fixture/member0')
 first=sqlite3.connect(r.root/'data'/'sessions.db').execute('select id from sessions order by opened desc').fetchone()[0]
 quitpane(r);r.launch();s=r.s
 enter(s,'@member0 SECOND session marker');wait(s,'SOURCE_fixture/member0')
 second=sqlite3.connect(r.root/'data'/'sessions.db').execute('select id from sessions order by opened desc').fetchone()[0]
 text(s,'draft belongs to SECOND');palette(s,'sessions');key(s,'Enter');time.sleep(.3);cap(s,'after-sessions-list');key(s,'Down')
 lock=open(r.root/'data'/'sessions'/first/'main.lock','r+');fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
 key(s,'Enter');wait(s,'Could not switch sessions',15);cap(s,'after-session-locked');assert 'draft belongs to SECOND' in pane(s)
 fcntl.flock(lock,fcntl.LOCK_UN);lock.close();key(s,'Escape')
 palette(s,'sessions');key(s,'Enter');time.sleep(.2)
 # Failed opens do not update recency; the first room remains the second entry.
 key(s,'Down','Enter');wait(s,'FIRST session marker',20);cap(s,'after-switched-first')
 palette(s,'sessions');key(s,'Enter');time.sleep(.2);key(s,'Down','Enter');wait(s,'draft belongs to SECOND',20);cap(s,'after-switch-restored-draft')
 quitpane(r,'after-session-exit')
 # Exit output must identify the second room, which was the last room used.
 log(session_round_trip={'first':first,'second':second,'draft_retained':True})
finally:r.close()

r=Room('stream-barrier');s=r.s
try:
 enter(s,'@member0 test recovery');wait(s,'FIRST_TOKEN',10);cap(s,'after-first-token-barrier')
 os.kill(r.pid(),signal.SIGKILL);time.sleep(.3);cap(s,'after-first-token-killed');tm('kill-session','-t',s)
 r.launch(resume=True);s=r.s;wait(s,'FIRST_TOKEN',10);cap(s,'after-first-token-resumed')
 urllib.request.urlopen(r.env['OPENROUTER_BASE_URL'].replace('api/v1/','fixture/release')).read()
 wait(s,'completion after release',10);cap(s,'after-first-token-released')
 db=sqlite3.connect(next((r.root/'data'/'sessions').glob('*/squad.db')))
 log(barrier_work=db.execute('select status,count(*) from work group by status').fetchall())
finally:r.close()

for mode,prompt in [('prd','@all $bass_ackwards_prd Our CLI is installed by 1000 teams'),('tune','@all $tune Answer in one concise sentence\n--\nSummarize a support ticket'),('readback','@all $readback The service retains records.'),('census','@all $census Launch one region first')]:
 r=Room('happy');s=r.s
 try:
  paste(s,prompt)
  last=0;deadline=time.time()+110
  while time.time()<deadline:
   paths=list((r.root/'data'/'sessions').glob('*/squad.db'))
   if paths:
    db=sqlite3.connect(paths[0])
    try:row=db.execute('select active,state_json from contests order by rowid desc limit 1').fetchone()
    except sqlite3.OperationalError:time.sleep(.3);continue
    if row:
     state=json.loads(row[1]);
     if row[0]==0:break
     if 'WAITING' in str(state.get('status',state.get('state',''))) or 'AWAITING_HUMAN' in str(state.get('status',state.get('state',''))):
      if time.time()-last>2:enter(s,'/continue');last=time.time()
   time.sleep(.3)
  cap(s,'after-'+mode+'-help-example')
  assert row and row[0]==0,(mode,row)
  failures=db.execute('select kind,error_json from work where error_json is not null').fetchall();log(help_example=mode,failures=failures,final_state=state);assert not failures,(mode,failures)
 finally:r.close()
