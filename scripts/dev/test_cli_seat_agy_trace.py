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

    def test_same_detectors_fire_for_log_and_updater_on_any_path(self):
        from scripts.dev.cli_seat_agy_trace import updater_detectors
        with tempfile.TemporaryDirectory() as root:
            trace = Path(root) / 'trace'
            for image in ['/private/agy', '/tmp/new-updater', '/bin/sh']:
                trace.write_text('1 write(3, "Spawned background update process", 32) = 32\n'
                                 + f'2 execve("{image}", ["{image}", "--background-update"], 0x0) = 0\n')
                self.assertEqual(updater_detectors(trace, Path('/private/agy')),
                                 {'updater_log': True, 'unexpected_process_execs': 1})
            trace.write_text('1 execve("/private/agy", ["/private/agy", "usage", "--json"], 0x0) = 0\n')
            self.assertEqual(updater_detectors(trace, Path('/private/agy')),
                             {'updater_log': False, 'unexpected_process_execs': 0})

    def test_only_exact_receipt_stamp_is_excluded_from_exec_detector(self):
        from scripts.dev.cli_seat_agy_trace import updater_detectors
        with tempfile.TemporaryDirectory() as root:
            trace = Path(root) / 'trace'
            trace.write_text('1 execve("/usr/bin/git", ["git", "rev-parse", "HEAD"], 0x0) = 0\n'
                             '2 execve("/usr/bin/git", ["git", "fetch"], 0x0) = 0\n')
            self.assertEqual(updater_detectors(trace, Path('/private/agy')),
                             {'updater_log': False, 'unexpected_process_execs': 1})

    def test_split_exec_entries_and_failed_execs_use_both_detectors(self):
        from scripts.dev.cli_seat_agy_trace import updater_detectors
        with tempfile.TemporaryDirectory() as root:
            trace = Path(root) / 'trace'
            trace.write_text(
                '1 execve("/private/agy", ["agy", "usage", "--json"], 0x0 <unfinished ...>\n'
                '2 execve("/tmp/updater", ["updater"], 0x0 <unfinished ...>\n'
                '1 <... execve resumed>) = 0\n'
                '2 <... execve resumed>) = 0\n'
                '3 execve("/private/agy", ["agy", "--bad"], 0x0) = -1 ENOENT\n'
                '4 execve("/missing", ["missing"], 0x0) = -1 ENOENT\n'
                '5 execve("/private/agy", ["agy", "--failed"], 0x0 <unfinished ...>\n'
                '5 <... execve resumed>) = -1 ENOENT\n')
            self.assertEqual(observed_agy_execs(trace, Path('/private/agy')),
                             (['usage --json'], 0))
            self.assertEqual(updater_detectors(trace, Path('/private/agy')),
                             {'updater_log': False, 'unexpected_process_execs': 1})

    def test_failed_exec_text_inside_argv_is_not_a_failed_syscall(self):
        self.assertEqual(self.parse([['/private/agy', ') = -1 ENOENT']]), ([], 1))

    def test_execveat_complete_and_resumed_records(self):
        from scripts.dev.cli_seat_agy_trace import exec_entries
        raw = ('1 execveat(AT_FDCWD, "/tmp/updater", ["updater", ") = -1 ENOENT"], 0x0, 0) = 0\n'
               '2 execveat(AT_FDCWD, "/missing", ["missing"], 0x0, 0 <unfinished ...>\n'
               '2 <... execveat resumed>) = -1 ENOENT (No such file)\n'
               '3 execveat(AT_FDCWD, "/other", ["other"], 0x0, 0 <unfinished ...>\n'
               '3 <... execveat resumed>) = 0\n')
        self.assertEqual(list(exec_entries(raw)), [('/tmp/updater', [') = -1 ENOENT']), ('/other', [])])

    def test_empty_execveat_path_counts_fexecve(self):
        from scripts.dev.cli_seat_agy_trace import exec_entries, updater_detectors
        raw = '1 execveat(3, "", ["updater"], 0x0, AT_EMPTY_PATH) = 0\n'
        self.assertEqual(list(exec_entries(raw)), [('', [])])
        with tempfile.TemporaryDirectory() as root:
            trace = Path(root) / 'trace'
            trace.write_text(raw)
            self.assertEqual(updater_detectors(trace, Path('/private/agy')),
                             {'updater_log': False, 'unexpected_process_execs': 1})

    def test_octal_and_truncated_argv_are_counted(self):
        from scripts.dev.cli_seat_agy_trace import exec_entries
        raw = r'1 execve("/tmp/updater", ["updater", "caf\303\251", "long"..., ...], 0x0) = 0'
        self.assertEqual(list(exec_entries(raw)),
                         [('/tmp/updater', ['café', 'long', '<strace-truncated>', '<strace-truncated>'])])
        raw = r'1 execve("/private/agy", ["agy", "models"...], 0x0) = 0'
        self.assertEqual(list(exec_entries(raw)),
                         [('/private/agy', ['models', '<strace-truncated>'])])
