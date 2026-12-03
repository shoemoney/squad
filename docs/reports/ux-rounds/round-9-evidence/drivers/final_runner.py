import sys,time,subprocess as sp,json,os
from pathlib import Path
BASE=Path('/tmp/squad-round9-review')
while not (BASE/'suite/window-cleanup.json').exists():time.sleep(2)
print('Baseline finished; starting serialized native capture operations',flush=True)
import manual,special as s,edges as e
from journeys import Suite,matrix_case
manual.OUT=BASE/'final-modes';manual.COMPACT=True
for mode in ['decide','grill']:manual.modecase(mode,(80,24),'dark')
(BASE/'stable-pilot-ready').write_text('ready\n')
def child(script,arguments,log):
    f=open(BASE/log,'w')
    return sp.Popen([sys.executable,str(BASE/script),*arguments],stdout=f,stderr=sp.STDOUT),f
jobs=[]
all_modes=manual.BUILD+manual.BREAK
for size,theme in [('80x24','dark'),('80x24','light-matched'),('120x36','dark'),('120x36','light-matched')]:
    modes=[m for m in all_modes if not (size=='80x24' and theme=='dark' and m in ['decide','grill'])]
    jobs.append(child('manual.py',['--sizes',size,'--themes',theme,'--compact-captures','--output',str(BASE/'final-modes'),'--modes',*modes],f'final-{size}-{theme}.log'))
for p,f in jobs:p.wait();f.close()
print('Mode matrix finished',flush=True)
manual.COMPACT=False
s.OUT=BASE/'final-special'
for size in [(80,24),(120,36)]:
    for theme in ['dark','light-matched']:
        s.run_case('setup-paste',size,theme,s.setup,setup=True)
        s.run_case('paid-setup',size,theme,s.paid_setup,scenario='wizard-paid',setup=True)
        s.run_case('chain-free',size,theme,lambda r:s.chain(r,True))
        s.run_case('chain-paid-small',size,theme,lambda r:s.chain(r,False))
        for kind in ['member-rate','bad-format','context','budget','no-network','cancel']:
            s.run_case(kind,size,theme,lambda r,k=kind:s.failure(r,k),scenario='context-refused' if kind=='context' else 'modes-a',extra={'SQUAD_DAILY_MAX_USD':'0.000001'} if kind=='budget' else None)
        s.run_case('hostile',size,theme,s.hostile)
        s.run_case('unicode',size,theme,e.unicode)
        s.run_case('no-color',size,theme,s.plain,extra={'NO_COLOR':'1'})
        s.run_case('term-dumb',size,theme,s.plain,extra={'TERM':'dumb'})
        s.run_case('explicit-plain',size,theme,e.plain)
        s.run_case('offline-connection-refused',size,theme,e.no_network)
        s.run_case('tiny',size,theme,s.tiny)
print('Special matrix finished',flush=True)
# Repeat failed baseline execution without concurrent legacy window manipulation.
suite_rows=json.loads((BASE/'suite/results.json').read_text())
retry=Suite(Path(manual.BIN),BASE/'suite-retries')
from journeys import prepare
for row in suite_rows:
    if row['result']!='pass':
        name=row['journey'];size=tuple(row['size'])
        if name.startswith('key-'):
            k=next(k for k in ['q','Escape','C-c','question','F1'] if name.endswith('-'+k));kind=name[4:-(len(k)+1)];key='?' if k=='question' else k
            retry.execute(name,size,'wizard-paid' if kind.startswith('setup-') else 'slow' if kind=='running' else 'auth-401' if kind=='failure' else 'happy',lambda r,kind=kind,key=key:matrix_case(r,kind,key),setup=kind.startswith('setup-'))
        else:print('Unresolved suite row',row,flush=True)
retry.index()
(BASE/'final-run-done').write_text('done\n')
