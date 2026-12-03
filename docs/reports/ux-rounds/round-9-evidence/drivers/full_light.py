import manual,json,subprocess as sp,time
from pathlib import Path
original=manual.new
def new(*a,**kw):
    r=original(*a,**kw);launch=r.launch
    def full_launch(*args,**kwargs):
        launch(*args,**kwargs)
        target='selected tab of (first window whose id is '+str(r.window)+')'
        sp.run(['osascript','-e','tell application "Terminal"\nset bold text color of '+target+' to {4112, 5140, 7196}\nset cursor color of '+target+' to {4112, 5140, 7196}\nend tell'],check=True,timeout=15)
        p=r.out/'native-metadata.json';d=json.loads(p.read_text());d['additional_profile_override']={'bold_text_rgb16':[4112,5140,7196],'cursor_rgb16':[4112,5140,7196]};p.write_text(json.dumps(d,indent=2))
        time.sleep(.15)
    r.launch=full_launch;return r
manual.new=new;manual.OUT=Path('/tmp/squad-round9-review/full-light-profile');manual.COMPACT=True
for size in [(80,24),(120,36)]:manual.modecase('forge',size,'light-matched')
