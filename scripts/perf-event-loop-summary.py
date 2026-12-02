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
            title = "early-stream typing" if phase == "streaming" else phase
            print(f"| {title} {size} {label}, ms | {values[0]:.3f} | {values[1]:.3f} |")
for phase in ("resize", "resize-streaming"):
    for index, direction in enumerate(("80×24 → 140×42", "140×42 → 80×24")):
        for label, aggregate in (("median", statistics.median), ("worst", max)):
            values = [aggregate(r["ms"][index] for r in rows[(phase, None)]) for rows in (before, after)]
            title = "early-stream resize" if phase == "resize-streaming" else phase
            print(f"| {title} {direction} {label}, ms | {values[0]:.3f} | {values[1]:.3f} |")

if len(sys.argv) > 3:
    groups = collections.defaultdict(list)
    resizes = collections.defaultdict(list)
    build = None
    for line in open(sys.argv[3]):
        if not line.startswith("{"):
            continue
        row = json.loads(line)
        if row["phase"] == "streaming":
            assert row["visible_stream_required"] is True
            build = row["build"]
            assert build in ("before", "after")
            groups[build, row["size"]].append(row)
        elif row["phase"] == "resize-streaming":
            assert build in ("before", "after")
            resizes[build].append(row)
    print("\nVisible-stream paired control (five alternating pairs):\n")
    print("| Measure | Before | After |\n|---|---:|---:|")
    for size in ("80x24", "140x42"):
        assert all(len(groups[build, size]) == 5 for build in ("before", "after"))
        for label, key, aggregate in (("p50", "p50_ms", statistics.median), ("p99", "p99_ms", statistics.median), ("worst sample", "max_ms", max)):
            values = [aggregate(r[key] for r in groups[build, size]) for build in ("before", "after")]
            print(f"| Active stream {size} {label}, ms | {values[0]:.3f} | {values[1]:.3f} |")
    assert all(len(resizes[build]) == 5 for build in ("before", "after"))
    for index, direction in enumerate(("80×24 → 140×42", "140×42 → 80×24")):
        values = [max(r["ms"][index] for r in resizes[build]) for build in ("before", "after")]
        print(f"| Active stream resize {direction} worst, ms | {values[0]:.3f} | {values[1]:.3f} |")
