# Release documentation recordings

Actual command-line release build from `e97894622d3b7c52f4189d4a4d683333ac8d1da0`; SHA-256 `fdb166bc84e48e403ada99507226f08a82e416d501277d7a11d3a1010ba8a070`. It reports **squad 0.9.0-beta.1 (commit e97894622d3b7c52f4189d4a4d683333ac8d1da0; built 2026-12-04T00:12:35Z; target x86_64-unknown-linux-gnu)**. This branch has not yet changed its version string to 1.0.0.

All recordings use the **synthetic offline fixture**, loopback only, disposable HOME/data and a non-provider placeholder key. No real provider calls. The existing fixture binary is reused without rebuilding: `/data/cache/targets/rc09/debug/examples/mock_openrouter`, SHA-256 `1a4b571b8bd059dff89c07b0738a8274d22f7b88b03d1010cbda598780bdaa42`. No product source was altered. See [build identity](build.json).

1312 px wide, DejaVu Sans Mono 26 px, real-time playback. No time cuts or speed changes. Startup/preparation before the shown feature is hidden; every shown sequence is continuous. GIFs use `gifsicle -O3 --lossy=80`, below 8,000,000 bytes; MP4s retained. Six full-size GIF frames are extracted per recording with ffmpeg and visually reviewed; their OCR, tape bytes, GIF bytes and MP4 metadata have zero matches for the provider key prefix.

Tools: VHS 0.10.0, ttyd 1.7.7, ffmpeg 8.0.1, gifsicle 1.96, Tesseract 5.5.0. No installations or system changes needed. Capture helpers reuse the beta pipeline; the PTY helper only maps unsupported VHS function keys and forwards original app bytes.

Build under the shared lock (one CLI build, no workspace tests):

```sh
flock /data/cache/targets/squad-dev3-cargo.lock env CARGO_TARGET_DIR=/data/cache/targets/squad-v100-media CARGO_BUILD_JOBS=6 cargo build --release -p squad-cli
```

Re-record from repo root using `python3 docs/media/v1.0.0/capture.py NAME`, then `python3 docs/media/v1.0.0/finish.py NAME`. Set `REC_TARGET` and `REC_FIXTURE` to equivalent local paths if needed. Portable source tapes live in `tapes/`; the capture helper resolves paths before VHS runs. Review the new full-size frames before publishing.

| Recording | GIF bytes | MP4 bytes | Seconds | Alt text | Evidence |
|---|---:|---:|---:|---|---|
| [chain](chain.gif) · [MP4](chain.mp4) | 3,017,448 | 2,005,199 | 36.2 | Tournament, priced admission, Blow it up, Patch, Negative Nancy and saved PRD using a synthetic offline fixture. | [Six stills](evidence/chain/contact.png), [checks](evidence/chain/measure.json), [tape](tapes/chain.tape) |
| [help](help.gif) · [MP4](help.mp4) | 442,897 | 251,189 | 9.0 | Context help and global key reference using a synthetic offline fixture. | [Six stills](evidence/help/contact.png), [checks](evidence/help/measure.json), [tape](tapes/help.tape) |
| [hero](hero.gif) · [MP4](hero.mp4) | 1,527,187 | 1,280,450 | 62.2 | Blind tournament question, anonymous entries, elimination, named champion and saved result using a synthetic offline fixture. | [Six stills](evidence/hero/contact.png), [checks](evidence/hero/measure.json), [tape](tapes/hero.tape) |
| [member-failover](member-failover.gif) · [MP4](member-failover.mp4) | 775,384 | 593,220 | 26.0 | Failed patch author, replacement member, completion and saved patch reader using a synthetic offline fixture. | [Six stills](evidence/member-failover/contact.png), [checks](evidence/member-failover/measure.json), [tape](tapes/member-failover.tape) |
| [price-prompt](price-prompt.gif) · [MP4](price-prompt.mp4) | 943,909 | 677,091 | 14.8 | Likely and maximum cost, an affordable run and a capped follow-up quote using a synthetic offline fixture. | [Six stills](evidence/price-prompt/contact.png), [checks](evidence/price-prompt/measure.json), [tape](tapes/price-prompt.tape) |
| [sessions](sessions.gif) · [MP4](sessions.mp4) | 239,638 | 183,040 | 9.0 | Session picker and reopening the earlier tournament room using a synthetic offline fixture. | [Six stills](evidence/sessions/contact.png), [checks](evidence/sessions/measure.json), [tape](tapes/sessions.tape) |
| [setup](setup.gif) · [MP4](setup.mp4) | 932,247 | 675,864 | 18.4 | Fresh HOME, automatic setup, masked key, key check, roster and explicit save using a synthetic offline fixture. | [Six stills](evidence/setup/contact.png), [checks](evidence/setup/measure.json), [tape](tapes/setup.tape) |
| [start-menu](start-menu.gif) · [MP4](start-menu.mp4) | 262,034 | 137,796 | 6.4 | Labelled start choices, selected Build a plan and guided mode choices using a synthetic offline fixture. | [Six stills](evidence/start-menu/contact.png), [checks](evidence/start-menu/measure.json), [tape](tapes/start-menu.tape) |
| [themes](themes.gif) · [MP4](themes.mp4) | 619,729 | 334,344 | 12.0 | Live theme previews in the same room using a synthetic offline fixture. | [Six stills](evidence/themes/contact.png), [checks](evidence/themes/measure.json), [tape](tapes/themes.tape) |
