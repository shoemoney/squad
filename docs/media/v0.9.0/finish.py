#!/usr/bin/python3
"""Encode, extract six evenly spaced 800px frames, contact sheet and credential checks."""
import concurrent.futures,hashlib,json,os,re,subprocess,sys,tempfile
os.environ["OMP_THREAD_LIMIT"]="1"
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont,ImageStat
base=Path(__file__).resolve().parent
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
def run(*args):return subprocess.check_output(args,stderr=subprocess.PIPE)
# Prefix checks deliberately include short key-like values, not just full keys.
patterns=[rb'sk-[a-z0-9_-]{8,}',rb'AIza[0-9A-Za-z_-]{20,}',rb'gh[pousr]_[A-Za-z0-9]{20,}',rb'Bearer\s+(?!fixture)[A-Za-z0-9_.-]{16,}']
for name in sys.argv[1:]:
 d=base/'evidence'/name;mp4=base/f'{name}.mp4';gif=base/f'{name}.gif'
 with tempfile.TemporaryDirectory(prefix='squad-recording-review-') as temp:
  temp=Path(temp)
  run('ffmpeg','-v','error','-threads','2','-i',str(mp4),'-filter_complex_threads','1','-vf','split[a][b];[a]palettegen=max_colors=128[p];[b][p]paletteuse=dither=bayer:bayer_scale=3','-y',str(temp/'raw.gif'))
  run('gifsicle','-O3','--lossy=60','--colors','128',str(temp/'raw.gif'),'-o',str(gif));assert gif.stat().st_size<8000000
  run('ffmpeg','-v','error','-threads','2','-i',str(mp4),'-vsync','0',str(temp/'%05d.png'))
  files=sorted(temp.glob('*.png'));font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf',20)
  indices=[round(i*(len(files)-1)/5) for i in range(6)]; samples=[]
  for i,idx in enumerate(indices):
   im=Image.open(files[idx]).convert('RGB');im=im.resize((800,round(im.height*800/im.width)),Image.Resampling.LANCZOS);im.save(d/f'frame-{i+1}.png');samples.append(im)
  w,h=samples[0].size;contact=Image.new('RGB',(w*2,(h+32)*3),'#11111b');draw=ImageDraw.Draw(contact)
  for i,(im,idx) in enumerate(zip(samples,indices)):
   x=i%2*w;y=i//2*(h+32);contact.paste(im,(x,y+32));draw.text((x+10,y+5),f'{idx/10:.1f}s / frame {idx}',font=font,fill='white')
  contact.save(d/'contact.png')
  # Inspect every decoded frame for blank body; deduplicate before OCR.
  unique={};blank=[]
  for i,f in enumerate(files):
   im=Image.open(f).convert('RGB')
   if max(ImageStat.Stat(im.crop((0,64,im.width,im.height))).stddev)<4:blank.append(i)
   unique.setdefault(hashlib.sha256(im.tobytes()).hexdigest(),f)
  assert not blank,blank
  with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:
   ocr=b'\n'.join(pool.map(lambda f:run('tesseract',str(f),'stdout','--psm','11'),unique.values()))
  metadata=run('ffprobe','-v','error','-show_format','-show_streams','-of','json',str(mp4))
  inputs={'.tape':(base/f'{name}.tape').read_bytes(),'.gif':gif.read_bytes(),'.mp4-metadata':metadata,'decoded-text':ocr}
  scans={kind:sum(len(re.findall(p,data,re.I)) for p in patterns) for kind,data in inputs.items()};assert sum(scans.values())==0,scans
  g=Image.open(gif);gd=0
  for i in range(g.n_frames):g.seek(i);gd+=g.info.get('duration',0)
  result=dict(clip=name,gif=dict(bytes=gif.stat().st_size,frames=g.n_frames,seconds=gd/1000),mp4=dict(bytes=mp4.stat().st_size,frames=len(files),seconds=len(files)/10),credential_matches=scans,blank_frames=blank,unique_frames_ocr=len(unique),sha256={ext:sha(base/f'{name}{ext}') for ext in ('.tape','.gif','.mp4')},review_frames={p.name:sha(p) for p in sorted(d.glob('frame-*.png'))},contact_sha256=sha(d/'contact.png'))
  (d/'measure.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result),flush=True)
