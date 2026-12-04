#!/usr/bin/env python3
"""Verify completed stress rounds from stdin and save reset-safe receipts."""
import json
from pathlib import Path
import re
import sys

root = Path(__file__).resolve().parent
log = sys.stdin.read()
expected = {
    row["test"]
    for row in json.loads((root / "guided-first-pass.json").read_text())["results"]
}
assert len(expected) == 18
rows = re.findall(
    r"PASS \[\s*([0-9.]+)s\] \[(\d+)/9\].*squad-cli::pty (guided_pty::\S+)", log
)
complete = [
    int(n)
    for n in re.findall(
        r"Stress test \[\s*[0-9.]+s\] iteration (\d+)/9: 18 tests run: 18 passed", log
    )
]
assert complete == list(range(1, len(complete) + 1)) and complete
if "--final" in sys.argv:
    assert len(complete) == 9
rounds = []
for n in complete:
    values = [
        {"test": name, "seconds": float(seconds)}
        for seconds, iteration, name in rows
        if int(iteration) == n
    ]
    assert len(values) == 18 and {row["test"] for row in values} == expected
    rounds.append({"iteration": n, "passed": 18, "results": values})
(root / "guided-stress-checkpoints.json").write_text(
    json.dumps(
        {
            "source": "af3d68618",
            "complete_iterations": len(complete),
            "total_runs_per_test_including_cli": 1 + len(complete),
            "rounds": rounds,
        },
        indent=2,
    )
    + "\n"
)
path = root / "checkpoint.json"
checkpoint = json.loads(path.read_text())
checkpoint["guided_pty"].update(
    {
        "completed_runs_per_journey": 1 + len(complete),
        "remaining_repetitions": 9 - len(complete),
        "status": "passed" if len(complete) == 9 else "completed rounds pass; continuing serially",
    }
)
path.write_text(json.dumps(checkpoint, indent=2) + "\n")
print("Verified completed runs per guided test:", 1 + len(complete))
