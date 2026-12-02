"""Generate a self-contained measurement chart from the retained five-run logs."""
import collections
import json
import pathlib
import statistics

root = pathlib.Path(__file__).resolve().parent


def read(name):
    groups = collections.defaultdict(list)
    for line in (root / name).read_text().splitlines():
        if line.startswith("{"):
            value = json.loads(line)
            groups[value["phase"], value.get("size")].append(value)
    assert all(len(values) == 5 for values in groups.values())
    return groups


before, after = read("baseline.log"), read("after.log")
rows = []
for title, phase, size, metric, unit in [
    ("Idle frames", "idle", None, "fps", "/s"),
    ("Idle CPU", "idle", None, "cpu_percent", "%"),
    ("Idle terminal output", "idle", None, "bytes_per_second", " B/s"),
    ("Streaming frames", "streaming-output", None, "fps", "/s"),
    ("Streaming CPU", "streaming-output", None, "cpu_percent", "%"),
    ("Typing p99 · 80×24", "typing", "80x24", "p99_ms", " ms"),
    ("Typing p99 · 140×42", "typing", "140x42", "p99_ms", " ms"),
]:
    values = [statistics.median(r[metric] for r in data[phase, size]) for data in (before, after)]
    scale = max(*values, .001)
    bars = "".join(
        f'<div class="series"><span>{label}</span><div class="track"><div class="bar {style}" '
        f'style="width:{value / scale * 100:.3f}%"></div></div><b>{value:.3f}{unit}</b></div>'
        for label, style, value in zip(("Before", "After"), ("before", "after"), values)
    )
    rows.append(f'<section><h2>{title}</h2>{bars}</section>')

html = '''<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width">
<title>Event-loop measurements</title><style>
*{box-sizing:border-box}body{margin:0;padding:24px;background:#f4f6f8;color:#18222b;font:15px system-ui,sans-serif}
main{max-width:900px;margin:auto;padding:28px;background:white;border-radius:14px}h1{font-size:26px;margin:0 0 8px}
p{line-height:1.5;color:#536273;margin:8px 0 20px}section{border-top:1px solid #e7ecf0;padding:12px 0}
h2{font-size:15px;margin:0 0 8px}.series{display:flex;align-items:center;gap:12px;margin:5px 0;font-size:13px}
.series span{width:42px;color:#637080}.track{height:12px;flex:1;background:#f1f4f6;border-radius:4px;overflow:hidden}
.bar{height:100%;border-radius:4px}.before{background:#91a2b4}.after{background:#18846e}b{width:105px;text-align:right;font-variant-numeric:tabular-nums}
.limit{background:#fff0dd;color:#7f430d;padding:14px 16px;border-radius:8px;margin:18px 0 0}.foot{font-size:12px;margin-bottom:0}
</style><main><h1>Event-loop measurements · hueb</h1><p>Five release runs. CPU is percent of one core; idle windows last 60 seconds.<br>
Bars show per-run medians; p99 rows show the median of five per-run p99s.</p>'''
html += "".join(rows)
html += '''<p class="limit"><strong>Overall status: unverified.</strong> The 10,000-card resize still takes
526 ms at 140×42 and 515 ms at 80×24. The 33 ms target needs transcript reflow work.</p>
<p class="foot">Offline fixture only · full effects · direct PTY software paint · no snapshot updates</p></main></html>'''
(root / "measurement-chart.html").write_text(html)
