#!/usr/bin/env python3
"""Ownership snapshots tolerate exiting children without weakening PID identity checks."""
import importlib.util
from pathlib import Path
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location('onramp', Path(__file__).resolve().parents[1] / 'onramp-evidence.py')
onramp = importlib.util.module_from_spec(spec)
spec.loader.exec_module(onramp)

class OwnershipTests(unittest.TestCase):
    def test_child_disappearing_during_proc_snapshot_is_already_gone(self):
        capture = onramp.Capture.__new__(onramp.Capture)
        capture.created = {}
        with patch.object(Path, 'read_text', side_effect=ProcessLookupError(3, 'No such process')):
            capture.remember(123)
            capture.owned_tree(123)
            capture.terminate_owned(123)
        self.assertEqual(capture.created, {})

    def test_reused_pid_is_never_signaled(self):
        capture = onramp.Capture.__new__(onramp.Capture)
        capture.created = {123: 'original-start'}
        stat = '123 (squad) ' + ' '.join(['S'] + ['0'] * 18 + ['replacement-start'])
        with patch.object(Path, 'read_text', return_value=stat), patch.object(onramp.os, 'kill') as kill:
            capture.terminate_owned(123)
            kill.assert_not_called()

if __name__ == '__main__':
    unittest.main()
