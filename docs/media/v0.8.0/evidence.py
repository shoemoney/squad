#!/usr/bin/python3
"""Encode GIF and derive review moments from named VHS steps, never fixed timestamps.
Run: /usr/bin/python3 docs/media/v0.8.0/evidence.py CLIP
Requires ffmpeg, ffprobe, gifsicle, Pillow. Images must be visually reviewed separately.
"""
import json, math, os, subprocess, sys, tempfile
from fractions import Fraction
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont, ImageChops, ImageStat
name=sys.argv[1]
media=Path(os.environ.get('REC_MEDIA_DIR','docs/media/v0.8.0')); out=Path(os.environ.get('REC_EVIDENCE_ROOT','docs/reports/recordings-evidence/round-2'))/name
out.mkdir(parents=True,exist_ok=True); (out/'frames').mkdir(exist_ok=True)
mp4=media/(name+'.mp4'); gif=media/(name+'.gif')
# A changed tape/camera must not leave obsolete reviewed moments behind.
for pattern in ['frames/*.png','*-420.png','strip-*.png']:
 for stale in out.glob(pattern): stale.unlink()
def run(*args): return subprocess.run(args,check=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE).stdout
# A permanent caption strip is part of both published formats, outside the terminal.
height=int(run('ffprobe','-v','error','-select_streams','v:0','-show_entries','stream=height','-of','csv=p=0',str(mp4)).strip())
if height == 840:
 staged=mp4.with_suffix('.captioned.mp4')
 vf="pad=iw:ih+52:0:52:color=0x11111b,drawtext=fontfile=/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf:text='offline fixture · Squad v0.8.0':fontcolor=0xcdd6f4:fontsize=26:x=20:y=9"
 badges={'expert':[('expert','Ctrl+G'),('guided-restored','Ctrl+G')], 'themes':[('mocha','/theme'),('dracula','Down'),('kept-theme','Enter')], 'first-run':[('free-scan','Enter'),('room-open','Enter')], 'failure':[('cause-and-options','Enter'),('repair','Enter')], 'chain':[('prd-content','PgDn')]}
 if name in badges:
  # Locate toggle snapshots in raw capture before adding badges; no timing guesses.
  with tempfile.TemporaryDirectory() as badge_tmp:
   run('ffmpeg','-v','error','-i',str(mp4),'-vf','fps=10',badge_tmp+'/%05d.png')
   bf=sorted(Path(badge_tmp).glob('*.png'))
   for moment,key_label in badges[name]:
    target=Image.open(out/'steps'/(moment+'.png')).convert('RGB').resize((132,84))
    errors=[sum(ImageStat.Stat(ImageChops.difference(target,Image.open(f).convert('RGB').resize((132,84)))).mean) for f in bf]
    at=next(i for i,e in enumerate(errors) if e <= min(errors)+0.8)/10
    vf+=f",drawtext=fontfile=/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf:text='{key_label}':fontcolor=0xf9e2af:fontsize=28:x=1120:y=9:enable='between(t,{at},{at+1})'"
 run('ffmpeg','-v','error','-i',str(mp4),'-vf',vf,'-r','10','-c:v','libx264','-crf','18','-pix_fmt','yuv420p','-y',str(staged))
 staged.replace(mp4)
