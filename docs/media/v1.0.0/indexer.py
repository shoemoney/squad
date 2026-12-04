#!/usr/bin/python3
import json
from pathlib import Path
b=Path(__file__).resolve().parent; build=json.loads((b/'build.json').read_text())
desc={'start-menu':'Labelled start choices, selected Build a plan and guided mode choices.','setup':'Fresh HOME, automatic setup, masked key, key check, roster and explicit save.','hero':'Peer-voted blind tournament, contrasting entries, elimination, named champion and saved result.','chain':'Tournament, priced admission, Blow it up, Patch, Negative Nancy and saved PRD.','result-reader':'Saved Readback reader, sections, convergence table and scrolling.','member-failover':'Failed patch author, replacement member, completion and saved patch reader.','help':'Context help and global key reference.','themes':'Live theme previews in the same room.','sessions':'Session picker and reopening the earlier tournament room.','tool-server':'MCP initialization, tool discovery and actual roster response.','command-line':'Version, doctor diagnostics and available modes.','price-prompt':'Likely and maximum cost, an affordable run and a capped follow-up quote.'}
s=f'''# Release documentation recordings

Actual command-line release build from `{build['source_commit']}`; SHA-256 `{build['binary_sha256']}`. It reports **{build['binary_version']}**. This branch has not yet changed its version string to 1.0.0.

All recordings use the **synthetic offline fixture**, loopback only, disposable HOME/data and a non-provider placeholder key. No real provider calls. The existing fixture binary is reused without rebuilding: `{build['fixture_path']}`, SHA-256 `{build['fixture_sha256']}`. No product source was altered. The fixture executable is a prerequisite from [the offline fixture guide](../../offline-fixture.md). See [build identity](build.json). [Hero edit intervals](evidence/hero/edit.json) retain the raw capture hash and exact cut lengths.

Originals are 1312 px wide, DejaVu Sans Mono 26 px, with real-time playback. The hero omits two measured peer-vote waits, labelled on screen; all other clips are continuous. No speed changes. Startup/preparation before the shown feature is hidden; every retained excerpt plays at normal speed. GIFs use `gifsicle -O3 --lossy=80`, below 8,000,000 bytes; MP4s retained. Six full-size GIF frames are extracted per recording with ffmpeg and visually reviewed; their OCR, tape bytes, GIF bytes and MP4 metadata have zero matches for the provider key prefix.

Phone close-ups (`-close.gif`) are 648 × 396 px camera crops, tested at **324 px display width**. A whole 70–80-column screen would reduce text to about 6–7 px there, so all five use the permitted tighter-crop fallback: approximately 40 columns or less, with 13 px or larger important text at phone width. Full paragraphs, filenames that extend outside the crop, detailed risk explanations and all roster columns require the wide version. The crops preserve original footage and timing; hero cut labels are repeated in the close-up margin. No binary rebuild was needed. [Crop plan](close-plan.json). Re-derive with `python3 docs/media/v1.0.0/close.py hero setup chain price-prompt member-failover`, then run `finish.py` with their `-close` names and `phone-check.py` with their base names. Own source tapes are retained for each close-up; `capture.py NAME-close` captures fresh source and applies the crop. Re-anchor camera times in the plan if a fresh take changes timing. [Phone checks](close-verification.json).

Tools: VHS 0.10.0, ttyd 1.7.7, ffmpeg 8.0.1, gifsicle 1.96, Tesseract 5.5.0. No installations or system changes needed. Capture helpers reuse the beta pipeline; the PTY helper only maps unsupported VHS function keys and forwards original app bytes.

Build under the shared lock (one CLI build, no workspace tests):

```sh
flock /data/cache/targets/squad-dev3-cargo.lock env CARGO_TARGET_DIR=/data/cache/targets/squad-v100-media CARGO_BUILD_JOBS=6 cargo build --release -p squad-cli
```

Re-record from repo root using `python3 docs/media/v1.0.0/capture.py NAME`, then `python3 docs/media/v1.0.0/finish.py NAME`. Set `REC_TARGET` and `REC_FIXTURE` to equivalent local paths if needed. Portable source tapes live in `tapes/`; the capture helper resolves paths before VHS runs. Review the new full-size frames before publishing. Run `python3 docs/media/v1.0.0/verify.py` for [artifact checks](verification.json); the [cleanup receipt](cleanup.json) records removal of the owned build target.

| Recording | GIF bytes | MP4 bytes | Seconds | Alt text | Suits width | Evidence |
|---|---:|---:|---:|---|---|---|
'''
for p in sorted((b/'evidence').glob('*/measure.json')):
 m=json.loads(p.read_text());n=m['name']
 if m['visual_review']!='passed': continue
 stem=n.removesuffix('-close'); close=n.endswith('-close')
 mobile=b/'evidence'/f'{stem}-close'/'measure.json'
 available=mobile.exists() and json.loads(mobile.read_text())['visual_review']=='passed'
 width='Phone/narrow 324–799 px; cropped' if close else ('Full context ≥800 px; [phone close-up]('+n+'-close.gif)' if available else 'Full context ≥800 px')
 alt=('Phone crop: ' if close else '')+desc[stem].rstrip('.')
 s+=f"| [{n}]({n}.gif) · [MP4]({n}.mp4) | {m['gif_bytes']:,} | {m['mp4_bytes']:,} | {m['seconds']:.1f} | {alt} using a synthetic offline fixture. | {width} | [Six stills](evidence/{n}/contact.png), [checks](evidence/{n}/measure.json), [tape](tapes/{n}.tape) |\n"
if (b/'limitations.md').exists(): s+='\n'+(b/'limitations.md').read_text()
(b/'index.md').write_text(s)
