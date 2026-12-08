#!/usr/bin/python3
"""Cut model waits between tape-owned screenshots; retain and label elapsed time."""
import json, subprocess, tempfile
from pathlib import Path
from PIL import Image, ImageChops, ImageStat
media=Path('docs/media/v0.8.0/chain.mp4'); root=Path('docs/reports/recordings-evidence/round-1/chain')
def run(*args): return subprocess.run(args,check=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE).stdout
with tempfile.TemporaryDirectory(prefix='squad-cuts-') as t:
 t=Path(t); run('ffmpeg','-v','error','-i',str(media),'-vf','fps=10',str(t/'%04d.png'))
 fs=sorted(t.glob('*.png')); thumbs=[Image.open(f).convert('RGB').resize((132,76)) for f in fs]
 def find(name):
  target=Image.open(root/'cuts'/name).convert('RGB').resize((132,76))
  errors=[sum(ImageStat.Stat(ImageChops.difference(target,im)).mean) for im in thumbs]
  return min(range(len(errors)),key=errors.__getitem__)
 cuts=[]; removed=0; held=0
 for name in ['patch','nancy','prd']:
  a=find(name+'-start.png')+1; b=find(name+'-end.png')
  assert b>a, (name,a,b)
  hold=20 if name != 'prd' else 0
  cuts.append({'name':name,'source_start_frame':a,'source_end_frame':b,'source_start':a/10,'source_end':b/10,'removed_seconds':(b-a)/10,'edited_start':(a-removed+held)/10,'label':f'TIME CUT {(b-a)/10:.1f} s','label_hold_seconds':hold/10})
  removed+=b-a; held+=hold
 # Hold the first result frame for two labelled seconds after patch/Nancy cuts.
 # Kept source frames retain their original timing; no action is accelerated.
 selected=[]; i=0
 for cut in cuts:
  selected.extend(range(i,cut['source_start_frame']))
  selected.extend([cut['source_end_frame']]*round(cut['label_hold_seconds']*10))
  i=cut['source_end_frame']
 selected.extend(range(i,len(fs)))
 kept=t/'kept'; kept.mkdir()
 for n,i in enumerate(selected): (kept/f'{n:04d}.png').symlink_to(fs[i])
 result=media.with_suffix('.cut.mp4')
 run('ffmpeg','-v','error','-framerate','10','-i',str(kept/'%04d.png'),'-c:v','libx264','-crf','18','-pix_fmt','yuv420p','-y',str(result))
 result.replace(media)
 (root/'edits.json').write_text(json.dumps({'method':'Model waits cut between named VHS screenshots; retained frames play at original speed. Each cut is labelled for two seconds. Patch/Nancy result frames are held for those two seconds.','source_duration':len(fs)/10,'cuts':cuts},indent=2)+'\n')
