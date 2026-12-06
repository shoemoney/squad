# Squad 1.0.0 recordings

`setup.gif`, `approval.png`, `help.png` and `saved.png`: recorded 2026-12-05 on the release build from `origin/release/v1.0.0` at `42090a35ca0ecceca9bcea2411b438f7b9486bcd`.
`squad --version` reports `squad 1.0.0 (commit 42090a35c…; built 2026-12-05T23:33:05Z; x86_64-unknown-linux-gnu)`.
Binary SHA-256: `a3d53408a22976d746e44dc6b369fa2b0da3ff70449c69b1e68623f5b0e99072`.

`hero.gif`, `headless.gif` and `doctor.png`: re-recorded 2026-12-06 on the release candidate build from `origin/integration/v1.0.0-rc3` at `51ae4deff99e41fa5ab63c54191488841bd443cc`.
`squad --version` reports `squad 1.0.0 (commit 51ae4deff99e41fa5ab63c54191488841bd443cc; built 2026-12-06T03:33:56Z; target x86_64-unknown-linux-gnu)`.
Binary SHA-256: `252119331c26cb338ea69023f9f987eaa0d0c165a61844e76b22de4d41cc7049`.

These are real terminal captures (VHS + ttyd) of the real binary at 120x36 cells, dark theme, 1386x826 px source.
Nothing is synthetic. LIVE means real OpenRouter requests to FREE models only ($0 spend). The key was loaded off screen from
an env file (mode 600, outside the repo) and never typed or printed; recordings show only masked dots.
`SQUAD_DAILY_MAX_USD=0.50` was set as a safety net for every recording except `setup.gif` (see its note).

| File | Shows | Mode | Length / size |
|---|---|---|---|
| [hero.gif](hero.gif) · [tape](hero.tape) | Free `$tournament Design a job queue that survives a crash` with three free models (lightning, particle, super): preflight at $0, blind entries streaming, peer ballots, round 2 ballots, champion and a clean end screen ("The champion's final answer is recorded below."). Recorded 2026-12-06 at `51ae4deff`. | LIVE | 57.3 s, 2.1 MB. Cuts: **TIME CUT - 168 s**, **98 s**, **17 s** (measured, burned on screen) |
| [setup.gif](setup.gif) · [tape](setup.tape) | Guided `squad setup`: masked key (pre-saved), free scan of the free models, model picker, Save and open. | LIVE (free catalog + one-word free replies) | 45.0 s, 0.7 MB. Cuts: **20 s**, **26 s** |
| [approval.png](approval.png) · [tape](approval.tape) | Paid Preflight: full ceiling $0.497714, 11 calls, session limit, "requires explicit approval". Declined with `n`; $0. Cheap paid roster, startup pings off. | LIVE app, no model request sent | still |
| [headless.gif](headless.gif) · [tape](headless.tape) | `squad run plan '<brief>' --json` on a paid roster: `echo "exit $?"` prints `exit 8`, and a typed `jq -r '.error.code // empty' out.json` prints `COST_EXCEEDED_APPROVAL` (quote only, no work started); then `--yes --max-usd 0.01` with no `--start-over`: `exit 6`, `DAILY_MAX_REACHED`. Recorded 2026-12-06 at `51ae4deff`. | LIVE binary, $0, zero model requests | 32 s, 0.2 MB, no cuts |
| [doctor.png](doctor.png) · [tape](doctor.tape) | `squad doctor` with a key configured, filtered by a typed `grep -E` to the per-check lines (Configuration, Prompt pack, Credential presence, Data directory, Terminal capabilities, Database version, ... Overall: PASS), cropped to those lines. Recorded 2026-12-06 at `51ae4deff`. | offline | still |
| [help.png](help.png) · [tape](docs.tape) | In-app help (the F1 screen, opened with `/help`; VHS cannot send F1). | offline | still |
| [saved.png](saved.png) · [tape](saved.tape) | The saved result document in the reader (`squad -r`, then `v`), from the hero run. | LIVE (free run) | still |

## Notes

- `hero.gif`: the free models answer in real time; only waits were cut and each cut is labelled with its measured length. Nothing is sped up.
- `headless.gif` (2026-12-06): no `--start-over` (the replay bug is fixed in rc3) and no hidden shell helper; the error code is read with a visible `jq` one-liner. `SQUAD_CONFIRM_USD=0.25` and a cheap three-model paid roster (`SQUAD_MODEL_*`, set off screen) make the quote need approval. `SQUAD_PING=off` is also set off screen.
- `setup.gif`: free models are rate limited at times, so the roster the scan offers varies per take (this take ticked super, nano and flint). The default session limit ($150) is kept so the free-scan screen is the natural one; only the free scan is chosen, no paid call is possible.
- `saved.png`: still the 2026-12-05 capture. A 2026-12-06 re-record on the rc3 build still showed literal `\n` and `\u0060` escapes in the reader's "Champion's final answer" source excerpt (the garbled "recorded source text" line is fixed), so the old file was kept. Real product behaviour, not an edit.
- `doctor.png`: the doctor output also lists SQUAD_* defaults; the typed `grep -E` keeps only the check lines. The sandbox path `/tmp/sq-demo-doc` appears; no personal path.
- The doctor and help screens print the sandbox path `/tmp/sq-demo-ui/...`; no personal path appears anywhere.

## Re-record

Needs `vhs`, `ttyd`, `ffmpeg`, `gifsicle` and `jq`. Put `OPENROUTER_API_KEY=...` in `~/.config/squad-media-rec.env` (mode 600), build `target/release/squad`, then from the repo root:

```
vhs docs/media/v1.0.0/setup.tape      # raw: docs/media/v1.0.0/.raw/setup.mp4 (git-ignored)
vhs docs/media/v1.0.0/hero.tape       # real time, several minutes; saved.tape reuses its sandbox
vhs docs/media/v1.0.0/saved.tape
vhs docs/media/v1.0.0/approval.tape
vhs docs/media/v1.0.0/headless.tape
vhs docs/media/v1.0.0/doctor.tape     # doctor.png (own sandbox, key copied by rec-shell.sh)
vhs docs/media/v1.0.0/docs.tape       # doctor.png and help.png; needs the free .env copied to /tmp/sq-demo-ui/home/.config/squad/
python3 docs/media/v1.0.0/post.py docs/media/v1.0.0/.raw/hero.mp4 docs/media/v1.0.0/hero.gif --cut 26:106 --cut 116:140 --cut 144:228 --hold 1.2
python3 docs/media/v1.0.0/post.py docs/media/v1.0.0/.raw/setup.mp4 docs/media/v1.0.0/setup.gif --cut 14:34 --cut 46:72 --trim-end 2
python3 docs/media/v1.0.0/post.py docs/media/v1.0.0/.raw/headless.mp4 docs/media/v1.0.0/headless.gif
```

Cut windows used 2026-12-06 for hero.gif: `--cut 22:190 --cut 204:302 --cut 312:329 --hold 1.2`. Needs DejaVu Sans Mono installed (without it the terminal renders at 77 columns and the app refuses to start). Cut windows depend on how fast the free models answer; re-pick them from the raw capture. `rec-shell.sh` builds the sandbox (`/tmp/sq-demo*`) and hides the key path behind a `squad` shell function. `post.py` cuts waits and burns the measured `TIME CUT - N s` label.

## Verification

Frames of every GIF and all stills were viewed. No blank pane, error screen, key or personal path appears. `grep` for the key value, its tail and the OpenRouter key prefix over the tapes, scripts, GIFs, PNGs, raw captures and logs: 0 matches.
