"""The probe cleanup must leave an identical executable in a sibling root alone."""
import pathlib
import subprocess
import sys
import tempfile
import time
from ux_probe_cleanup import reap

with tempfile.TemporaryDirectory(prefix='ux-cleanup-test-') as root:
    owned = pathlib.Path(root) / 'data'
    sibling = pathlib.Path(root) / 'data-sibling'
    children = [subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(60)',
                                 '--data-dir', str(path)]) for path in (owned, sibling)]
    try:
        time.sleep(.1)
        reap(sys.executable, owned)
        assert children[0].wait(timeout=2) < 0
        assert children[1].poll() is None, 'cleanup killed a different disposable root'
        print('PASS: owned probe reaped; identical executable in sibling root survived')
    finally:
        for child in children:
            if child.poll() is None: child.kill()
            child.wait()
