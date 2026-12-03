# Parallel TUI slice contract

Each worker edits only its own module and JSON mapping file. Do not edit
`tui_inventory.py`, `tui.py`, generated `features-tui.md`, or result artifacts.
The merger regenerates those after integration.

- A: `tui_slice_a.py`, `mappings/slice_a.json`; `tui-hint-` a–m.
- B: `tui_slice_b.py`, `mappings/slice_b.json`; `tui-hint-` n–z.
- C: `tui_slice_c.py`, `mappings/slice_c.json`; `tui-help-`, `tui-binding-`.
- D: `tui_slice_d.py`, `mappings/slice_d.json`; mode/result/recovery/overlay/palette/chain/state.

Mapping format:

```json
{"schema":1,"slice":"a","mappings":{"tui-hint-actions-help":"slice-a:actions"}}
```

The loader rejects unknown IDs, foreign ownership and duplicate ownership. Reviewed rows may reuse an explicitly registered journey from another slice.
Mappings override the base registry without editing its shared implementation.

Module format:

```python
def actions(r):
    # r is the existing review-kit harness.Run; real candidate, private PTY,
    # fixture, HOME, results and database. Assert effects; do not fabricate rows.
    r.launch()
    r.wait('wizard.start')
    r.send('F1', label='help')
    assert r.state()['help'] is not None

def register(add):
    add('actions', actions, fast=True)
```

`add(name, fn, scenario='happy', extra=None, setup=False, fast=False,
sizes=((80,24),(120,36)), defect=None)` registers a real executable journey.
The runner restores the terminal and closes owned resources after each case.
Choose a supported offline fixture scenario, and use only private fixture state.
A named `defect` turns assertion failures into XFAIL, still failing release checks.
Timeouts and harness errors remain FAIL. Never map unrelated rows to a passing
journey. Every mapping must name a registered journey.

Full slice cases run in independent sessions using `--workers` (default 6).
`--fast` includes only `fast=True` cases at 80x24. `--only slice-a:` selects one
slice diagnostically. Build serialization remains unchanged. A 24-minute launch
budget bounds the full release check; measure the complete merged run under 25
minutes. Module authors should avoid unbounded waits and hidden inner suites.

Run `python3 scripts/e2e/tui_inventory.py --write` locally to check mappings, but
do not commit generated shared files from a slice branch. The merger owns them.

Legacy worker modules are also supported: register(execute, kit_case, sizes) or
register(execute, binary, output, sizes). Their own cleanup wrappers are retained,
and their callbacks are scheduled in the same bounded pool. Legacy per-worker
`tui_slice_<letter>.json` maps are read with the same ownership checks. Explicit
`reference:` / `not-feature:` / `gap:` explanations remain GAP with a visible reason; they
are never promoted to passing evidence.
