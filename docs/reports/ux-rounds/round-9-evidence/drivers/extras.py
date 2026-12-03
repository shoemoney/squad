from pathlib import Path
import json,time,subprocess as sp
import special as s,followups as f,edges as e
from manual import helpcheck
s.OUT=Path('/tmp/squad-round9-review/final-extras')
def q_setup(r):
    r.launch();r.wait('setup.key');r.shot('empty-key');helpcheck(r,'empty-key');r.send('q',label='q-in-empty-field');time.sleep(.3);r.shot('after-q');return {'exited':(r.out/'exit-code').exists(),'state':r.state()}
def tiny_recovery(r):
    result=s.tiny(r)
    target='selected tab of (first window whose id is '+str(r.window)+')'
    sp.run(['osascript','-e','tell application "Terminal"\nset number of columns of '+target+' to '+str(r.w)+'\nset number of rows of '+target+' to '+str(r.h)+'\nend tell'],check=True,timeout=15)
    time.sleep(.3);r.shot('resize-recovered');r.send('Enter',label='forward-after-resize');helpcheck(r,'forward-after-resize');return r.state()
for size in [(80,24),(120,36)]:
    for theme in ['dark','light-matched']:
        s.run_case('novice-decide',size,theme,f.novice)
        s.run_case('expert-palette-theme',size,theme,f.expert)
        s.run_case('setup-q',size,theme,q_setup,setup=True)
        s.run_case('tiny-recovery',size,theme,tiny_recovery)
for fault in ['member-429','member-format']:
    s.run_case(fault+'-reader',(80,24),'dark',lambda r,k=fault:e.fault_reader(r,k))
(s.OUT/'done').write_text('done\n')
