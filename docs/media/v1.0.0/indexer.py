#!/usr/bin/python3
import json
from pathlib import Path
b=Path(__file__).resolve().parent; build=json.loads((b/'build.json').read_text())
desc={'start-menu':'Labelled start choices, selected Build a plan and guided mode choices.','setup':'Fresh HOME, automatic setup, masked key, key check, roster and explicit save.','hero':'Peer-voted blind tournament, contrasting entries, elimination, named champion and saved result.','chain':'Tournament, priced admission, Blow it up, Patch, Negative Nancy and saved PRD.','result-reader':'Saved Readback reader, sections, convergence table and scrolling.','member-failover':'Failed patch author, replacement member, completion and saved patch reader.','help':'Context help and global key reference.','themes':'Live theme previews in the same room.','sessions':'Session picker and reopening the earlier tournament room.','tool-server':'MCP initialization, tool discovery and actual roster response.','command-line':'Version, doctor diagnostics and available modes.','price-prompt':'Likely and maximum cost, an affordable run and a capped follow-up quote.'}
s=f'''# Release documentation recordings

Actual command-line release build from `{build['source_commit']}`; SHA-256 `{build['binary_sha256']}`. It reports **{build['binary_version']}**. This branch has not yet changed its version string to 1.0.0.

All recordings use the **synthetic offline fixture**, loopback only, disposable HOME/data and a non-provider placeholder key. No real provider calls. The existing fixture binary is reused without rebuilding: `{build['fixture_path']}`, SHA-256 `{build['fixture_sha256']}`. No product source was altered. The fixture executable is a prerequisite from [the offline fixture guide](../../offline-fixture.md). See [build identity](build.json). [Hero edit intervals](evidence/hero/edit.json) retain the raw capture hash and exact cut lengths.

1312 px wide, DejaVu Sans Mono 26 px, real-time playback. The hero omits two measured peer-vote waits, labelled on screen; all other clips are continuous. No speed changes. Startup/preparation before the shown feature is hidden; every retained excerpt plays at normal speed. GIFs use `gifsicle -O3 --lossy=80`, below 8,000,000 bytes; MP4s retained. Six full-size GIF frames are extracted per recording with ffmpeg and visually reviewed; their OCR, tape bytes, GIF bytes and MP4 metadata have zero matches for the provider key prefix.

Tools: VHS 0.10.0, ttyd 1.7.7, ffmpeg 8.0.1, gifsicle 1.96, Tesseract 5.5.0. No installations or system changes needed. Capture helpers reuse the beta pipeline; the PTY helper only maps unsupported VHS function keys and forwards original app bytes.

Build under the shared lock (one CLI build, no workspace tests):

```sh
flock /data/cache/targets/squad-dev3-cargo.lock env CARGO_TARGET_DIR=/data/cache/targets/squad-v100-media CARGO_BUILD_JOBS=6 cargo build --release -p squad-cli
```

Re-record from repo root using `python3 docs/media/v1.0.0/capture.py NAME`, then `python3 docs/media/v1.0.0/finish.py NAME`. Set `REC_TARGET` and `REC_FIXTURE` to equivalent local paths if needed. Portable source tapes live in `tapes/`; the capture helper resolves paths before VHS runs. Review the new full-size frames before publishing. Run `python3 docs/media/v1.0.0/verify.py` for [artifact checks](verification.json); the [cleanup receipt](cleanup.json) records removal of the owned build target.

| Recording | GIF bytes | MP4 bytes | Seconds | Alt text | Evidence |
|---|---:|---:|---:|---|---|
'''
for p in sorted((b/'evidence').glob('*/measure.json')):
 m=json.loads(p.read_text());n=m['name']
 if m['visual_review']!='passed': continue
 s+=f"| [{n}]({n}.gif) · [MP4]({n}.mp4) | {m['gif_bytes']:,} | {m['mp4_bytes']:,} | {m['seconds']:.1f} | {desc[n].rstrip('.')} using a synthetic offline fixture. | [Six stills](evidence/{n}/contact.png), [checks](evidence/{n}/measure.json), [tape](tapes/{n}.tape) |\n"
if (b/'limitations.md').exists(): s+='\n'+(b/'limitations.md').read_text()
(b/'index.md').write_text(s)
