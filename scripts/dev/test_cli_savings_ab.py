"""Paid-run washout and secret-free export regression checks; no provider calls."""
import importlib.util
from pathlib import Path
import unittest
import json
import subprocess
import sys
import tempfile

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

    def test_record_requires_matching_pack_and_actual_washout(self):
        for second_pack, second_start, comparable in [("same-pack", "13:00:11", True), ("different-pack", "13:00:11", False), ("same-pack", "13:00:10", False)]:
            with self.subTest(pack=second_pack, start=second_start), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary)
                record = root / "pair.json"
                for arm, start, end in [("A", "12:00:00", "12:00:10"), ("B", second_start, "13:01:00")]:
                    folder = root / arm
                    folder.mkdir()
                    (folder / "code-pack.sha256").write_text(("same-pack" if arm == "A" else second_pack) + "  code-pack.md")
                    run = folder / "run.json"
                    run.write_text(json.dumps({"turns": [{"pack": True, "dispatched": True, "endedAt": "2026-12-13T" + end + "Z"}]}))
                    summary = folder / "summary.json"
                    summary.write_text(json.dumps({"success": True, "actualMicros": 17, "maxUsd": 5, "startedAt": "2026-12-13T" + start + "Z", "endedAt": "2026-12-13T" + end + "Z"}))
                    subprocess.run([sys.executable, str(Path(__file__).with_name("cli-savings-ab.py")), "record", "1", arm, str(record), "--summary", str(summary), "--run", str(run)], check=True, capture_output=True)
                got = json.loads(record.read_text())
                self.assertTrue(got["orderValid"])
                self.assertEqual(got["comparableCompleteRun"], comparable)
                self.assertEqual(got["washoutValid"], second_start == "13:00:11")

    def test_export_drops_future_private_turn_fields(self):
        summary = {"success": False, "actualMicros": 0, "maxUsd": 5, "endedAt": "2026-12-13T12:00:01Z"}
        turn = {"endedAt": "2026-12-13T12:00:00Z", "pack": True, "dispatched": True, "prompt": "private", "stderr": "private", "environment": {"TOKEN": "synthetic"}}
        exported = ab.export(summary, {"turns": [turn]})
        self.assertEqual(set(exported["turns"][0]), {"endedAt", "pack", "dispatched"})


if __name__ == "__main__":
    unittest.main()
