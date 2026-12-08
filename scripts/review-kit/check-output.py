#!/usr/bin/env python3
"""Check cast clock alignment, monotonic event times and frame completeness."""
import json
from pathlib import Path
import sys

for name in sys.argv[1:]:
    root=Path(name)
    events=[json.loads(line) for line in (root/'events.jsonl').read_text().splitlines()]
    cast=[json.loads(line) for line in (root/'session.cast').read_text().splitlines()]
    assert cast[0]['version']==2 and len(cast)>1
    times=[e['t'] for e in events]
    assert times==sorted(times)
    ct=[e[0] for e in cast[1:]]
    assert ct==sorted(ct) and ct[0]>=0
    assert str(events[0]['origin_seconds']) in cast[0]['title']
    steps=[e for e in events if e['type']=='step']
    for e in steps:
        for suffix in ('.png','.txt','.ansi'):
            assert (root/(e['frame']+suffix)).stat().st_size>0
        assert ct[0] <= e['capture_t'] <= ct[-1]+1, (root,e['frame'],'outside cast')
    print(f'{root.name}: {len(steps)} frames, {len(ct)} cast output events, shared monotonic clock: PASS')
