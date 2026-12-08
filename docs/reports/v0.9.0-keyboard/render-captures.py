"""Rasterize the saved 80x24 app cells and PTY text; no provider or browser.

.cells.json captures retain Ratatui colors. PTY captures are monochrome text
rasterizations; their original ANSI streams are retained alongside them.
"""
from pathlib import Path
import json
import re
import unicodedata
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).parent / 'captures'
FONT = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf', 14)
NAMED = {'Reset': (225, 228, 235), 'Black': (0,0,0), 'White': (255,255,255),
         'Gray': (190,190,190), 'DarkGray': (100,100,100), 'Red': (205,70,70),
         'Green': (70,190,100), 'Blue': (80,120,220), 'Yellow': (210,190,60),
         'Cyan': (70,190,200), 'Magenta': (190,80,190)}

def color(value, background=False):
    if value == 'Reset':
        return (16,21,29) if background else (225,228,235)
    rgb = re.fullmatch(r'Rgb\((\d+), (\d+), (\d+)\)', value)
    if rgb:
        return tuple(map(int, rgb.groups()))
    indexed = re.fullmatch(r'Indexed\((\d+)\)', value)
    if indexed:
        n = int(indexed[1])
        if n >= 232:
            return (8+(n-232)*10,)*3
        if n >= 16:
            n -= 16
            levels = [0,95,135,175,215,255]
            return (levels[n//36], levels[(n//6)%6], levels[n%6])
    return NAMED.get(value.replace('Light',''), (225,228,235))

for path in ROOT.glob('*.txt'):
    cells_path = path.with_suffix('.cells.json')
    picture = Image.new('RGB', (800,480), (16,21,29))
    draw = ImageDraw.Draw(picture)
    if cells_path.exists():
        cells = json.loads(cells_path.read_text())
        assert len(cells) == 80*24
        for n, cell in enumerate(cells):
            x,y = (n%80)*10,(n//80)*20
            fg,bg = color(cell['fg']),color(cell['bg'],True)
            if 'REVERSED' in cell['modifiers']:
                fg,bg = bg,fg
            draw.rectangle((x,y,x+9,y+19),fill=bg)
            draw.text((x,y),cell['symbol'],font=FONT,fill=fg)
    else:
        rows = path.read_text().splitlines()
        assert len(rows) <= 24, (path,len(rows))
        for y,row in enumerate(rows):
            x=0
            for ch in row:
                draw.text((x*10,y*20),ch,font=FONT,fill=(225,228,235))
                x += 2 if unicodedata.east_asian_width(ch) in ('W','F') else 1
    picture.save(path.with_suffix('.png'))

paths = sorted(ROOT.glob('*.png'))
for offset in range(0,len(paths),6):
    group = paths[offset:offset+6]
    sheet = Image.new('RGB',(1200, (len(group)+1)//2*390),(32,32,32))
    draw = ImageDraw.Draw(sheet)
    for i,path in enumerate(group):
        x,y=(i%2)*600,(i//2)*390
        draw.text((x+5,y+3),path.stem,font=FONT,fill='white')
        shot=Image.open(path)
        shot.thumbnail((600,360))
        sheet.paste(shot,(x,y+25))
    sheet.save(ROOT.parent/f'final-inspection-{offset//6+1}.png')
