#!/usr/bin/python3
"""Re-edit exact raw captures. Whole raster strips stay sharp over live context.

Short payoffs include neighbouring whole source strips at their own fit scale;
no text is retyped, reflowed, synthesized, or stretched. Every source rectangle,
panel scale, camera boundary and removed interval is recorded in the timeline.
"""
import hashlib,json,math,os,subprocess,sys,tempfile
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont,ImageFilter,ImageEnhance

name=sys.argv[1];root=Path(os.environ['REC_EVIDENCE_ROOT']);out=root/name
media=Path(os.environ['REC_MEDIA_DIR']);raw=out/'raw.mp4'
plan=json.loads(Path(os.environ['REC_CAMERA_PLAN']).read_text())[name]
old=json.loads((out/'source-timeline.json').read_text())
capture=json.loads((out/'source-capture.json').read_text())
assert hashlib.sha256(raw.read_bytes()).hexdigest()==capture['mp4'],'Raw capture changed'
anchors={k:{p:v for p,v in a.items() if p in ['raw_frame','tape_line','match_error','key_moment']} for k,a in old['anchors'].items()}
cuts=[]
for a,b in plan.get('cuts',[]):
 start=anchors[a]['raw_frame']+plan.get('waitcut_offsets',{}).get(a,5);end=anchors[b]['raw_frame']-1
 if end-start>=10:cuts.append(dict(start_frame=start,end_frame=end,removed_seconds=(end-start)/10,kind='wait'))
for c in plan.get('editorial_cuts',[]):
 start=anchors[c['from']]['raw_frame']+c.get('from_offset',0);end=anchors[c['to']]['raw_frame']+c.get('to_offset',0)
 cuts.append(dict(start_frame=start,end_frame=end,removed_seconds=(end-start)/10,kind='editorial',reason=c['reason']))
cuts.sort(key=lambda c:c['start_frame'])
for a,b in zip(cuts,cuts[1:]):assert a['end_frame']<=b['start_frame']
def output_frame(i):return i-sum(max(0,min(i,c['end_frame'])-c['start_frame']) for c in cuts)
for a in anchors.values():
 a['output_frame']=output_frame(a['raw_frame']);a['omitted']=any(c['start_frame']<=a['raw_frame']<c['end_frame'] for c in cuts)
