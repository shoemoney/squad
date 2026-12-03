#!/usr/bin/python3
"""Run compiler helpers without clock or filesystem interposition."""
import json
import os
from pathlib import Path
import sys

name = Path(sys.argv[0]).name
if name == 'build-tool.py':
    name = sys.argv.pop(1)
    tools = Path.home() / 'squad-targets/flakes-tools'
else:
    tools = Path(sys.argv[0]).absolute().parent.parent
command = json.loads((tools / 'real-build-tools.json').read_text())[name]
env = dict(os.environ)
for key in list(env):
    if key.startswith('FAKETIME') or key in ('LD_PRELOAD', 'NO_FAKE_STAT', 'SQUAD_SLOW_TMP'):
        env.pop(key)
os.execvpe(command, [command, *sys.argv[1:]], env)
