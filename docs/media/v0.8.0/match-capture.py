#!/usr/bin/python3
"""Match the fresh capture to its own named tape steps before editing."""
import json,os,re,sys,tempfile,subprocess
from pathlib import Path
from PIL import Image,ImageChops,ImageStat
name=sys.argv[1];media=Path(os.environ['REC_MEDIA_DIR']);out=Path(os.environ['REC_EVIDENCE_ROOT'])/name
raw=out/'raw.mp4'
if not raw.exists(): (media/(name+'.mp4')).replace(raw)
def run(*a):return subprocess.check_output(a,stderr=subprocess.DEVNULL)
g=json.loads(run('ffprobe','-v','error','-select_streams','v:0','-show_entries','stream=width,height','-of','json',str(raw)))['streams'][0]
source_width,source_height=g['width'],g['height']
with tempfile.TemporaryDirectory(prefix='squad-match-') as tmp:
 run('ffmpeg','-v','error','-i',str(raw),'-vf','fps=10',tmp+'/%05d.png')
 files=sorted(Path(tmp).glob('*.png')); thumbs=[Image.open(f).convert('RGB').resize((132,84)) for f in files]
 anchors={}; lower=0
 tape_lines=(media/(name+'.tape')).read_text().splitlines()
 for lineno,line in enumerate(tape_lines,1):
  if not line.startswith('Screenshot '): continue
  source=Path(line.split(' ',1)[1].strip('"'))
  if anchors:
   # Static snapshots can be identical across a deliberate hold. Advance by the
   # tape's own intervening sleeps before matching; never cut that reading time.
   previous=next(reversed(anchors.values())); elapsed=0
   for step in tape_lines[previous['tape_line']:lineno-1]:
    match=re.fullmatch(r'Sleep ([0-9.]+)(ms|s|m)',step.strip())
    if match: elapsed+=float(match[1])*{'ms':.001,'s':1,'m':60}[match[2]]
   lower=max(lower,previous['raw_frame']+max(0,round(elapsed*10)))
  target=Image.open(source).convert('RGB').resize((132,84))
  errors=[sum(ImageStat.Stat(ImageChops.difference(target,im)).mean) if i>=lower else float('inf') for i,im in enumerate(thumbs)]
  tolerance=.02 if source.stem in ('paste','paste-command') else .6
  if name=='first-run' and source.stem=='question':
   # A nearly matching whole screen can precede the final typed letters.
   # Match the actual input row so an unfinished question is never selected.
   box=(40,790,1240,835);target=Image.open(source).convert('RGB').crop(box).resize((1200,45))
   errors=[sum(ImageStat.Stat(ImageChops.difference(target,Image.open(f).convert('RGB').crop(box).resize((1200,45)))).mean) if i>=lower else float('inf') for i,f in enumerate(files)]
   tolerance=.03
  if name=='failure' and source.stem=='paste' and source_height==840:
   # Masked dots occupy too little of the whole frame for a global tolerance.
   target=Image.open(source).convert('RGB').crop((75,250,145,285)).resize((140,70))
   errors=[sum(ImageStat.Stat(ImageChops.difference(target,Image.open(f).convert('RGB').crop((75,250,145,285)).resize((140,70)))).mean) if i>=lower else float('inf') for i,f in enumerate(files)]
   tolerance=2
  best=min(errors); idx=next(i for i,e in enumerate(errors) if e<=best+tolerance)
  anchors[source.stem]={'raw_frame':idx,'tape_line':lineno,'match_error':errors[idx],'key_moment':'/steps/' in line}; lower=idx

(out/'source-timeline.json').write_text(json.dumps(dict(source_width=source_width,source_height=source_height,raw_frame_count=len(files),fps=10,anchors=anchors),indent=2)+'\n')
