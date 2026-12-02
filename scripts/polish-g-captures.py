#!/usr/bin/env python3
"""Rasterize actual Ratatui cell captures at 80 and 82 columns. Requires Pillow; the optional PTY frame also requires pyte."""
import json, re
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont


FONT = ImageFont.truetype("/System/Library/Fonts/Menlo.ttc", 16)
FONTS = [ImageFont.truetype("/System/Library/Fonts/Menlo.ttc", 16, index=i) for i in range(4)]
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
    for i,c in enumerate(cells):
        x,y = 12+(i%width)*10,12+(i//width)*21
        modifier = c.get("modifier", "")
        style = int("BOLD" in modifier) + 2 * int("ITALIC" in modifier)
        if any(0x2500 <= ord(ch) <= 0x259f for ch in c["text"]): style = 0
        draw.text((x,y),c["text"],font=FONTS[style],fill=color(c["fg"]))
    im.save(path)

root = Path("docs/reports/polish-g")
ansi = root / "edited-key-80x24.ansi"
if ansi.exists():
    import pyte
    screen = pyte.Screen(80,24)
    pyte.Stream(screen).feed(ansi.read_bytes().decode("utf-8", "replace"))
    cells = []
    for y in range(24):
        for x in range(80):
            c = screen.buffer[y][x]
            fg,bg = (c.bg,c.fg) if c.reverse else (c.fg,c.bg)
            cells.append({"text":c.data,"fg":fg,"bg":bg,"modifier":("BOLD " if c.bold else "")+("ITALIC" if c.italics else "")})
    (root / "edited-key-80.json").write_text(json.dumps(cells))

for source in root.glob("*.json"):
    cells=json.loads(source.read_text())
    if isinstance(cells,list) and cells and isinstance(cells[0],dict) and "text" in cells[0]:
        width = int(source.stem.rsplit("-",1)[1])
        assert len(cells) == width * 24, source
        render(cells,source.with_suffix(".png"),width)
