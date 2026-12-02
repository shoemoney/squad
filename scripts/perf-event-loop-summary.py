"""Print before/after medians, retaining worst observed resize and typing tails."""
import collections
import json
import statistics
import sys


def read(path):
    rows = collections.defaultdict(list)
    for line in open(path):
        if line.startswith("{"):
            row = json.loads(line)
            rows[(row["phase"], row.get("size"))].append(row)
    for key, values in rows.items():
        if len(values) != 5:
            raise RuntimeError(f"{path}: expected five {key} measurements, found {len(values)}")
    for phase in ("idle", "resize", "resize-streaming", "streaming-output"):
        if (phase, None) not in rows:
            raise RuntimeError(f"{path}: missing {phase}")
    for phase in ("typing", "streaming"):
        for size in ("80x24", "140x42"):
            if (phase, size) not in rows:
                raise RuntimeError(f"{path}: missing {phase} {size}")
    return rows


before, after = map(read, sys.argv[1:3])
print("| Measure (five runs) | Before | After |")
print("|---|---:|---:|")
for phase in ("idle", "streaming-output"):
    for label, key in (("frames/s", "fps"), ("CPU % of one core", "cpu_percent"), ("terminal bytes/s", "bytes_per_second")):
        values = [statistics.median(r[key] for r in rows[(phase, None)]) for rows in (before, after)]
        print(f"| {phase} {label}, median | {values[0]:.3f} | {values[1]:.3f} |")
for phase in ("typing", "streaming"):
    for size in ("80x24", "140x42"):
        for label, key, aggregate in (("p50", "p50_ms", statistics.median), ("p99", "p99_ms", statistics.median), ("worst sample", "max_ms", max)):
            values = [aggregate(r[key] for r in rows[(phase, size)]) for rows in (before, after)]
            print(f"| {phase} {size} {label}, ms | {values[0]:.3f} | {values[1]:.3f} |")
for phase in ("resize", "resize-streaming"):
    for index, direction in enumerate(("80×24 → 140×42", "140×42 → 80×24")):
        for label, aggregate in (("median", statistics.median), ("worst", max)):
            values = [aggregate(r["ms"][index] for r in rows[(phase, None)]) for rows in (before, after)]
            print(f"| {phase} {direction} {label}, ms | {values[0]:.3f} | {values[1]:.3f} |")
