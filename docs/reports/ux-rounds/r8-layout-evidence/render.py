#!/usr/bin/env python3
"""Render labelled 80x24 TestBackend cells; Pillow and macOS Menlo required."""
import json
import re
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
ROOT = Path(__file__).parent
FONT = ImageFont.truetype("/System/Library/Fonts/Menlo.ttc", 14)
COLORS = {"Black": "#000000", "White": "#eeeeee", "Gray": "#bbbbbb", "DarkGray": "#777777", "Red": "#aa0000", "Green": "#00aa00", "Yellow": "#aaaa00", "Blue": "#0000aa", "Magenta": "#aa00aa", "Cyan": "#00aaaa"}
def color(value, background=False):
    rgb = re.fullmatch(r"Rgb\((\d+), (\d+), (\d+)\)", value)
    if rgb:
        return tuple(map(int, rgb.groups()))
    return COLORS.get(value, "#10141c" if background else "#dddddd")
def frame(path):
    cells = json.loads(path.read_text())
    im = Image.new("RGB", (800, 480), "#10141c")
    draw = ImageDraw.Draw(im)
    for i, cell in enumerate(cells):
        x, y = i % 80 * 10, i // 80 * 20
        fg, bg = color(cell["fg"]), color(cell["bg"], True)
        if "REVERSED" in cell["modifiers"]:
            fg, bg = bg, fg
        draw.rectangle((x, y, x + 9, y + 19), fill=bg)
        draw.text((x, y), cell["symbol"], font=FONT, fill=fg)
    return im
for name in ("room", "start", "build", "break", "result", "reader", "paid"):
    pair = Image.new("RGB", (1624, 510), "#10141c")
    draw = ImageDraw.Draw(pair)
    for column, stage in enumerate(("before", "after")):
        im = frame(ROOT / stage / f"{name}.cells.json")
        x = column * 824
        draw.text((x, 3), f"{stage}: {name} - 80x24 TestBackend rasterization", font=FONT, fill="white")
        pair.paste(im, (x, 30))
    pair.save(ROOT / f"{name}-pair.png")
