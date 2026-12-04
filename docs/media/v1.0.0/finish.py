#!/usr/bin/python3
"""Optimize GIF, retain MP4, extract six full-size stills and scan their text."""
import hashlib,json,os,re,subprocess,sys,tempfile,shutil
from pathlib import Path
from PIL import Image,ImageDraw
os.environ['OMP_THREAD_LIMIT']='1'
b=Path(__file__).resolve().parent
run=lambda *a:subprocess.check_output(a,stderr=subprocess.PIPE)
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
for name in sys.argv[1:]:
 d=b/'evidence'/name; mp4=b/f'{name}.mp4'; gif=b/f'{name}.gif'
 info=json.loads(run('ffprobe','-v','error','-show_format','-show_streams','-of','json',str(mp4))); duration=float(info['format']['duration'])
 with tempfile.TemporaryDirectory() as tmp:
  raw=Path(tmp)/'raw.gif'
  run('ffmpeg','-v','error','-threads','2','-filter_complex_threads','1','-i',str(mp4),'-vf','fps=5,split[a][b];[a]palettegen=max_colors=96[p];[b][p]paletteuse=dither=bayer:bayer_scale=4','-y',str(raw))
  run('gifsicle','-O3','--lossy=80',str(raw),'-o',str(gif)); assert gif.stat().st_size<8000000
 texts=[]; samples=[]
 with tempfile.TemporaryDirectory() as extracted:
  run('ffmpeg','-v','error','-threads','2','-i',str(gif),'-vsync','0',str(Path(extracted)/'%05d.png'))
  frames=sorted(Path(extracted).glob('*.png')); assert len(frames)>=6
  indices=[round((len(frames)-1)*i/5) for i in range(6)]
  if name.endswith('-close'):
   times=json.loads((b/'close-plan.json').read_text())[name.removesuffix('-close')]['review_times']
   g=Image.open(gif);starts=[];elapsed=0
   for j in range(g.n_frames):
    g.seek(j);starts.append(elapsed);elapsed+=g.info.get('duration',0)/1000
   assert len(starts)==len(frames)
   indices=[max(j for j,start in enumerate(starts) if start<=t) for t in times]
  for i in range(6):
   frame=d/f'frame-{i+1}.png';shutil.copyfile(frames[indices[i]],frame)
   texts.append(run('tesseract',str(frame),'stdout','--psm','11').decode()); im=Image.open(frame).convert('RGB'); samples.append(im.resize((656,round(im.height/2))))
 (d/'frames.txt').write_text('\n\n'.join(texts))
 w,h=samples[0].size; sheet=Image.new('RGB',(w*2,(h+24)*3),'#181825');draw=ImageDraw.Draw(sheet)
 for i,im in enumerate(samples):
  x=i%2*w;y=i//2*(h+24);sheet.paste(im,(x,y+24));draw.text((x+8,y+4),f'Frame {i+1}',fill='white')
 sheet.save(d/'contact.png')
 inputs={'tape':(b/'tapes'/f'{name}.tape').read_bytes(),'gif_frames_text':'\n'.join(texts).encode(),'mp4_metadata':json.dumps(info).encode(),'gif_bytes':gif.read_bytes()}
 # Provider prefix assembled so the scanner itself contains no matching literal.
 prefix=b'sk'+b'-or'+b'-'; matches={k:v.lower().count(prefix) for k,v in inputs.items()}; assert not any(matches.values()),matches
 m=dict(name=name,seconds=duration,width=info['streams'][0]['width'],height=info['streams'][0]['height'],gif_bytes=gif.stat().st_size,mp4_bytes=mp4.stat().st_size,credential_prefix_matches=matches,sha256={p.suffix:sha(p) for p in (gif,mp4)},full_size_frames=6,visual_review='pending')
 (d/'measure.json').write_text(json.dumps(m,indent=2)+'\n'); print(name,round(duration,1),gif.stat().st_size,flush=True)
