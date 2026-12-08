#!/usr/bin/python3
"""Camera-only postproduction. Match tape snapshots before any edit, record every
cut and zoom, then use ffmpeg zoompan at unchanged 10 fps. Caption is added last.
"""
import json, math, os, re, subprocess, sys, tempfile
from pathlib import Path
from PIL import Image, ImageChops, ImageStat
name=sys.argv[1]; media=Path(os.environ['REC_MEDIA_DIR']); out=Path(os.environ['REC_EVIDENCE_ROOT'])/name
plan=json.loads(Path(os.environ.get('REC_CAMERA_PLAN','docs/media/v0.8.0/camera-plan.json')).read_text())[name]
mp4=media/(name+'.mp4'); raw=out/'raw.mp4'; mp4.replace(raw)
def run(*args): return subprocess.run(args,check=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE).stdout
geometry=json.loads(run('ffprobe','-v','error','-select_streams','v:0','-show_entries','stream=width,height','-of','json',str(raw)))['streams'][0]
source_width,source_height=geometry['width'],geometry['height']
assert source_width==1320 and source_height in (840,1120), 'VHS terminal settings were not applied'
with tempfile.TemporaryDirectory(prefix='squad-camera-') as tmp:
 run('ffmpeg','-v','error','-i',str(raw),'-vf','fps=10',tmp+'/%05d.png')
 files=sorted(Path(tmp).glob('*.png')); thumbs=[Image.open(f).convert('RGB').resize((132,84)) for f in files]
 anchors={}; lower=0
 tape_lines=(media/(name+'.tape')).read_text().splitlines()
 for lineno,line in enumerate(tape_lines,1):
  if not line.startswith('Screenshot '): continue
  source=Path(line.split(' ',1)[1].strip('"'))
  if name=='chain' and source.stem=='prd-content' and 'prd-title' in anchors:
   # A polished PRD may already show DoD: two identical snapshots must retain
   # their chronological separation. Derive the lower bound from tape sleeps.
   previous=anchors['prd-title']; elapsed=0
   for step in tape_lines[previous['tape_line']:lineno-1]:
    match=re.fullmatch(r'Sleep ([0-9.]+)(ms|s|m)',step.strip())
    if match: elapsed+=float(match[1])*{'ms':.001,'s':1,'m':60}[match[2]]
   lower=max(lower,previous['raw_frame']+max(1,round(elapsed*10)-2))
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
  z=dict(z); z['start']=anchors[z['moment']]['output_frame']/10; z['end']=min(nframes/10,z['start']+z['seconds']); zooms.append(z)
 for b in plan.get('badges',[]):
  b=dict(b); b['start']=anchors[b['moment']]['output_frame']/10; b['end']=b['start']+b['seconds']; badges.append(b)
 timeline={'source_width':source_width,'source_height':source_height,'fps':10,'raw_frame_count':len(files),'output_frame_count':nframes,'anchors':anchors,'cuts':cuts,'zooms':zooms,'badges':badges,'camera':'0.4 s cosine ease in/out; no retiming; caption composed after zoom'}
 (out/'timeline.json').write_text(json.dumps(timeline,indent=2)+'\n')
 vf='fps=10'
 if cuts:
  select='*'.join(f'not(between(n,{c["start_frame"]},{c["end_frame"]-1}))' for c in cuts)
  vf+=f",select='{select}',setpts=N/(10*TB)"
 # zoompan evaluates on output frame number. Select a continuous camera window.
 ze='1'; xe='0'; ye='0'; active=[]
 for z in reversed(zooms):
  start,end=z['start'],z['end']; active.append(f'between(t,{start},{end})')
  ease=f'if(lt(on/10,{start+.4}),(.5-.5*cos(PI*(on/10-{start})/.4)),if(gt(on/10,{end-.4}),(.5-.5*cos(PI*({end}-on/10)/.4)),1))'
  zoom=f'1+({1320/z["box"][2]}-1)*({ease})'; box=z['box']; cx=box[0]+box[2]/2; cy=box[1]+box[3]/2
  if 'pan_to' in z:
   cy=f'({cy}+({z["pan_to"][1]-box[1]})*clip((on/10-{start})/({end-start}),0,1))'
  condition=f'between(on/10,{start},{end})'
  ze=f'if({condition},{zoom},{ze})'; xe=f'if({condition},max(0,min(iw-iw/zoom,{cx}-iw/zoom/2)),{xe})'; ye=f'if({condition},max(0,min(ih-ih/zoom,{cy}-ih/zoom/2)),{ye})'
 if zooms: vf+=f",zoompan=z='{ze}':x='{xe}':y='{ye}':d=1:s={source_width}x{source_height}:fps=10"
 font='/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf'
 vf+=f",pad=iw:ih+64:0:64:color=0x11111b,drawtext=fontfile={font}:text='offline fixture · Squad v0.8.0':fontcolor=0xcdd6f4:fontsize=32:x=16:y=14"
 if active: vf+=f",drawtext=fontfile={font}:text='zoom':fontsize=32:fontcolor=0xf9e2af:x=1210:y=14:enable='{'+'.join(active)}'"
 for b in badges:
  vf+=f",drawtext=fontfile={font}:text='{b['text']}':fontsize=28:fontcolor=0xf9e2af:x=720:y=17:enable='between(t,{b['start']},{b['end']})'"
 for c in cuts:
  at=output_frame(c['start_frame'])/10
  vf+=f",drawtext=fontfile={font}:text='TIME CUT {c['removed_seconds']:g} s':fontsize=28:fontcolor=0xf9e2af:x=860:y=17:enable='between(t,{at},{at+1.8})'"
 filterfile=out/'camera-filter.txt'; filterfile.write_text(vf)
 run('ffmpeg','-v','error','-i',str(raw),'-filter_script:v',str(filterfile),'-c:v','libx264','-crf','18','-pix_fmt','yuv420p','-y',str(mp4))
 # Evidence uses encoded timeline indices, so keyframes are taken at full zoom.
 for z in zooms:
  a=anchors[z['moment']]; a['output_frame']=min(nframes-1,round((z['start']+min(1,(z['end']-z['start'])/2))*10))
 timeline['anchors']=anchors; (out/'timeline.json').write_text(json.dumps(timeline,indent=2)+'\n')
print(name+': camera complete; '+str(len(cuts))+' labelled cut(s)')
