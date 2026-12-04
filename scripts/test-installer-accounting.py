#!/usr/bin/env python3
"""Negative control for required offline installer fixture coverage; no builds/network."""
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
BASH = shutil.which('bash')
if not BASH:
    raise SystemExit('NOT_RUN accounting/no-dash: required host tool missing: bash')

# Exercise the same embedded suite as the shell entrypoint, without rerunning
# its separate recovery-server suite. Use a real PATH without dash rather than
# mocking the fixture function or changing its expected result.
source = (ROOT / 'scripts/test-installer-unit.sh').read_text()
suite = source.split("<<'PY'\n", 1)[1].rsplit('\nPY', 1)[0]
with tempfile.TemporaryDirectory(prefix='squad-accounting-no-dash-') as directory:
    command_path = Path(directory)
    for tool in ('uname', 'mkdir', 'mktemp', 'rm', 'cp', 'mv', 'chmod', 'tar',
                 'xz', 'sha256sum', 'shasum', 'readlink', 'dirname', 'grep', 'bash'):
        real = shutil.which(tool)
        if real:
            (command_path / tool).symlink_to(real)
    env = dict(os.environ, PATH=str(command_path))
    result = subprocess.run([sys.executable, '-', str(ROOT), BASH], input=suite,
                            env=env, text=True, capture_output=True, timeout=120)

output = result.stdout + result.stderr
expected = ('F6/bash-guard', 'F6/exact-quoted-retry',
            'retry/wrapped-token-log-zero-matches')
try:
    assert result.returncode == 1, 'missing dash must return the coverage-failure status, got ' + str(result.returncode)
    for name in expected:
        assert re.search(r'^NOT_RUN ' + re.escape(name) +
                         r': required host tool missing from PATH: dash$', output, re.M), name + ' was not explicitly NOT_RUN'
        assert not re.search(r'^PASS ' + re.escape(name) + r'$', output, re.M), name + ' silently passed'
    summary = re.search(r'Offline installer contracts: (\d+) passed, (\d+) failed, (\d+) skipped', output)
    assert summary, 'missing complete accounting summary'
    passed, failed, skipped = map(int, summary.groups())
    assert passed > 0 and failed == 0 and skipped == len(expected), 'unexpected accounting: ' + summary.group()
    assert 'Required coverage incomplete:' in output, 'missing remedy for incomplete coverage'
except AssertionError as error:
    print(output, end='')
    raise SystemExit('FAIL accounting/no-dash: ' + str(error))
print('PASS accounting/no-dash: three required cases NOT_RUN, zero false passes, summary counts skips, suite exits nonzero')
