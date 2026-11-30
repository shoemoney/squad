#!/usr/bin/env python3
"""Audit the colour escapes in a raw terminal byte capture.

Usage: sgr_audit.py CAPTURE [--max-slot N] [--allow-colour]
Prints a summary and exits 1 when a rule is broken:
  * RGB (38;2 / 48;2 / 58;2) is present and --max-slot is 15 or lower
  * an indexed colour (38;5;n / 48;5;n) uses n above --max-slot
  * a colour is present at all and --no-colour was given
"""
import re
import sys
from collections import Counter

data = open(sys.argv[1], "rb").read().decode("latin-1")
args = sys.argv[2:]
max_slot = int(args[args.index("--max-slot") + 1]) if "--max-slot" in args else 255
no_colour = "--no-colour" in args

sgr = re.findall(r"\x1b\[([0-9;:]*)m", data)
kinds = Counter()
slots = Counter()
bad = []
for body in sgr:
    p = [int(x) if x else 0 for x in re.split(r"[;:]", body)]
    i = 0
    while i < len(p):
        n = p[i]
        if n in (38, 48, 58):
            mode = p[i + 1] if i + 1 < len(p) else None
            if mode == 2:
                kinds["rgb"] += 1
                i += 5
                continue
            if mode == 5:
                slot = p[i + 2]
                slots[slot] += 1
                kinds[f"indexed:{'0-15' if slot < 16 else '16-255'}"] += 1
                if slot > max_slot:
                    bad.append(("slot>" + str(max_slot), body))
                i += 3
                continue
        elif 30 <= n <= 37 or 40 <= n <= 47:
            kinds["ansi8"] += 1
            slots[n % 10 if n < 40 else n - 40] += 1
        elif 90 <= n <= 97 or 100 <= n <= 107:
            kinds["ansi-bright"] += 1
        elif n in (39, 49):
            kinds["default-colour"] += 1
        elif n in (1, 2, 3, 4, 7, 9, 22, 23, 24, 27, 29, 0):
            kinds[f"attr:{n}"] += 1
        else:
            kinds[f"other:{n}"] += 1
        i += 1

osc = Counter(re.findall(r"\x1b\](\d+);", data))
print(f"file: {sys.argv[1]}  bytes: {len(data)}  sgr-sequences: {len(sgr)}")
print("colour/attr uses:", dict(sorted(kinds.items())))
print("colour slots used (0-15 = the terminal's own palette):", sorted(slots) if len(slots) < 40 else f"{len(slots)} distinct")
print("OSC sequences by number:", dict(sorted(osc.items())))
colour_uses = sum(v for k, v in kinds.items() if k in ("rgb", "ansi8", "ansi-bright") or k.startswith("indexed"))
print("rgb sequences:", kinds["rgb"])
if no_colour and colour_uses:
    bad.append(("colour present", f"{colour_uses} colour sequences"))
if "--max-slot" in args and max_slot <= 15 and kinds["rgb"]:
    bad.append(("rgb", f"{kinds['rgb']} rgb sequences"))
if bad:
    print("FAIL:", bad[:5])
    sys.exit(1)
print("PASS")
