#!/usr/bin/python3
"""Word-budgeted, whole-raster spotlights on real-time capture excerpts.
No speed changes or held video frames. A comparison card may combine named
source snapshots; each panel records its source tape anchor and rectangle.
"""
import hashlib,json,math,os,re,subprocess,sys,tempfile
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont,ImageFilter,ImageEnhance
name=sys.argv[1];root=Path(os.environ['REC_EVIDENCE_ROOT']);out=root/name;media=Path(os.environ['REC_MEDIA_DIR'])
plan=json.loads(Path(os.environ['REC_CAMERA_PLAN']).read_text())[name];old=json.loads((out/'source-timeline.json').read_text());raw=out/'raw.mp4';capture=json.loads((out/'source-capture.json').read_text());assert hashlib.sha256(raw.read_bytes()).hexdigest()==capture['mp4']
fps=10;W,SH=old['source_width'],old['source_height'];H=plan.get('canvas_height',SH);pad=12;gap=10;cell=26*.6021
checks=out/'window-sources';checks.mkdir(exist_ok=True)
for p in checks.glob('*.png'):p.unlink()
def run(*a):return subprocess.check_output(a,stderr=subprocess.PIPE)
def words(im,path):
 im.save(path);text=run('tesseract',str(path),'stdout','--psm','6').decode().strip();return text,re.findall(r"[A-Za-z0-9]+(?:[-'./:][A-Za-z0-9]+)*",text)
