import sys,json,subprocess as sp,time,re
from pathlib import Path
R=Path(__file__).parent
sys.path.insert(0,"/Users/shoemoney/.t3/worktrees/Squad/docs-ux-round-11b-a4b1c14b8018e83a/scripts/review-kit/v2")
import mac_capture
s=json.loads((R/'active.json').read_text());out=Path(s['path']);rows=[]
def tm(*a):return sp.check_output(['/opt/homebrew/bin/tmux','-L','squad-round-11b',*a],text=True)
def keys(*k):tm('send-keys','-t',s['name'],*k);time.sleep(.12)
keys('Tab','Up','Enter')
for i in range(74):
 page=0
 while True:
  page+=1;stem=f'topic-{i:02d}-{page:02d}';text=tm('capture-pane','-p','-t',s['name'])
  mac_capture.capture(s['window'],out/(stem+'.png'));(out/(stem+'.txt')).write_text(text)
  rows.append({'topic':i,'page':page,'path':stem+'.png'})
  (out/'topics.json').write_text(json.dumps(rows,indent=2))
  if '· PgDn more' not in text or page>=6:break
  keys('PageDown')
 keys('Tab','Down','Enter')
print('captured',len(rows),'pages')
