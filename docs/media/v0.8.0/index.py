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
s+='\n## Phone-width checks\n\nEach key moment also has a 420 px derivative beside its contact sheet. At that width I could read the short headings and counters: Build a plan / participant names (guided-start), champion and 9/8/6 scores (hero), finding headline and fenced-plan title (chain), theme name (themes), champion and Ctrl+G badge (expert), wizard step and FREE answered (first-run), Key rejected (failure), COMPLETE and finding titles (MCP). Long instructions, paths, menu descriptions and report paragraphs still require the full-size view; these are not claimed comfortably phone-readable.\n\n## Product limitations\n\nSee [product-bugs.md](product-bugs.md) for retained issues and frame links. The fixture/free header shows names rather than a session UUID; the paid-header case is not exercised. No cuts conceal product behavior. The theme picker replaces the conversation while open; populated contest content is visible before and after it, not behind it.\n'
s+="""
## Remaining issues by clip

| Clip | Still visible / not exercised |
|---|---|
| hero | Ellipsized result-menu descriptions. Free header shows names. |
| guided-start | No UUID header on the free route. Guided @peers rejection reproduced separately in product-bugs.md. |
| chain | Menu ellipses; serialized finding ledger in the PRD, visible while scrolling; raw report path during Nancy. |
| themes | Picker replaces the populated conversation; no half-repaint observed in the inspected named strips. |
| expert | Action strip wraps; restored menu descriptions truncate. |
| first-run | Picker/consent footer wrapping; brief launch-prompt flash; separate proven-first ordering not visible. |
| failure | Picker/consent footer wrapping after repair. |
| mcp | Actual report uses an internal UUID path; client copies it to a readable alias before reading it. |

Paid-header UUID behavior is not exercised. All 23 reviewer findings and their disposition are mapped in [reviewer-response.md](reviewer-response.md).
"""
(p/'index.md').write_text(s)
