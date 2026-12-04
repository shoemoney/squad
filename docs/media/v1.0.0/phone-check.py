#!/usr/bin/python3
"""Make actual 324px-wide review frames, including the crop plan's critical moments."""
import json,subprocess,sys
from pathlib import Path
from PIL import Image,ImageDraw
b=Path(__file__).resolve().parent;plan=json.loads((b/'close-plan.json').read_text())
for name in sys.argv[1:]:
 d=b/'evidence'/f'{name}-close';images=[];texts=[]
 for i,t in enumerate(plan[name]['critical']):
  full=d/f'critical-{i+1}.png'; phone=d/f'phone-critical-{i+1}.png'
  subprocess.run(['ffmpeg','-v','error','-threads','2','-ss',str(t),'-i',str(b/f'{name}-close.mp4'),'-frames:v','1','-y',str(full)],check=True)
  with Image.open(full) as im: im.resize((324,198),Image.Resampling.LANCZOS).save(phone)
  images.append(Image.open(phone).convert('RGB'));texts.append(subprocess.check_output(['tesseract',str(phone),'stdout','--psm','11'],stderr=subprocess.DEVNULL,text=True))
 sheet=Image.new('RGB',(648,222*((len(images)+1)//2)),'#11111b');draw=ImageDraw.Draw(sheet)
 for i,im in enumerate(images):
  x=i%2*324;y=i//2*222;sheet.paste(im,(x,y+24));draw.text((x+8,y+5),f'{name} at {plan[name]["critical"][i]}s',fill='white')
 sheet.save(d/'phone-critical-contact.png');(d/'phone-text.txt').write_text('\n\n'.join(texts))
 frame_sheet=Image.new('RGB',(648,666),'#11111b');frame_draw=ImageDraw.Draw(frame_sheet)
 for i,f in enumerate(sorted(d.glob('frame-*.png'))):
  with Image.open(f) as im: phone=im.resize((324,198),Image.Resampling.LANCZOS)
  phone.save(d/('phone-'+f.name));x=i%2*324;y=i//2*222;frame_sheet.paste(phone,(x,y+24));frame_draw.text((x+8,y+5),f'Frame {i+1} at 324px',fill='white')
 frame_sheet.save(d/'phone-frames-contact.png')
 print('phone frames',name,flush=True)
