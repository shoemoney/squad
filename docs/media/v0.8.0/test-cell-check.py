#!/usr/bin/python3
"""No gate exceptions: accept clean short text/masks, reject clipped glyphs."""
import json,sys
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
from cell_check import source_check
font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf',26)
im=Image.new('RGB',(740,38),'#1e1e2e');ImageDraw.Draw(im).text((14,0),'Now what?',font=font,fill='#cdd6f4')
cases=[]
for label,image,expected in [('short complete line',im,True),('right clipping',im.crop((0,0,160,38)),False),('bottom clipping',im.crop((0,0,740,25)),False)]:
 result=source_check(image,32);assert result['pass_']==expected;cases.append(dict(name=label,expected=expected,**result))
mask=Image.new('RGB',(350,20),'#313244');d=ImageDraw.Draw(mask)
for x in range(14,150,15):d.ellipse((x,6,x+6,12),fill='#cdd6f4')
assert source_check(mask,32)['pass_'];cases.append(dict(name='masked field with no OCR words',expected=True,**source_check(mask,32)))
for colour,textcolour in [('#f9edc8','#444444'),('#b4befe','#11111b')]:
 selected=Image.new('RGB',(740,38),colour);ImageDraw.Draw(selected).text((14,0),'FREE ready',font=font,fill=textcolour)
 result=source_check(selected,32);assert result['pass_'];cases.append(dict(name='light or selected background',expected=True,**result))
r=Path(sys.argv[1]);(r/'checks').mkdir(exist_ok=True);(r/'checks/cell-gate-self-test.json').write_text(json.dumps(dict(pass_=True,cases=cases),indent=2)+'\n');print('Six source-pixel boundary tests passed')
