#!/usr/bin/env python3
"""Measure rendered text contrast in a screenshot region.

Usage: contrast.py IMAGE COL ROW COLS ROWS [CELL_W CELL_H]
The region is given in terminal cells (default cell 9x18 px). Background = most common colour
in the region; ink = the pixel furthest in luminance from it (anti-aliased stems reach the
true text colour at this font size, so this is a floor within about 5%).
Prints: bg, ink, WCAG contrast ratio.
"""
import re
import subprocess
import sys
from collections import Counter

img, c, r, w, h = sys.argv[1], *map(int, sys.argv[2:6])
cw, ch = (int(sys.argv[6]), int(sys.argv[7])) if len(sys.argv) > 7 else (9, 18)
geo = f"{w*cw}x{h*ch}+{c*cw}+{r*ch}"
txt = subprocess.run(["convert", img, "-crop", geo, "+repage", "txt:-"], capture_output=True, text=True, check=True).stdout
px = [tuple(map(int, m)) for m in re.findall(r"\((\d+),(\d+),(\d+)(?:,\d+)?\)\s+#", txt)]

def lum(p):
    f = lambda v: (v / 255 / 12.92) if v / 255 <= 0.04045 else ((v / 255 + 0.055) / 1.055) ** 2.4
    return 0.2126 * f(p[0]) + 0.7152 * f(p[1]) + 0.0722 * f(p[2])

bg = Counter(px).most_common(1)[0][0]
ink = max(set(px), key=lambda p: abs(lum(p) - lum(bg)))
a, b = lum(bg), lum(ink)
ratio = (max(a, b) + 0.05) / (min(a, b) + 0.05)
print(f"bg=#{bg[0]:02x}{bg[1]:02x}{bg[2]:02x} ink=#{ink[0]:02x}{ink[1]:02x}{ink[2]:02x} contrast={ratio:.2f}")
