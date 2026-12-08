#!/usr/bin/env python3
"""Synthetic end-to-end verdict proofs; no product coverage is claimed.

Run inside a clean Linux container. Only source/download/smoke inputs are
synthetic. Installation, checksum, suite processes, inventory normalization,
binary integrity, uninstall, reports and the execute() exit code are real.
"""
import json
import os
from pathlib import Path
import shutil
import tarfile
import tempfile
from unittest.mock import patch

import verify_release as verify


RUNNER = '''#!/usr/bin/env python3
import hashlib,json,os,pathlib,sys
binary=pathlib.Path(os.environ['SQUAD_BIN'])
features={'one':{'status':'PASS'},'two':{'status':'PASS'}}
fault=FAULT
if fault=='skip': del features['two']
if fault=='exit-dev': features={key:{'status':'NEEDS_DEV_BUILD','reason':'review-state hook absent'} for key in features}
raw={'binary':str(binary),'binarySha256':hashlib.sha256(binary.read_bytes()).hexdigest(),'features':features}
if '--output' in sys.argv:
    dest=pathlib.Path(sys.argv[sys.argv.index('--output')+1])/'results.json'
else: dest=pathlib.Path(os.environ['SQUAD_E2E_RESULTS'])
dest.parent.mkdir(parents=True,exist_ok=True)
dest.write_text(json.dumps(raw))
if fault=='swap': binary.write_text('swapped candidate')
sys.exit(7 if fault in ('exit','exit-dev') else 0)
'''


class Synthetic(verify.Verification):
    def prepare_sources(self):
        self.data['synthetic_inputs'] = True
        for name, (_, runner, _) in verify.SUITES.items():
            tree = self.work / ('source-' + name) / 'scripts/e2e'
            tree.mkdir(parents=True)
            path = tree / runner
            fault = self.fault if name == 'cli' else 'baseline'
            # Bash entrypoint executes a real, independent suite process.
            script = tree / 'suite.py'
            script.write_text(RUNNER.replace('FAULT', repr(fault)))
            path.write_text('exec python3 "$(dirname "$0")/suite.py" "$@"\n')
            self.data['suites'][name] = dict(verify.normalize({}, ['one', 'two']),
                                           source_ref='synthetic', source_sha='synthetic')
        self.check('sources', 'PASS', 'synthetic inventories and runners')

    def fetch(self, url, dest):
        shutil.copy2(self.inputs / url.rsplit('/', 1)[-1], dest)

    def smoke(self):
        self.check('synthetic-smoke', 'PASS', 'synthetic candidate; no product smoke claimed')

    def offline(self, fixture):
        self.check('synthetic-offline', 'PASS', 'synthetic fixture; no provider or product coverage claimed')

    def uninstall(self):
        if self.fault == 'residue':
            (self.home / 'unexpected-file').write_text('seeded uninstall residue')
        super().uninstall()


def main():
    results = []
    output = Path(os.environ.get('SQUAD_PROOFS_REPORT', '/proofs'))
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='squad-prv-seeds-') as directory:
        inputs = Path(directory)
        root = inputs / 'squad-cli-x86_64-unknown-linux-gnu'
        root.mkdir()
        (root / 'squad').write_text('#!/bin/bash\necho "squad 0.9.0-beta.1"\n')
        (root / 'squad').chmod(0o755)
        archive = inputs / (root.name + '.tar.xz')
        with tarfile.open(archive, 'w:xz') as stream:
            stream.add(root, arcname=root.name)
        checksum = Path(str(archive) + '.sha256')
        fixture = inputs / 'fixture'
        fixture.write_text('synthetic test helper')
        for fault in ('baseline', 'swap', 'exit', 'exit-dev', 'skip', 'checksum', 'residue'):
            checksum.write_text(('0' * 64 if fault == 'checksum' else verify.digest(archive)) + '\n')
            report = output / fault
            report.mkdir()
            args = verify.arguments(['v0.9.0-beta.1', '--method', 'archive'])
            controller = Synthetic(args, report)
            controller.fault, controller.inputs = fault, inputs
            with patch.dict(os.environ, {'SQUAD_VERIFY_FIXTURE': str(fixture)}):
                rc = controller.execute()
            summary = json.loads((report / 'summary.json').read_text())
            assert (rc, summary['verdict']) == ((0, 'PASS') if fault == 'baseline' else (1, 'FAIL')), fault
            if fault == 'swap':
                assert summary['checks']['binary-integrity-cli']['status'] == 'FAIL'
                assert 'exit_code' not in summary['suites']['tui']
            elif fault in ('exit', 'exit-dev'):
                assert summary['suites']['cli']['exit_code'] == 7
            elif fault == 'skip':
                assert summary['suites']['cli']['rows']['two']['status'] == 'NOT_RUN'
            elif fault == 'checksum':
                assert 'SHA-256 mismatch' in summary['checks']['execution']['detail']
            elif fault == 'residue':
                assert summary['uninstall']['unexpected'] == ['unexpected-file']
            assert not controller.work.exists()
            results.append(dict(seed=fault, exit_code=rc, verdict=summary['verdict'], sandbox_removed=True))
    (output / 'proofs.json').write_text(json.dumps(results, indent=2) + '\n')
    print(json.dumps(results, indent=2))


if __name__ == '__main__':
    main()
