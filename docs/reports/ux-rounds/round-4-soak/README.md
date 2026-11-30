# Round 4 package F evidence

- `recovery/`: 80x24 tmux captures of the by-hand recovery checks against `fail-once-429`
  and `fail-once-500` (failed reply, `t`, double `t`, `t` on the replaced source, quit and
  `squad -r`, stop during a retry). `01`-`07` 429 run, `10`-`13` resume with the failure
  still open, `20`-`23` stop during a retry then resume.
- `run-3/`: the reported 30-minute optimized soak. `run-1-loaded/` and
  `run-2-app-vanished-at-525s/` are kept as evidence, see `docs/performance.md`.
- Each run: `environment.txt`, `events.log`, `latency.tsv`, `pidstat-*.txt`,
  `timeline.tsv`, `summary.json`, `screens/`.
