#!/usr/bin/env python3
"""Give each test midnight-adjacent time with one offset shared by its children."""
import datetime
import os
from pathlib import Path
import sys
import time

target = datetime.datetime(2026, 12, 3, 23, 59, 59, tzinfo=datetime.timezone.utc).timestamp()
env = dict(os.environ)
faketime = Path.home() / 'squad-targets/flakes-tools/usr/lib/x86_64-linux-gnu/faketime/libfaketimeMT.so.1'
env['LD_PRELOAD'] = ':'.join(filter(None, [env.get('LD_PRELOAD'), str(faketime)]))
env.update(FAKETIME=f'{target-time.time():+.6f}s', FAKETIME_DONT_FAKE_MONOTONIC='1',
           FAKETIME_NO_CACHE='1', NO_FAKE_STAT='1', FAKETIME_SKIP_CMDS='cargo,rustc,rustdoc',
           SQUAD_FLAKE_HUNT='1', TZ='UTC')
wrappers = Path.home() / 'squad-targets/flakes-tools/real-clock-build-tools'
env['PATH'] = str(wrappers) + os.pathsep + env.get('PATH', '/usr/bin:/bin')
for name in ('cargo', 'rustc', 'rustdoc'):
    env[name.upper()] = str(Path.home() / 'squad-targets/flakes-tools/real-clock-build-tools' / name)
env.pop('FAKETIME_SHARED', None)
env.pop('FAKETIME_FLSHM', None)
env.pop('FAKETIME_FMT', None)
env.pop('FAKETIME_ONLY_CMDS', None)
os.execvpe(sys.argv[1], sys.argv[1:], env)
