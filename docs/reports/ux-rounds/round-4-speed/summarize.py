"""Summarize retained samples without dropping failures or inclusive resize frames."""
import json, re, statistics
from pathlib import Path
root = Path(__file__).parent
result = {}
patterns = {
    'real_keys': r'real_500 key=(\w+) samples=100 p99_upper_bound_ms=([\d.]+) max_ms=([\d.]+)',
    'composed': r'(\d+x\d+): key_p99_ms=([\d.]+) frame_max_ms=([\d.]+)',
    'search': r'search query=(\w+) messages=500 p99_ms=([\d.]+) max_ms=([\d.]+)',
    'navigation': r'navigation viewport=(\d+x\d+) key=(\w+) p99_ms=([\d.]+) max_ms=([\d.]+)',
}
for path in root.glob('*.log'):
    values = {}
    text = path.read_text()
    for name, pattern in patterns.items():
        groups = {}
        for match in re.findall(pattern, text):
            key = '/'.join(match[:-2])
            groups.setdefault(key, [[], []])
            for i, n in enumerate(match[-2:]): groups[key][i].append(float(n))
        if groups:
            values[name] = {k: {'runs': len(v[0]), 'p99_median_ms': statistics.median(v[0]), 'max_median_ms': statistics.median(v[1]), 'worst_ms': max(v[1])} for k,v in groups.items()}
    for marker in ['first_frame_upper_bound_ms', 'resume_history_visible_upper_bound_ms']:
        samples = [float(n) for n in re.findall(marker+r'=([\d.]+)',text)]
        if samples: values[marker] = {'runs': len(samples), 'median_ms': statistics.median(samples), 'max_ms': max(samples)}
    startup_modes = {}
    for chunk in re.split(r'(?=mode=)',text):
        mode = re.match(r'mode=(\w+)',chunk)
        sample = re.search(r'first_frame_upper_bound_ms=([\d.]+)',chunk)
        if mode and sample: startup_modes.setdefault(mode[1], []).append(float(sample[1]))
    if startup_modes: values['startup_modes'] = {k: {'runs':len(v),'median_ms':statistics.median(v),'max_ms':max(v)} for k,v in startup_modes.items()}
    rss = [(int(t), int(k)) for t,k in re.findall(r'rss_elapsed_s=(\d+).*?VmRSS:\s+(\d+) kB',text)]
    ending = re.findall(r'elapsed=([\d.]+)s[^\n]*VmRSS:\s+(\d+) kB',text)
    if rss and ending:
        elapsed, kib = ending[-1]
        if float(elapsed) >= rss[-1][0]: rss.append((round(float(elapsed)),int(kib)))
    if rss:
        warm = [(t/60,k) for t,k in rss if t >= 300]
        slope = (statistics.covariance([t for t,k in warm],[k for t,k in warm]) / statistics.variance([t for t,k in warm])) if len(warm) > 1 else None
        values['rss'] = {'samples': len(rss), 'last_elapsed_s': rss[-1][0], 'first_kib': rss[0][1], 'last_kib': rss[-1][1], 'warm_slope_kib_per_minute': slope}
    if values: result[path.name] = values
print(json.dumps(result, indent=2))
