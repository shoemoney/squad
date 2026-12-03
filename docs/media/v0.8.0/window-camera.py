#!/usr/bin/python3
"""Camera-only postproduction. Match tape snapshots before any edit, record every
cut and zoom, then isolate and scale whole-line windows at unchanged 10 fps. Caption is added last.
"""
import json, math, os, re, subprocess, sys, tempfile
from pathlib import Path
from PIL import Image, ImageChops, ImageStat, ImageDraw, ImageFont
name=sys.argv[1]; media=Path(os.environ['REC_MEDIA_DIR']); out=Path(os.environ['REC_EVIDENCE_ROOT'])/name
plan=json.loads(Path(os.environ.get('REC_CAMERA_PLAN','docs/media/v0.8.0/camera-plan.json')).read_text())[name]
mp4=media/(name+'.mp4'); raw=out/'raw.mp4'
if os.environ.get('REC_REPROCESS')!='1': mp4.replace(raw)
def run(*args): return subprocess.run(args,check=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE).stdout
geometry=json.loads(run('ffprobe','-v','error','-select_streams','v:0','-show_entries','stream=width,height','-of','json',str(raw)))['streams'][0]
source_width,source_height=geometry['width'],geometry['height']
assert source_width==1320 and source_height in (840,900,1120), 'VHS terminal settings were not applied'
with tempfile.TemporaryDirectory(prefix='squad-camera-') as tmp:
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
  if name=='failure' and source.stem=='paste' and source_height==840:
   # Masked dots occupy too little of the whole frame for a global tolerance.
   target=Image.open(source).convert('RGB').crop((75,250,145,285)).resize((140,70))
   errors=[sum(ImageStat.Stat(ImageChops.difference(target,Image.open(f).convert('RGB').crop((75,250,145,285)).resize((140,70)))).mean) if i>=lower else float('inf') for i,f in enumerate(files)]
   tolerance=2
  best=min(errors); idx=next(i for i,e in enumerate(errors) if e<=best+tolerance)
  anchors[source.stem]={'raw_frame':idx,'tape_line':lineno,'match_error':errors[idx],'key_moment':'/steps/' in line}; lower=idx
 cuts=[]
 for a,b in plan.get('cuts',[]):
  start=anchors[a]['raw_frame']+5; end=anchors[b]['raw_frame']-1
  if end-start>=10: cuts.append({'start_frame':start,'end_frame':end,'removed_seconds':(end-start)/10})
 def output_frame(i): return i-sum(max(0,min(i,c['end_frame'])-c['start_frame']) for c in cuts)
 for a in anchors.values(): a['output_frame']=output_frame(a['raw_frame'])
 nframes=output_frame(len(files)); zooms=[]; badges=[]
 for z in plan.get('zooms',[]):
  z=dict(z); z['start']=anchors[z['moment']]['output_frame']/10+z.get('delay',0); z['end']=min(nframes/10,z['start']+z['seconds']); zooms.append(z)
 for left,right in zip(zooms,zooms[1:]):
  assert left['end']<=right['start']+.01, f'Overlapping windows: {left["moment"]} / {right["moment"]}; inspect tape sleeps'
 for b in plan.get('badges',[]):
  b=dict(b); b['start']=anchors[b['moment']]['output_frame']/10; b['end']=b['start']+b['seconds']; badges.append(b)
 timeline={'source_width':source_width,'source_height':source_height,'fps':10,'raw_frame_count':len(files),'output_frame_count':nframes,'anchors':anchors,'cuts':cuts,'zooms':zooms,'badges':badges,'camera':'Whole-line isolated window on a matte; 0.4 s cosine scale ease; no retiming; caption unzoomed'}
 (out/'timeline.json').write_text(json.dumps(timeline,indent=2)+'\n')

 font_path='/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf'
 caption_font=ImageFont.truetype(font_path,32); badge_font=ImageFont.truetype(font_path,26)
 rendered=Path(tmp)/'rendered';rendered.mkdir()
 source_cell=26*.6021
 for z in zooms:
  x,y,w,h=z['box'];assert 0<=x<x+w<=source_width and 0<=y<y+h<=source_height, 'ROI outside source';z['max_scale']=min((source_width-64)/w,(source_height-96)/h)
  z['source_cell_px']=source_cell;z['render_cell_px']=source_cell*z['max_scale']
  if z['max_scale']<=1:raise SystemExit('Window is not a punch-in')
 kept=[i for i in range(len(files)) if not any(c['start_frame']<=i<c['end_frame'] for c in cuts)]
 for output_i,raw_i in enumerate(kept):
  frame=Image.open(files[raw_i]).convert('RGB');t=output_i/10
  active=next((z for z in zooms if z['start']<=t<=z['end']),None)
  if active:
   x,y,w,h=active['box'];region=frame.crop((x,y,x+w,y+h))
   elapsed=min(t-active['start'],active['end']-t)
   ease=.5-.5*math.cos(math.pi*min(1,max(0,elapsed/.4)))
   scale=1+(active['max_scale']-1)*ease
   rw,rh=round(w*scale),round(h*scale)
   region=region.resize((rw,rh),Image.Resampling.LANCZOS)
   frame=Image.new('RGB',(source_width,source_height),'#11111b')
   # A whole-line window is isolated before scaling: outside text is entirely
   # absent, rather than passing through a moving camera boundary.
   frame.paste(region,((source_width-rw)//2,(source_height-rh)//2))
  canvas=Image.new('RGB',(source_width,source_height+64),'#11111b');canvas.paste(frame,(0,64));draw=ImageDraw.Draw(canvas)
  draw.text((24,14),'offline fixture · Squad v0.8.0',font=caption_font,fill='#cdd6f4')
  labels=[]
  for b in badges:
   if b['start']<=t<b['end']:labels.append(b['text'])
  if active:labels.append('zoom')
  for c in cuts:
   at=output_frame(c['start_frame'])/10
   if at<=t<at+1.8:labels.append(f"TIME CUT {c['removed_seconds']:g} s")
  if labels:
   label=' · '.join(labels);width=draw.textbbox((0,0),label,font=badge_font)[2]
   draw.text((source_width-64-width,18),label,font=badge_font,fill='#f9e2af')
  canvas.save(rendered/f'{output_i+1:05}.png')
 run('ffmpeg','-v','error','-framerate','10','-i',str(rendered/'%05d.png'),'-c:v','libx264','-preset','fast','-crf','18','-pix_fmt','yuv420p','-y',str(mp4))
 # Keep the raw named snapshot for validating the source window boundaries.
 checks=out/'window-sources';checks.mkdir(exist_ok=True)
 for stale in checks.glob('*.png'): stale.unlink()
 for z in zooms:
  a=anchors[z['moment']]; idx=min(nframes-1,round((z['start']+min(1,(z['end']-z['start'])/2))*10))
  a['output_frame']=idx;a['render_cell_px']=z['render_cell_px']
  raw_index=kept[idx];x,y,w,h=z['box']
  Image.open(files[raw_index]).crop((x,y,x+w,y+h)).save(checks/(z['moment']+'.png'))
 timeline['anchors']=anchors;timeline['zooms']=zooms
 (out/'timeline.json').write_text(json.dumps(timeline,indent=2)+'\n')
print(name+': whole-line window camera complete')