with tempfile.TemporaryDirectory(prefix='squad-r6-camera-') as tmp:
 tmp=Path(tmp);run('ffmpeg','-v','error','-i',str(raw),'-vf','fps=10',str(tmp/'%05d.png'));files=sorted(tmp.glob('*.png'));assert len(files)==old['raw_frame_count']
 shots=[];zooms=[];anchors={};kept=[];cuts=[];badges=[]
 for si,spec in enumerate(plan['shots']):
  s=dict(spec);m=s['moment'];a=old['anchors'][s['source']];start=a['raw_frame']+round(s.get('offset',0)*fps);panels=[];wc=0
  for pi,p in enumerate(s['panels']):
   box=p['box'];x,y,w,h=box;assert 0<=x<x+w<=W and 0<=y<y+h<=SH
   source_frame=start if p['anchor']==s['source'] else old['anchors'][p['anchor']]['raw_frame']+round(p.get('source_offset',0)*fps)
   text,tokens=words(Image.open(files[source_frame]).crop((x,y,x+w,y+h)),checks/f'{m}-panel-{pi}.png');wc+=len(tokens)
   panels.append(dict(box=box,source_anchor=p['anchor'],source_frame=source_frame,ocr_text=text,words=len(tokens),scale_width=p.get('scale_width',w),dynamic=p['anchor']==s['source']))
  kind=s.get('kind','spotlight');stable=s.get('seconds',math.ceil(max(2.5,wc/3)*10)/10+s.get('bonus',0));stable=round(stable,1)
  final=si==len(plan['shots'])-1;ease=0 if kind in ('room','inset') else .4;exit_ease=0 if final or kind in ('room','inset') else .4
  count=round((stable+ease+exit_ease)*fps);assert start+count<=len(files),(name,m,'raw hold too short',start,count,len(files))
  offset=len(kept);kept+=list(range(start,start+count));end=len(kept)
  if shots:
   previous=shots[-1];removed=start-previous['raw_end'];assert removed>=0,(name,m,'overlapping real-time excerpts')
   if removed:cuts.append(dict(start_frame=previous['raw_end'],end_frame=start,removed_seconds=removed/fps,kind=('wait' if any('wait-start' in k and a['raw_frame']<start and old['anchors'].get(k.replace('wait-start','wait-end'),a)['raw_frame']>previous['raw_end'] for k,a in old['anchors'].items()) else 'editorial'),reason='Reading budget: navigation or excess source hold omitted',output_frame=offset))
  shot=dict(moment=m,source_anchor=s['source'],raw_start=start,raw_end=start+count,output_start=offset,output_end=end,kind=kind,words=wc,stable_seconds=stable,context_y=s.get('context_y',0));shots.append(shot)
  if panels:
   cw=round(W*(.38 if kind=='inset' else .9));inner=cw-pad*2;pos=pad
   for p in panels:
    p.update(scale=inner/p['scale_width'],top=pos,height=round(p['box'][3]*inner/p['scale_width']),render_cell_px=cell*inner/p['scale_width']);pos+=p['height']+gap
   ch=pos-gap+pad;assert ch<=H-24,(name,m,'card too tall',ch)
   z=dict(moment=m,start=offset/fps,end=end/fps,stable_start=offset/fps+ease,stable_end=end/fps-exit_ease,stable_seconds=stable,hold_end=final,ease_seconds=ease,exit_ease_seconds=exit_ease,opaque=True,word_count=wc,word_limit=35,reading_rate=3,line_count=sum(p['ocr_text'].count('\n')+1 for p in panels),panel_layout=panels,primary_panel=0,render_cell_px=panels[0]['render_cell_px'],kind=kind,card_width=cw,card_height=ch,card_box=[W-cw-28 if kind=='inset' else (W-cw)//2,40 if kind=='inset' else (H-ch)//2,cw,ch]);zooms.append(z)
  sample=offset+round((ease+.4)*fps) if panels else offset
  anchor=dict(raw_frame=start,tape_line=a['tape_line'],match_error=a['match_error'],key_moment=True,output_frame=sample,source_anchor=s['source'])
  if panels:
   x,y,w,h=z['card_box'];anchor.update(spotlight_box=[x,y+64,w,h],render_cell_px=z['render_cell_px'],spotlight_panels=[dict(box=[x+pad,y+64+p['top'],w-2*pad,p['height']],render_cell_px=p['render_cell_px']) for p in panels])
  anchors[m]=anchor
  if s.get('badge'):badges.append(dict(start=offset/fps,end=end/fps,text=s['badge']))
 # Only retained moments get evidence samples; all others are explicitly omitted.
 for k,a in old['anchors'].items():
  if k not in anchors:anchors[k]=dict(a,output_frame=0,omitted=True)
 payoff=plan['payoff'];pa=next(s for s in shots if s['moment']==payoff);payoff_at=pa['output_start']/fps+(.4 if pa['kind']!='room' else 0)
 timeline=dict(schema=7,source_width=W,source_height=SH,published_body_height=H,fps=fps,raw_frame_count=len(files),output_frame_count=len(kept),anchors=anchors,cuts=cuts,zooms=zooms,badges=badges,shots=shots,payoff=dict(name=payoff,description=plan.get('payoff_description',payoff),begins=round(payoff_at,3)),round_5_duration=json.loads((root.parent/'round-5'/name/'measure.json').read_text())['mp4']['duration'],round_6_duration=json.loads((root.parent/'round-6'/name/'measure.json').read_text())['mp4']['duration'],duration_limit=json.loads((root.parent/'round-6'/name/'measure.json').read_text())['mp4']['duration']+1.5,source_capture_sha256=capture['mp4'],camera='Opaque whole-raster cards over 30% live context. Excerpts retain real-time 10 fps; comparisons cite separate source anchors. All internal omitted intervals labelled CUT. No freeze frames or speed changes. Short cards follow the word budget without empty padding.')
 (out/'timeline.json').write_text(json.dumps(timeline,indent=2)+'\n')
 if os.environ.get('REC_PLAN_ONLY'):print(name,'planned',len(kept)/fps,'seconds',[(z['moment'],z['word_count'],z['stable_seconds']) for z in zooms]);raise SystemExit(0)
 rendered=tmp/'rendered';rendered.mkdir();font='/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf';cf=ImageFont.truetype(font,32);bf=ImageFont.truetype(font,26)
 for oi,ri in enumerate(kept):
  source=Image.open(files[ri]).convert('RGB');t=oi/fps;shot=next(s for s in shots if s['output_start']<=oi<s['output_end']);z=next((z for z in zooms if z['start']<=t<z['end']),None)
  # Crop the live context to a shorter, consistent canvas, at blank source rows.
  # Sharp excerpts always use their original raster, at the existing scale.
  primary=z['panel_layout'][0]['box'] if z else [0,0,W,H]
  import numpy as np
  a=np.asarray(source).astype('int16');ink=(np.max(abs(a-np.median(a,axis=1,keepdims=True)),axis=2)>75).sum(axis=1)
  centre=primary[1]+primary[3]/2 if z else shot.get('context_y',0)+H/2
  start=max(0,min(SH-H,round(centre-H/2)))
  def safe(y):
   lo=max(0,y-22);hi=min(SH-1,y+22)
   return min(range(lo,hi+1),key=lambda k:(max(ink[max(0,k-1):min(SH,k+2)])>2,max(ink[max(0,k-1):min(SH,k+2)]),abs(k-y)))
  top=safe(start) if H<SH else 0;bottom=safe(start+H) if H<SH else SH
  if bottom<=top:bottom=top+H
  frame=source.crop((0,top,W,bottom)).resize((W,H),Image.Resampling.LANCZOS)
  if z:
   elapsed=t-z['start'];elapsed=min(elapsed,z['end']-t) if not z.get('hold_end') else elapsed;ease=1 if z['kind']=='inset' else .5-.5*math.cos(math.pi*min(1,max(0,elapsed/.4)))
   ce=0 if z['kind']=='inset' else ease;live=ImageEnhance.Brightness(frame.filter(ImageFilter.GaussianBlur(1.2*ce))).enhance(1-.7*ce)
   cw,ch=z['card_width'],z['card_height'];p=z['panel_layout'][0];x,y,w,h=p['box'];card=Image.new('RGB',(cw,ch),source.getpixel((x+w-8,y+8)))
   for p in z['panel_layout']:
    x,y,w,h=p['box'];im=source if p['dynamic'] else Image.open(files[p['source_frame']]);region=im.crop((x,y,x+w,y+h)).resize((round(p['box'][2]*p['scale']),p['height']),Image.Resampling.LANCZOS);card.paste(region,(pad,p['top']))
   ImageDraw.Draw(card).rounded_rectangle((0,0,cw-1,ch-1),radius=10,outline='#9399b2',width=2)
   p=z['panel_layout'][0];x,y,w,h=p['box'];scale=1/p['scale']+(1-1/p['scale'])*ease;rw,rh=round(cw*scale),round(ch*scale);dx,dy,_,_=z['card_box'];px=round(x-pad/p['scale']+(dx-x+pad/p['scale'])*ease);py=round(y-p['top']/p['scale']+(dy-y+p['top']/p['scale'])*ease)
   px=max(0,min(W-rw,px));py=round(max(0,min(H-rh,(y-top-p['top']/p['scale'])*(1-ease)+dy*ease)))
   card=card.resize((rw,rh),Image.Resampling.LANCZOS).convert('RGBA');card.putalpha(255);shadow=Image.new('RGBA',live.size);ImageDraw.Draw(shadow).rounded_rectangle((px+3,py+8,px+rw+3,py+rh+8),radius=12,fill=(0,0,0,round(170*ease)));shadow=shadow.filter(ImageFilter.GaussianBlur(13));base=live.convert('RGBA');base.alpha_composite(shadow);base.alpha_composite(card,(px,py));frame=base.convert('RGB')
  canvas=Image.new('RGB',(W,H+64),'#11111b');canvas.paste(frame,(0,64));d=ImageDraw.Draw(canvas);d.text((24,14),'offline fixture · Squad v0.8.0',font=cf,fill='#cdd6f4');labels=[b['text'] for b in badges if b['start']<=t<b['end']]
  if z:labels.append('zoom')
  for c in cuts:
   if c['output_frame']/fps<=t<c['output_frame']/fps+1.8:labels.append(("TIME CUT" if c["kind"]=="wait" else "CUT")+f" {c['removed_seconds']:g} s")
  if labels:
   label=' · '.join(labels);tw=d.textbbox((0,0),label,font=bf)[2];d.text((W-64-tw,18),label,font=bf,fill='#f9e2af')
  canvas.save(rendered/f'{oi+1:05}.png')
 run('ffmpeg','-v','error','-framerate','10','-i',str(rendered/'%05d.png'),'-c:v','libx264','-preset','fast','-crf','18','-pix_fmt','yuv420p','-y',str(media/(name+'.mp4')))
print(name+': round-seven camera complete')
