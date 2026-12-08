#!/usr/bin/env python3
"""Rasterize the recorded 80x24 PTY/TestBackend cells; never invent screen text."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
import unicodedata
root = Path(__file__).parent / 'captures'
font = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf', 14)
for source in sorted(root.glob('*.txt')):
    lines = source.read_text().splitlines()
    assert len(lines) == 24, (source, len(lines))
    picture = Image.new('RGB', (800, 480), '#10151e')
    draw = ImageDraw.Draw(picture)
    for row, text in enumerate(lines):
        column = 0
        for char in text:
            draw.text((column * 10, row * 20), char, font=font, fill='#e3e8f0')
            if not unicodedata.combining(char):
                column += 2 if unicodedata.east_asian_width(char) in ('W', 'F') else 1
    picture.save(source.with_suffix('.png'))
