#!/usr/bin/python3
"""Encode GIF and derive review moments from named VHS steps, never fixed timestamps.
Run: /usr/bin/python3 docs/media/v0.8.0/evidence.py CLIP
Requires ffmpeg, ffprobe, gifsicle, Pillow. Images must be visually reviewed separately.
"""
import json, math, re, shlex, subprocess, sys, tempfile
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont, ImageChops, ImageStat
name=sys.argv[1]
media=Path('docs/media/v0.8.0'); out=Path('docs/reports/recordings-evidence/round-1')/name
out.mkdir(parents=True,exist_ok=True); (out/'frames').mkdir(exist_ok=True)
mp4=media/(name+'.mp4'); gif=media/(name+'.gif')
def run(*args): return subprocess.run(args,check=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE).stdout
probe=json.loads(run('ffprobe','-v','error','-show_streams','-show_format','-of','json',str(mp4)))
s=next(s for s in probe['streams'] if s['codec_type']=='video')
fps=eval(s['r_frame_rate'],{'__builtins__':{}}); duration=float(probe['format']['duration'])
with tempfile.TemporaryDirectory(prefix='squad-evidence-') as tmp:
 tmp=Path(tmp)
 run('ffmpeg','-v','error','-i',str(mp4),'-vf','fps=10,split[a][b];[a]palettegen=max_colors=128[p];[b][p]paletteuse=dither=bayer:bayer_scale=3','-y',str(tmp/'raw.gif'))
 run('gifsicle','-O3','--lossy=60','--colors','128',str(tmp/'raw.gif'),'-o',str(gif))
 run('ffmpeg','-v','error','-i',str(mp4),'-vsync','0',str(tmp/'frame-%05d.png'))
 files=sorted(tmp.glob('frame-*.png'))
 # VHS Screenshot commands capture the action itself. Match each named screenshot
 # to decoded video frames using mean RGB error, independent of clock timing.
 thumbs=[Image.open(f).convert('RGB').resize((132,90)) for f in files]
 moments=[]
 for lineno,line in enumerate((media/(name+'.tape')).read_text().splitlines(),1):
  if line.startswith('Screenshot '):
   source=Path(line.split(' ',1)[1]); target=Image.open(source).convert('RGB').resize((132,90))
   errors=[sum(ImageStat.Stat(ImageChops.difference(target,im)).mean) for im in thumbs]
   idx=min(range(len(errors)),key=errors.__getitem__)
   moments.append({'name':source.stem,'tape_line':lineno,'matched_frame':idx,'mean_rgb_error':errors[idx]})
 font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf',18)
 def sheet(indices,path,cols):
  w=660; h=round(s['height']*w/s['width']); tileh=h+28
  canvas=Image.new('RGB',(w*cols,tileh*math.ceil(len(indices)/cols)), '#11111b'); d=ImageDraw.Draw(canvas)
  for pos,i in enumerate(indices):
   im=Image.open(files[i]).convert('RGB').resize((w,h)); x=pos%cols*w; y=pos//cols*tileh
   canvas.paste(im,(x,y+28)); d.text((x+8,y+3),f'{i/fps:.2f}s · frame {i}',font=font,fill='white')
  canvas.save(path,optimize=True)
 sheet([min(round(i*fps),len(files)-1) for i in range(math.ceil(duration))],out/'contact.png',4)
 for m in moments:
  start=min(max(0,m['matched_frame']),len(files)-round(fps))
  m['start_frame']=start; m['seconds']=start/fps
  # Preserve the tape's lossless screenshot as the full-size key frame.
  sheet(list(range(start,start+round(fps))),out/('strip-'+m['name']+'.png'),5)
 g=Image.open(gif)
 measure={'clip':name,'source_commit':'b99d6bdd','version':'0.8.0','fixture':True,'recorded':'2026-12-02','gif':{'bytes':gif.stat().st_size,'width':g.width,'height':g.height,'frame_count':g.n_frames,'duration':sum((g.seek(i) or g.info.get('duration',0))/1000 for i in range(g.n_frames))},'mp4':{'bytes':mp4.stat().st_size,'width':s['width'],'height':s['height'],'duration':duration,'frame_count':len(files),'fps':fps},'moment_derivation':{'method':'Match each named VHS Screenshot step to encoded frames by mean RGB error at 132x90. Every strip contains all consecutive encoded frames of one second.','moments':moments}}
 measure['gif']['fps']=measure['gif']['frame_count']/measure['gif']['duration']
 (out/'measure.json').write_text(json.dumps(measure,indent=2)+'\n')
 print(json.dumps(measure))
