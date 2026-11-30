import json, pathlib
root = pathlib.Path(__file__).parent
s = json.loads((root/'summary.json').read_text())
maximum = 40
rows=[]
for size in ['140x42','80x24']:
    for phase in ['before','after']:
        value=s[phase][size]['quiet_paired_typing_p99_ms']['median']
        color='--chart-1' if phase=='before' else '--chart-2'
        rows.append(f'<div class="row"><span>{size} {phase}</span><div class="track"><i class="limit"></i><i class="bar" style="width:{value/maximum*100}%;background:var({color})"></i></div><span>{value:.3f} ms</span></div>')
html='''<!doctype html><meta charset="utf-8"><style>
body{font-family:var(--font-sans);color:var(--foreground)}
.row{display:grid;grid-template-columns:106px minmax(0,1fr) 76px;gap:8px;align-items:center;font-size:12px;margin:14px 0}
.track{position:relative;height:22px}.bar{position:absolute;height:18px;top:2px;border-radius:3px}.limit{position:absolute;height:26px;top:-2px;left:20%;border-left:2px dashed var(--warning);z-index:2}
p{font-size:12px;color:var(--muted-foreground);line-height:1.5;margin:12px 0}
</style><p>Typing input-to-paint · alternating before/after, quieter control</p>'''+''.join(rows)+'''<p>Dashed marker: 8 ms. Same scale, 0–40 ms.<br>Median of five per-run p99s; 100 keys per run. Tmux upper bounds on shared dev2. Control began with no Cargo/compiler and load below 6. Loaded controls and unmet resize/idle targets are retained in the report.</p>'''
(root/'typing.html').write_text(html)
