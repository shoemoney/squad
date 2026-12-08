#!/usr/bin/env python3
"""Rasterize offline Ratatui fixture cells. Requires Pillow and macOS Menlo.

UX_C_CAPTURE=/tmp/ux-c-cells cargo test -p squad-tui --test ux_c_layout
python3 scripts/ux-c-captures.py /tmp/ux-c-cells docs/reports/ux-c-layout
"""
import json
import re
import sys
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

FONT = ImageFont.truetype("/System/Library/Fonts/Menlo.ttc", 16)
BOLD = ImageFont.truetype("/System/Library/Fonts/Menlo.ttc", 16, index=1)
COLORS = {"Gray":"#aaaaaa", "DarkGray":"#777777", "Yellow":"#ffd23f", "Red":"#ff5f5f", "Green":"#00dd88", "Cyan":"#00cccc", "Magenta":"#dd66dd", "Blue":"#4499ff", "White":"#eeeeee", "Black":"#10141c"}
def color(value, background=False):
    match = re.fullmatch(r"Rgb\((\d+), (\d+), (\d+)\)", value)
    return tuple(map(int, match.groups())) if match else COLORS.get(value, "#10141c" if background else "#e5e9f0")

def render(source, output):
    width, height = map(int, source.stem.rsplit("-", 1)[1].split("x"))
    cells = json.loads(source.read_text())
    image = Image.new("RGB", (width*10+24, height*21+24), "#10141c")
    draw = ImageDraw.Draw(image)
    for i, cell in enumerate(cells):
        x, y = 12+i%width*10, 12+i//width*21
        foreground, background = color(cell["fg"]), color(cell["bg"], True)
        modifiers = cell.get("modifier", "")
        if "REVERSED" in modifiers:
            foreground, background = background, foreground
        draw.rectangle((x,y,x+9,y+20), fill=background)
        draw.text((x,y), cell["text"], font=BOLD if "BOLD" in modifiers else FONT, fill=foreground)
    image.save(output)

if __name__ == "__main__":
    source, output = map(Path, sys.argv[1:3])
    output.mkdir(parents=True, exist_ok=True)
    for file in source.glob("*.json"):
        render(file, output/(file.stem+".png"))