source_width,source_height=old['source_width'],old['source_height'];fps=10
kept=[i for i in range(old['raw_frame_count']) if not any(c['start_frame']<=i<c['end_frame'] for c in cuts)]
nframes=len(kept);zooms=[];cell=26*.6021;pad=12;gap=8
for z in plan['zooms']:
 z=dict(z);z['start']=anchors[z['moment']]['output_frame']/fps+z.get('delay',0)
 z['end']=nframes/fps if z.get('hold_end') else min(nframes/fps,z['start']+z['seconds'])
 z['panels']=z.get('panels',[z['box']]);z['primary_panel']=z.get('primary_panel',0)
 z['card_width']=round(source_width*z.get('width_fraction',plan['width_fraction']));inner=z['card_width']-2*pad
 pos=pad;panels=[]
 for box in z['panels']:
  x,y,w,h=box;assert 0<=x<x+w<=source_width and 0<=y<y+h<=source_height
  scale=inner/w;ph=round(h*scale);panels.append(dict(box=box,scale=scale,top=pos,height=ph,render_cell_px=cell*scale));pos+=ph+gap
 z['panel_layout']=panels;z['card_height']=pos-gap+pad
 assert (0 if z.get('kind')=='inset' else source_height*.4)<=z['card_height']<=source_height-96,(name,z['moment'],z['card_height'])
 z['card_box']=[(source_width-z['card_width']-28 if z.get('kind')=='inset' else (source_width-z['card_width'])//2),(40 if z.get('kind')=='inset' else (source_height-z['card_height'])//2),z['card_width'],z['card_height']]
 z['ease_seconds']=.4;z['opaque']=True;z['stable_start']=round(z['start']+.4,3);z['stable_end']=round(z['end']-(0 if z.get('hold_end') else .4),3);z['stable_seconds']=round(z['stable_end']-z['stable_start'],3)
 z['render_cell_px']=panels[z['primary_panel']]['render_cell_px'];zooms.append(z)
for a,b in zip(zooms,zooms[1:]):assert a['end']<=b['start']+.01
badges=[]
for b in plan.get('badges',[]):
 b=dict(b);b['start']=anchors[b['moment']]['output_frame']/fps;b['end']=anchors[b['until']]['output_frame']/fps if b.get('until') else b['start']+b['seconds'];badges.append(b)
for z in zooms:
 anchors[z['moment']]['output_frame']=min(nframes-1,round((z['start']+min(1,(z['end']-z['start'])/2))*fps))
for a in anchors.values():
 active=next((z for z in zooms if z['start']<=a['output_frame']/fps<=z['end']),None)
 if active:
  if a.get('key_moment'):
   a['source_output_frame']=a['output_frame'];a['output_frame']=min(nframes-1,round((active['start']+.8)*fps))
  a['render_cell_px']=active['render_cell_px'];x,y,w,h=active['card_box'];a['spotlight_box']=[x,y+64,w,h]
  a['spotlight_panels']=[dict(box=[x+pad,y+64+p['top'],w-2*pad,p['height']],render_cell_px=p['render_cell_px']) for p in active['panel_layout']]
timeline=dict(source_width=source_width,source_height=source_height,fps=fps,raw_frame_count=old['raw_frame_count'],output_frame_count=nframes,anchors=anchors,cuts=cuts,zooms=zooms,badges=badges,camera='Opaque cards throughout motion; live source frame at 30% brightness, Gaussian blur 1.2 px; whole-raster spotlight panels, 90% frame width, >=40% frame height; 0.4 s cosine ease from source to card; border and shadow; caption unzoomed.',source_capture_sha256=capture['mp4'])
(out/'timeline.json').write_text(json.dumps(timeline,indent=2)+'\n')
def run(*args):return subprocess.run(args,check=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE).stdout
font='/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf';caption_font=ImageFont.truetype(font,32);badge_font=ImageFont.truetype(font,26)
checks=out/'window-sources';checks.mkdir(exist_ok=True)
for p in checks.glob('*.png'):p.unlink()
with tempfile.TemporaryDirectory(prefix='squad-spotlight-') as tmp:
 tmp=Path(tmp);run('ffmpeg','-v','error','-i',str(raw),'-vf','fps=10',str(tmp/'%05d.png'))
 files=sorted(tmp.glob('*.png'));assert len(files)==old['raw_frame_count'];rendered=tmp/'rendered';rendered.mkdir()
 for oi,ri in enumerate(kept):
  frame=Image.open(files[ri]).convert('RGB');t=oi/fps
  active=next((z for z in zooms if z['start']<=t<z['end']),None)
  if active:
   z=active;elapsed=t-z['start']
   if not z.get('hold_end'):elapsed=min(elapsed,z['end']-t)
   ease=.5-.5*math.cos(math.pi*min(1,max(0,elapsed/.4)))
   context_ease=0 if z.get('kind')=='inset' else ease
   live=frame.filter(ImageFilter.GaussianBlur(1.2*context_ease));live=ImageEnhance.Brightness(live).enhance(1-.7*context_ease)
   cw,ch=z['card_width'],z['card_height'];primary=z['panel_layout'][z['primary_panel']]
   bx,by,bw,bh=primary['box']
   # Sample inside the verified right text margin, never the transcript's rule.
   card=Image.new('RGB',(cw,ch),frame.getpixel((bx+bw-8,by+8)))
   for p in z['panel_layout']:
    x,y,w,h=p['box'];region=frame.crop((x,y,x+w,y+h)).resize((cw-2*pad,p['height']),Image.Resampling.LANCZOS);card.paste(region,(pad,p['top']))
   draw=ImageDraw.Draw(card);draw.rounded_rectangle((0,0,cw-1,ch-1),radius=10,outline='#9399b2',width=2)
   # Begin at the real primary rectangle; neighbouring strips fade in with it.
   x,y,w,h=primary['box'];initial_scale=1/primary['scale'];scale=initial_scale+(1-initial_scale)*ease
   rw,rh=round(cw*scale),round(ch*scale)
   sx=x-pad*initial_scale;sy=y-primary['top']*initial_scale;dx,dy,_,_=z['card_box']
   px=round(sx+(dx-sx)*ease);py=round(sy+(dy-sy)*ease)
   card=card.resize((rw,rh),Image.Resampling.LANCZOS).convert('RGBA');card.putalpha(255)
   shadow=Image.new('RGBA',live.size);sd=ImageDraw.Draw(shadow);sd.rounded_rectangle((px+3,py+8,px+rw+3,py+rh+8),radius=12,fill=(0,0,0,round(170*ease)));shadow=shadow.filter(ImageFilter.GaussianBlur(13))
   base=live.convert('RGBA');base.alpha_composite(shadow);base.alpha_composite(card,(px,py));frame=base.convert('RGB')
  canvas=Image.new('RGB',(source_width,source_height+64),'#11111b');canvas.paste(frame,(0,64));d=ImageDraw.Draw(canvas);d.text((24,14),'offline fixture · Squad v0.8.0',font=caption_font,fill='#cdd6f4')
  cutlabels=[]
  for c in cuts:
   at=output_frame(c['start_frame'])/fps
   if at<=t<at+1.8:cutlabels.append(('TIME CUT' if c['kind']=='wait' else 'CUT')+f" {c['removed_seconds']:g} s")
  labels=[] if cutlabels else [b['text'] for b in badges if b['start']<=t<b['end']]
  if active:labels.append('palette' if active.get('kind')=='inset' else 'zoom')
  labels+=cutlabels
  if labels:
   label=' · '.join(labels);width=d.textbbox((0,0),label,font=badge_font)[2];assert width<720,(name,label,width);d.text((source_width-64-width,18),label,font=badge_font,fill='#f9e2af')
  canvas.save(rendered/f'{oi+1:05}.png')
 for z in zooms:
  idx=anchors[z['moment']]['output_frame'];source=Image.open(files[kept[idx]])
  for i,p in enumerate(z['panel_layout']):
   x,y,w,h=p['box'];source.crop((x,y,x+w,y+h)).save(checks/f'{z["moment"]}-panel-{i}.png')
 run('ffmpeg','-v','error','-framerate','10','-i',str(rendered/'%05d.png'),'-c:v','libx264','-preset','fast','-crf','18','-pix_fmt','yuv420p','-y',str(media/(name+'.mp4')))
print(name+': live-context spotlight complete')
