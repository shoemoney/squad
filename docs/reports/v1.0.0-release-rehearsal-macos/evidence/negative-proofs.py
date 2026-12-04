#!/usr/bin/env python3
"""Falsify the controller using the real Mac candidate and real owner rows."""
import contextlib
import json
from pathlib import Path
import shutil
import sys
import tempfile
sys.path.insert(0, str(Path.cwd() / 'scripts/release'))
import verify_release as v
root = Path.cwd()
evidence = root / 'docs/reports/v1.0.0-release-rehearsal-macos/evidence'
source = 'e89e8f21bedd3fbd51eb21ce1bc2a46586497267'
results = {}
raw = json.loads((evidence / 'acceptance/cli-raw.json').read_text())
rows = [r for r in raw['features'] if r['area'] == 'cli']
omitted = next(r['id'] for r in rows if r['status'] == 'PASS')
normalized = v.normalize(dict(features=[r for r in rows if r['id'] != omitted]), [r['id'] for r in rows])
assert normalized['status'] == 'FAIL' and normalized['rows'][omitted]['status'] == 'NOT_RUN'
results['missing-real-owner-row'] = dict(rejected=True, id=omitted, status=normalized['rows'][omitted]['status'])
with tempfile.TemporaryDirectory(prefix='negative-artifacts-', dir=Path.home() / 'squad-build/release-verifier-mac') as temporary:
    artifacts = Path(temporary)
    archive = root / 'target/distrib/squad-cli-aarch64-apple-darwin.tar.xz'
    shutil.copy2(archive, artifacts / archive.name)
    (artifacts / (archive.name + '.sha256')).write_text('0' * 64 + '  ' + archive.name + '\n')
    for kind, directory in (('bad-checksum', artifacts), ('uninstall-residue', root / 'target/distrib')):
        report = evidence / ('negative-' + kind); report.mkdir()
        c = v.Verification(v.arguments(['v1.0.0', '--method', 'archive', '--artifacts-dir', str(directory), '--source-ref', source]), report)
        c.data['release_tag_commit'] = source
        try:
            if kind == 'bad-checksum':
                try:
                    c.install()
                except RuntimeError as error:
                    assert 'SHA-256 mismatch' in str(error) and not c.bin.exists(), str(error)
                    results[kind] = dict(rejected=True, detail=str(error))
                else:
                    raise AssertionError('bad checksum accepted')
            else:
                c.install()
                (c.home / 'unexpected-proof').write_text('leftover')
                c.uninstall()
                assert c.data['checks']['uninstall']['status'] == 'FAIL'
                assert c.data['uninstall']['unexpected'] == ['unexpected-proof']
                assert not c.bin.exists()
                results[kind] = dict(rejected=True, detail=c.data['checks']['uninstall'])
        finally:
            if c.artifact_server:
                c.artifact_server.shutdown(); c.artifact_server.server_close()
            shutil.rmtree(c.work)
            with contextlib.suppress(OSError): c.work.parent.rmdir()
            (report / 'receipt.json').write_text(json.dumps(c.data, indent=2) + '\n')
(evidence / 'negative-proofs.json').write_text(json.dumps(results, indent=2) + '\n')
