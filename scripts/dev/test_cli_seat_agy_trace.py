import json
from pathlib import Path
import tempfile
import unittest

from scripts.dev.cli_seat_agy_trace import observed_agy_execs


class AgyExecTrace(unittest.TestCase):
    def parse(self, argvs):
        with tempfile.TemporaryDirectory() as root:
            trace = Path(root) / 'exec.trace'
            trace.write_text('\n'.join(
                '123 execve("/private/agy", ' + json.dumps(argv) + ', 0x123 /* env */) = 0'
                for argv in argvs))
            return observed_agy_execs(trace, Path('/private/agy'))

    def test_writer_settings_with_nested_arrays_quotes_and_newlines(self):
        settings = json.dumps({'permissions': {'allow': [], 'deny': ['"] , escaped']}},
                              indent=2)
        self.assertEqual(self.parse([['/private/agy', '--input-format', 'stream-json',
                                     '--settings', settings]]),
                         (['stream-json writer'], 0))

    def test_all_production_probe_shapes_are_observed(self):
        self.assertEqual(self.parse([
            ['/private/agy', '--version'], ['/private/agy', '--help'],
            ['/private/agy', 'login', '--status'], ['/private/agy', 'usage', '--json'],
            ['/private/agy', 'models']]),
            (['--version', '--help', 'login --status', 'usage --json', 'models'], 0))

    def test_updater_arguments_are_unexpected(self):
        self.assertEqual(self.parse([['/private/agy', '--background-update']]), ([], 1))
