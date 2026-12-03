import special as s
from manual import *
import manual
import json,time,subprocess as sp
from pathlib import Path
s.OUT=Path('/tmp/squad-round9-review/followups')
def budget(r):
    r.env['SQUAD_DAILY_MAX_USD']='0.000001'
    result=s.failure(r,'budget')
    (r.out/'requests.json').write_text(json.dumps(r.fixture.requests,indent=2))
    return result
def novice(r):
    s.start(r);r.send('Enter',label='build')
    for _ in range(BUILD.index('decide')):r.tm('send-keys','-t','review','Down')
    r.send('Enter',label='decide-input');helpcheck(r,'decide-input');r.send('F1',label='input-help');r.send('NPage',label='help-page-two');r.send('NPage',label='help-page-three');r.send('Escape',label='close-help')
    paste(r,'Should a small team build or buy its status page?','natural-question');r.send('Enter',label='participants');r.send('Enter',label='attempt-natural-question');time.sleep(.3);r.shot('natural-question-outcome');helpcheck(r,'natural-question-outcome');return r.state()
def profile_setup(r):
    original=r.launch
    def launch(*a,**kw):
        original(*a,**kw)
        target='selected tab of (first window whose id is '+str(r.window)+')'
        sp.run(['osascript','-e','tell application "Terminal"\nset background color of '+target+' to {58853, 59881, 61680}\nset normal text color of '+target+' to {4112, 5140, 7196}\nend tell'],check=True,timeout=15)
    r.launch=launch
    return s.setup(r)
def expert(r):
    s.start(r);r.send('C-g',label='expert-menu');helpcheck(r,'expert-menu');r.send('C-p',label='palette');helpcheck(r,'palette');r.send('Escape',label='close-palette');r.send('c',label='chat');r.command('/theme');helpcheck(r,'theme');r.send('Escape',label='close-theme');return r.state()
if __name__=='__main__':
    for size in [(80,24),(120,36)]:
        for theme in ['dark','light-matched']:
            s.run_case('budget-proof',size,theme,budget)
            s.run_case('novice-decide',size,theme,novice)
            s.run_case('expert-palette-theme',size,theme,expert)
            if theme=='light-matched':
                s.run_case('setup-matched',size,'light',profile_setup,setup=True)
                s.run_case('chain-free',size,theme,lambda r:s.chain(r,True))
                s.run_case('hostile',size,theme,s.hostile)