probe=json.loads(run('ffprobe','-v','error','-show_streams','-show_format','-of','json',str(mp4)))
s=next(s for s in probe['streams'] if s['codec_type']=='video')
fps=float(Fraction(s['r_frame_rate'])); duration=float(probe['format']['duration'])
with tempfile.TemporaryDirectory(prefix='squad-evidence-') as tmp:
 tmp=Path(tmp)
 run('ffmpeg','-v','error','-i',str(mp4),'-vf','fps=10,split[a][b];[a]palettegen=max_colors=128[p];[b][p]paletteuse=dither=bayer:bayer_scale=3','-y',str(tmp/'raw.gif'))
 gif_encoding={'optimizer':'gifsicle -O3','lossy':60,'colors':128,'sample_fps':10}
 run('gifsicle','-O3','--lossy=60','--colors','128',str(tmp/'raw.gif'),'-o',str(gif))
 if gif.stat().st_size>8000000:
  # Lower temporal sampling preserves playback duration and text quality.
  run('ffmpeg','-v','error','-i',str(mp4),'-vf','fps=8,split[a][b];[a]palettegen=max_colors=96[p];[b][p]paletteuse=dither=bayer:bayer_scale=3','-y',str(tmp/'eight.gif'))
  run('gifsicle','-O3','--lossy=100','--colors','96',str(tmp/'eight.gif'),'-o',str(gif))
  gif_encoding.update(lossy=100,colors=96,sample_fps=8)
 if gif.stat().st_size>8000000:
  run('gifsicle','-O3','--lossy=140','--colors','64',str(tmp/'eight.gif'),'-o',str(gif))
  gif_encoding.update(lossy=140,colors=64)
 run('ffmpeg','-v','error','-i',str(mp4),'-vsync','0',str(tmp/'frame-%05d.png'))
 files=sorted(tmp.glob('frame-*.png'))
 # VHS Screenshot commands capture the action itself. Match each named screenshot
 # to decoded video frames using mean RGB error, independent of clock timing.
 thumbs=[Image.open(f).convert('RGB').crop((0,int(os.environ.get('REC_CAPTION_HEIGHT','52')),s['width'],s['height'])).resize((132,76)) for f in files]
 moments=[]
 for lineno,line in enumerate((media/(name+'.tape')).read_text().splitlines(),1):
  if line.startswith('Screenshot ') and '/steps/' in line:
   source=Path(line.split(' ',1)[1].strip('"')); target=Image.open(source).convert('RGB').resize((132,76))
   if os.environ.get('REC_TIMELINE') and json.loads((out/'timeline.json').read_text())['anchors'][source.stem].get('omitted'): continue
   errors=[sum(ImageStat.Stat(ImageChops.difference(target,im)).mean) for im in thumbs]
   idx=min(range(len(errors)),key=errors.__getitem__)
   if os.environ.get('REC_TIMELINE'):
    timeline=json.loads((out/'timeline.json').read_text()); idx=timeline['anchors'][source.stem]['output_frame']
   moments.append({'name':source.stem,'tape_line':lineno,'matched_frame':idx,'mean_rgb_error':(timeline['anchors'][source.stem]['match_error'] if os.environ.get('REC_TIMELINE') else errors[idx])})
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
  im=Image.open(files[m['matched_frame']]); im.save(out/'frames'/(m['name']+'.png')); im.resize((420,round(im.height*420/im.width))).save(out/(m['name']+'-420.png'))
  sheet(list(range(start,start+round(fps))),out/('strip-'+m['name']+'.png'),5)
 if os.environ.get('REC_TIMELINE'):
  timeline=json.loads((out/'timeline.json').read_text())
  for z in timeline['zooms']:
   if any(m['name']==z['moment'] for m in moments): continue
   im=Image.open(files[timeline['anchors'][z['moment']]['output_frame']]); im.save(out/'frames'/('camera-'+z['moment']+'.png')); im.resize((420,round(im.height*420/im.width))).save(out/('camera-'+z['moment']+'-420.png'))
   if timeline.get('schema') in (6,7):
    idx=timeline['anchors'][z['moment']]['output_frame'];sheet(list(range(idx,min(idx+round(fps),len(files)))),out/('strip-'+z['moment']+'.png'),5)
 g=Image.open(gif)
 measure={'clip':name,'source_commit':subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip(),'version':'0.8.0','fixture':True,'recorded':__import__('datetime').date.today().isoformat(),'gif':{'bytes':gif.stat().st_size,'width':g.width,'height':g.height,'frame_count':g.n_frames,'duration':sum((g.seek(i) or g.info.get('duration',0))/1000 for i in range(g.n_frames))},'mp4':{'bytes':mp4.stat().st_size,'width':s['width'],'height':s['height'],'duration':duration,'frame_count':len(files),'fps':fps},'moment_derivation':{'method':('Match named tape snapshots to raw frames, transform indices through declared cuts, and sample full-zoom payoff frames; see timeline.json.' if os.environ.get('REC_TIMELINE') else 'Match each named VHS Screenshot step to encoded frames by mean RGB error at 132x76 after excluding the caption strip. Every strip contains all consecutive encoded frames of one second.'),'moments':moments}}
 if (out/'source-capture.json').exists():measure['source_capture']=json.loads((out/'source-capture.json').read_text())
 measure['gif']['encoding']=gif_encoding
 measure['gif']['fps']=measure['gif']['frame_count']/measure['gif']['duration']
 (out/'measure.json').write_text(json.dumps(measure,indent=2)+'\n')
 print(json.dumps(measure))

subprocess.run(['/usr/bin/python3',str(Path(__file__).with_name('gif-payoff.py')),name],check=True)
