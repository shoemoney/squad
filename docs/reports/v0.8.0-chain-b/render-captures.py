"""Render synthetic 80x24 Ratatui cell captures without a browser or provider."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
import json
root=Path(__file__).parent
font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf',14)
for path in (root/'captures').glob('*.txt'):
    rows=path.read_text().splitlines()
    assert len(rows)==24, (path,len(rows))
    picture=Image.new('RGB',(800,480),(16,21,29))
    draw=ImageDraw.Draw(picture)
    for y,line in enumerate(rows):
        for x,ch in enumerate(line):
            draw.text((x*10,y*20),ch,font=font,fill=(225,228,235))
    picture.save(path.with_suffix('.png'))
for name in ['header-patch','patch-details']:
    path=root/'polish-d-captures'/f'{name}-80.json'
    if path.exists():
        value=json.loads(path.read_text())
        text='\n'.join(''.join(c['symbol'] for c in value['cells'][y*80:(y+1)*80]) for y in range(24))
        target=root/'captures'/f'{name}.txt'
        target.write_text(text)
        picture=Image.new('RGB',(800,480),(16,21,29))
        draw=ImageDraw.Draw(picture)
        for y,line in enumerate(text.splitlines()):
            for x,ch in enumerate(line): draw.text((x*10,y*20),ch,font=font,fill=(225,228,235))
        picture.save(target.with_suffix('.png'))
