"""Report medians of per-run percentiles, plus worst observed frame tails."""
import json, pathlib, re, statistics
root = pathlib.Path(__file__).parent
result = {}
for phase in ['before', 'after']:
    result[phase] = {}
    for size in ['140x42', '80x24']:
        measures = {}
        for kind in ['keys', 'typing', 'start', 'resume', 'composed', 'component']:
            path = root / f'{phase}-{kind}-{size}.log'
            confirmed = root / f'confirmed-{phase}-{kind}-{size}.log'
            if confirmed.exists(): path = confirmed
            if kind == 'component': path = root / f'{phase}-component.log'
            if not path.exists(): continue
            grouped = {}
            mode = None
            for line in path.read_text().splitlines():
                if line.startswith('mode='): mode = line.split()[0].split('=')[1]
                if kind == 'component' and 'viewport=' in line and f'viewport={size}' not in line: continue
                prefix = re.search(r'key=(\w+)', line)
                query = re.search(r'query=(\w+)', line)
                prefix = prefix[1] if prefix else (query[1] if query else (mode or kind))
                for key, value in re.findall(r'(\w+(?:_ms|_pct))=([\d.]+)', line):
                    grouped.setdefault(f'{prefix}/{key}', []).append(float(value))
            for key, values in grouped.items():
                measures[f'{kind}/{key}'] = dict(n=len(values), median=round(statistics.median(values), 3), worst=max(values))
        for label, prefix in [('paired_typing_p99_ms', ''), ('quiet_paired_typing_p99_ms', 'quiet-')]:
            paired = root / f'{prefix}paired-typing-{size}.log'
            if paired.exists():
                active = None
                values = []
                for line in paired.read_text().splitlines():
                    if line.startswith('phase='): active = line.split('=')[1]
                    match = re.search(r'typing samples=100 p99_upper_bound_ms=([\d.]+)', line)
                    if active == phase and match: values.append(float(match[1]))
                if values:
                    measures[label] = dict(n=len(values), median=round(statistics.median(values),3), worst=max(values))
        for kind in ['start', 'resume']:
            path = root / f'quiet-{phase}-{kind}-{size}.log'
            if not path.exists(): continue
            grouped = {}; mode = None
            for line in path.read_text().splitlines():
                if line.startswith('mode='): mode = line.split()[0].split('=')[1]
                for key, value in re.findall(r'(\w+_ms)=([\d.]+)', line):
                    grouped.setdefault(f'quiet_{kind}/{mode}/{key}', []).append(float(value))
            for key, values in grouped.items():
                measures[key] = dict(n=len(values), median=round(statistics.median(values),3), worst=max(values))
        idle = root / f'{phase}-idle-{size}.log'
        settled = root / f'settled-{phase}-idle-{size}.log'
        if settled.exists(): idle = settled
        if idle.exists():
            for line in idle.read_text().splitlines():
                if line.startswith('Average:'): measures['idle_cpu_pct'] = float(line.split()[-3])
                if line.startswith('idle_terminal_bytes='): measures['idle_terminal_bytes'] = int(line.split('=')[1])
        result[phase][size] = measures
(root/'summary.json').write_text(json.dumps(result, indent=2)+'\n')
print(json.dumps(result, indent=2))
