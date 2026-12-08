"""Rasterize exact Ratatui TestBackend cells from proven_models captures; no provider or browser."""
from pathlib import Path
import json
from PIL import Image, ImageDraw, ImageFont
root = Path(__file__).parent / 'captures'
font = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf', 16)
for path in root.glob('*.json'):
    value = json.loads(path.read_text())
    picture = Image.new('RGB', (value['width'] * 10, value['height'] * 20))
    draw = ImageDraw.Draw(picture)
    for index, cell in enumerate(value['cells']):
        x = index % value['width'] * 10
        y = index // value['width'] * 20
        draw.rectangle((x, y, x + 9, y + 19), fill=tuple(cell['bg']))
        draw.text((x, y), cell['text'], font=font, fill=tuple(cell['fg']))
    picture.save(path.with_suffix('.png'))
