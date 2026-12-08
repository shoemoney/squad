import subprocess as s,time,json,pathlib,os
E=pathlib.Path.cwd()/'docs/reports/ux-rounds/round-5-evidence/find'
os.environ['DISPLAY']=':1'
T=['tmux','-L','r5-find']
def run(a): return s.check_output(a,text=True)
def log(**kw):
 with (E/'actions.jsonl').open('a') as f:f.write(json.dumps(dict(time=time.time(),**kw))+'\n')
def keys(*k):
 log(keys=k);s.run(T+['send-keys','-t','room']+list(k),check=True);time.sleep(.2)
def text(t):
 log(text=t);s.run(T+['send-keys','-t','room','-l',t],check=True);time.sleep(.1)
def cap(n):
 log(capture=n)
 (E/(n+'.txt')).write_text(run(T+['capture-pane','-p','-t','room']))
def shot(n):
 w=run(['xdotool','search','--name','^r5-find-terminal$']).splitlines()[-1]
 s.run(['import','-window',w,str(E/(n+'.png'))],check=True);log(screenshot=n,window=w)
def start(scenario='happy',size='140x42',confirm='100'):
 s.run(T+['kill-session','-t','room'],stderr=s.DEVNULL)
 w,h=size.split('x');log(start=scenario,size=size,confirm=confirm)
 s.run(T+['new-session','-d','-s','room','-x',w,'-y',h,f'scripts/offline-room.sh --run --scenario {scenario} --confirm-usd {confirm}'],check=True)
 time.sleep(2)
def cmd(t,wait=2): text(t);keys('Enter');time.sleep(wait)
if __name__=='__main__': exec(os.environ['DO'])
