#!/usr/bin/env python3
"""tmux pipe-pane -> asciinema v2. Shared CLOCK_MONOTONIC origin, UTF-8 safe."""
import codecs
import json
from pathlib import Path
import os
import sys
import time

path, origin, width, height, ready = sys.argv[1:]
started = time.monotonic()-float(origin)
decoder = codecs.getincrementaldecoder('utf-8')('replace')
with open(path, 'w') as cast:
    cast.write(json.dumps({'version': 2, 'width': int(width), 'height': int(height),
                           'timestamp': int(time.time()), 'env': {'TERM': 'xterm-256color'},
                           'title': 'Squad offline review; CLOCK_MONOTONIC origin '+origin})+'\n')
    cast.flush()
    Path(ready).touch()
    while True:
        data = os.read(0, 65536)
        if not data:
            break
        text = decoder.decode(data)
        if text:
            cast.write(json.dumps([time.monotonic()-float(origin), 'o', text])+'\n')
            cast.flush()

# A quiet terminal can remain visible long after its last output byte. Record
# the pipe's actual EOF, without inventing terminal bytes or extending the cast.
path = Path(path)
path.with_suffix('.clock.json').write_text(json.dumps({
    'origin_seconds': float(origin),
    'started_t': started,
    'ended_t': time.monotonic()-float(origin),
    'end': 'native tmux pipe EOF',
}, indent=2)+'\n')
