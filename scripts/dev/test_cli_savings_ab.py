"""Paid-run washout and secret-free export regression checks; no provider calls."""
import importlib.util
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location("ab", Path(__file__).with_name("cli-savings-ab.py"))
ab = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ab)


class MeasurementGate(unittest.TestCase):
    def test_alternation_and_strict_washout(self):
        self.assertEqual([ab.first_arm(n) for n in range(1, 5)], ["A", "B", "A", "B"])
        record = {"firstArm": "A", "arms": {"A": {"lastPackCallEndedAt": "2026-12-13T12:00:00Z", "endedAt": "2026-12-13T12:00:01Z"}}}
        for time, allowed in [("13:00:00", False), ("13:00:01", True)]:
            self.assertEqual(ab.ready(record, "B", ab.timestamp("2026-12-13T" + time + "Z"))[0], allowed)
        self.assertFalse(ab.ready({"firstArm": "B", "arms": {}}, "A", ab.timestamp("2026-12-13T14:00:00Z"))[0])

    def test_export_retains_attempts_and_null_cache_information(self):
        summary = {"success": False, "actualMicros": 17, "maxUsd": 5, "endedAt": "2026-12-13T12:00:01Z", "folder": "/private/no-export", "reason": "secret text", "events": []}
        turn = {"endedAt": "2026-12-13T12:00:00Z", "pack": True, "dispatched": True, "cacheReadTokens": None, "cacheWriteTokens": 0}
        got = ab.export(summary, {"turns": [turn]})
        self.assertEqual(got["lastPackCallEndedAt"], turn["endedAt"])
        self.assertEqual(got["turns"], [turn])
        self.assertFalse(got["complete"])
        self.assertNotIn("folder", got)
        self.assertNotIn("reason", got)


if __name__ == "__main__":
    unittest.main()
