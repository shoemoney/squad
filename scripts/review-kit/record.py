#!/usr/bin/env python3
"""tmux pipe-pane -> asciinema v2. Shared CLOCK_MONOTONIC origin, UTF-8 safe."""
import codecs
import json
from pathlib import Path
import os
import sys
import time

path, origin, width, height, ready = sys.argv[1:]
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
