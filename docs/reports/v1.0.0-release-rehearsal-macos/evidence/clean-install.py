#!/usr/bin/env python3
"""Native smoke journeys only; full acceptance is a separate verifier run."""
import contextlib
import json
import os
from pathlib import Path
import shutil
import sys
sys.path.insert(0, str(Path.cwd() / 'scripts/release'))
import verify_release as v
root = Path.cwd()
evidence = root / 'docs/reports/v1.0.0-release-rehearsal-macos/evidence'
source = os.environ['CANDIDATE_SOURCE']
for method in ('installer', 'archive'):
    report = evidence / ('clean-' + method)
    report.mkdir()
    args = v.arguments(['v1.0.0', '--method', method, '--source-ref', source,
                        '--artifacts-dir', str(root / 'target/distrib')])
    c = v.Verification(args, report)
    c.data['release_tag_commit'] = source
    before = list(c.home.iterdir())
    try:
        c.install()
        c.smoke()
        rc = c.run([c.bin, '--env-file', '/dev/null', '--no-ping', '--no-catalog-update', 'modes'], 'offline-modes.log')
        c.check('offline-modes', 'PASS' if rc == 0 else 'FAIL', f'exit {rc}; no key, no provider')
    finally:
        c.uninstall()
        c.data['home_before'] = [str(p.relative_to(c.home)) for p in before]
        c.data['home_after_uninstall'] = sorted(str(p.relative_to(c.home)) for p in c.home.rglob('*'))
        c.data['home_files_after_uninstall'] = sorted(str(p.relative_to(c.home)) for p in c.home.rglob('*') if p.is_file() or p.is_symlink())
        if c.artifact_server:
            c.artifact_server.shutdown(); c.artifact_server.server_close()
        shutil.rmtree(c.work)
        with contextlib.suppress(OSError):
            c.work.parent.rmdir()
        c.data['sandbox_removed'] = not c.work.exists()
        (report / 'receipt.json').write_text(json.dumps(c.data, indent=2) + '\n')
    assert all(r['status'] == 'PASS' for r in c.data['checks'].values()), c.data['checks']
    assert not c.data['home_files_after_uninstall'], c.data['home_files_after_uninstall']
