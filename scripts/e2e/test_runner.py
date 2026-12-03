#!/usr/bin/env python3
"""Process contracts for installed artifact selection and owner passthrough."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent


class InstalledRunner(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix='squad runner with spaces ')
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.binary = self.root / 'installed squad'
        self.binary.write_text('#!/bin/sh\nprintf "fake squad\\n"\n')
        self.binary.chmod(0o700)
        self.env = dict(PATH=os.defpath, HOME=str(self.root), TERM='dumb',
                        SQUAD_BIN=str(self.binary), SQUAD_E2E_FIXTURE=str(self.root / 'missing fixture'))

    def owner(self, name, status):
        script = self.root / name
        script.write_text('#!' + sys.executable + '\n' +
                          'import json,os,sys\nfrom pathlib import Path\n' +
                          'assert sys.argv[1] == os.environ["SQUAD_BIN"] == os.environ["SQUAD_E2E_BINARY"]\n' +
                          'p=Path(os.environ["SQUAD_E2E_RESULTS"]);p.parent.mkdir(parents=True)\n' +
                          'p.write_text(json.dumps({"features":[{"id":"owner-proof","status":' + repr(status) + '}]}))\n' +
                          'print("JSON results: "+str(p))\n')
        script.chmod(0o700)
        return str(script)

    def test_environment_selects_installed_binary_and_forwards_all_owners(self):
        output = self.root / 'all.json'
        self.env.update(SQUAD_E2E_TUI_RUNNER=self.owner('tui owner', 'FAIL'),
                        SQUAD_E2E_MCP_DATA_RUNNER=self.owner('mcp owner', 'NEEDS_DEV_BUILD'))
        banned = self.root / 'no gnu'; banned.mkdir()
        for name in ('xz', 'gawk', 'gsed', 'timeout', 'sha256sum'):
            p = banned / name
            p.write_text('#!/bin/sh\necho forbidden > "' + str(self.root / 'gnu-used') + '"\nexit 99\n')
            p.chmod(0o700)
        self.env['PATH'] = str(banned) + os.pathsep + os.defpath
        result = subprocess.run(['bash', str(HERE / 'run-all.sh'), '--output', str(output)],
                                env=self.env, capture_output=True, text=True, timeout=30)
        self.assertEqual(result.returncode, 1, result.stderr)
        saved = json.loads(output.read_text())
        self.assertEqual(saved['binary'], str(self.binary))
        self.assertEqual(saved['requestedAreas'], ['cli', 'mcp-data', 'tui'])
        self.assertEqual(saved['owners']['tui']['features'][0]['status'], 'FAIL')
        self.assertEqual(saved['owners']['mcp-data']['status'], 'NEEDS_DEV_BUILD')
        self.assertGreater(saved['needsDevBuild'], 0)
        self.assertEqual(saved['ownerNeedsDevBuild'], 1)
        self.assertFalse((self.root / 'gnu-used').exists())

    def test_conflicting_binary_never_falls_back_to_a_development_build(self):
        other = self.root / 'dev squad'; other.write_bytes(self.binary.read_bytes()); other.chmod(0o700)
        result = subprocess.run([sys.executable, str(HERE / 'run_all.py'), str(other)],
                                env=self.env, capture_output=True, text=True, timeout=10)
        self.assertEqual(result.returncode, 2)
        self.assertIn('different executables', result.stderr)

    def test_missing_fixture_is_counted_as_needing_development_support(self):
        output = self.root / 'missing.json'
        result = subprocess.run([sys.executable, str(HERE / 'suite.py'), '--case', 'mode_debate', '--output', str(output)],
                                env=self.env, capture_output=True, text=True, timeout=10)
        self.assertEqual(result.returncode, 1, result.stderr)
        saved = json.loads(output.read_text())
        self.assertEqual(saved['tests']['mode_debate']['status'], 'NEEDS_DEV_BUILD')
        self.assertEqual(saved['tests']['mode_debate']['commands'], [])
        self.assertGreater(saved['counts']['NEEDS_DEV_BUILD'], 0)
        feature = next(f for f in saved['features'] if f['id'] == 'mode.debate')
        self.assertEqual(feature['status'], 'NEEDS_DEV_BUILD')
        self.assertIn('offline test support', feature['reason'])


if __name__ == '__main__':
    unittest.main()
