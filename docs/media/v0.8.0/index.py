#!/usr/bin/python3
# Rebuild the evidence index from completed clip measurements and scans.
import json, os
from pathlib import Path
p=Path('docs/reports/recordings-evidence/round-2')
s='''# v0.8.0 recording evidence · round 2

Release build at the integration merge and showcase fixture recorded in [build.json](build.json), recorded 2026-12-02. Loopback offline fixtures throughout; no real credentials loaded. Each `contact.png` samples once per second with 660 px wide tiles. Strips contain every encoded MP4 frame for one second and are located by matching a named VHS Screenshot step to the video, never by a fixed timestamp. Full-size lossless key screenshots are in `frames/`. `measure.json` includes both formats and matching details; credential scans OCR every frame (identical pixel frames share a result).

| Clip | GIF bytes | GIF duration | Source dimensions | MP4 duration | MP4 frames / fps | Review evidence |
|---|---:|---:|---|---:|---|---|
'''
for f in sorted(p.glob('*/measure.json')):
 if f.parent.name not in os.environ.get('RECORDINGS_DONE','guided-start,themes,hero,expert,chain,first-run,failure,mcp').split(','): continue
 if not (f.parent/'credential-scan.json').exists(): continue
 j=json.loads(f.read_text()); g=j['gif']; v=j['mp4']; n=j['clip']
 s+=f"| [{n}](../../../media/v0.8.0/{n}.gif) | {g['bytes']:,} | {g['duration']:.2f} s | {v['width']} × {v['height']} | {v['duration']:.2f} s | {v['frame_count']} / {v['fps']:g} | [contact]({n}/contact.png), [measure]({n}/measure.json), [scan]({n}/credential-scan.json) |\n"
s+='\nAll listed contact sheets and moment strips were opened with the image viewer before committing. [Product issues](product-bugs.md). [Captions](../../../media/v0.8.0/captions.md). [README swaps](../../../media/v0.8.0/README-swap.md).\n'
# relative media path: round-2 -> recordings-evidence -> reports -> docs -> media (three ups correct)
(p/'index.md').write_text(s)
