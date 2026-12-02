#!/usr/bin/env python3
"""Offline 80x24 setup handoff and faithful cell rendering. Requires Pillow, pyte."""
import argparse, codecs, fcntl, json, os, pty, re, select, struct, subprocess, tempfile, termios, time
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont


FONT = ImageFont.truetype("/System/Library/Fonts/Menlo.ttc", 16)
COLORS = {"default":"#d0d0d0", "black":"#000000", "red":"#aa0000", "green":"#00aa00", "brown":"#aa5500", "blue":"#0000aa", "magenta":"#aa00aa", "cyan":"#00aaaa", "white":"#dddddd", "brightblack":"#555555", "brightred":"#ff5555", "brightgreen":"#55ff55", "brightbrown":"#ffff55", "brightblue":"#5555ff", "brightmagenta":"#ff55ff", "brightcyan":"#55ffff", "brightwhite":"#ffffff"}
def color(value, background=False):
    rgb = re.fullmatch(r"Rgb\((\d+), (\d+), (\d+)\)", value)
    if rgb: return tuple(map(int, rgb.groups()))
    if value in ("Reset", "default"): return "#1e1e2e" if background else "#cdd6f4"
    if re.fullmatch(r"[0-9a-f]{6}", value): return "#"+value
    return COLORS.get(value.lower(), "#1e1e2e" if background else "#cdd6f4")
def render(cells, path, width):
    im = Image.new("RGB", (width*10+24,24*21+24), "#1e1e2e")
    draw = ImageDraw.Draw(im)
    for i,c in enumerate(cells):
        x,y = 12+(i%width)*10,12+(i//width)*21
        draw.rectangle((x,y,x+9,y+20), fill=color(c["bg"], True))
        draw.text((x,y),c["text"],font=FONT,fill=color(c["fg"]))
    im.save(path)

for source in Path("docs/reports/polish-f").glob("*.json"):
    cells=json.loads(source.read_text())
    if isinstance(cells,list):render(cells,source.with_suffix(".png"),int(source.stem.rsplit("-",1)[1]))
