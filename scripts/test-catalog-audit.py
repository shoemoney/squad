#!/usr/bin/env python3
"""Offline regression for release snapshot regeneration; no credentials."""
import importlib.util
import io
import json
import sys
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from datetime import datetime, timezone, timedelta

SPEC = importlib.util.spec_from_file_location("audit", Path(__file__).with_name("audit-model-catalog.py"))
AUDIT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(AUDIT)


class AuditTests(unittest.TestCase):
    def test_packaged_retirements_cover_hidden_hints_and_give_reasons(self):
        hints = json.loads((AUDIT.ROOT / "catalog.json").read_text())["models"]
        reasons = json.loads((AUDIT.ROOT / "crates/squad-agents/src/catalog/builtin-retired.json").read_text())
        self.assertEqual(set(reasons), {mid for mid, hint in hints.items() if hint.get("hidden", False)})
        self.assertTrue(all(isinstance(reason, str) and reason for reason in reasons.values()))

    def test_fetch_round_trips_free_endpoint_in_artifact_safe_file(self):
        model = "p/free-model:free"
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            snapshot = root / "crates/squad-agents/src/catalog"
            snapshot.mkdir(parents=True)
            (snapshot / "builtin-models.json").write_text('{"data":[]}')
            (root / "catalog.json").write_text(json.dumps({"models": {model: {}}}))
            raw = root / "raw"
            listing = {"data": [{"id": model, "pricing": {"prompt": "0", "completion": "0"}}]}
            endpoints = {"data": {"endpoints": [{"status": 0}]}}

            def open_public_metadata(url, timeout):
                if url == "https://openrouter.ai/api/v1/models":
                    return io.BytesIO(json.dumps(listing).encode())
                self.assertEqual(url, f"https://openrouter.ai/api/v1/models/{model}/endpoints")
                return io.BytesIO(json.dumps(endpoints).encode())

            with patch.object(AUDIT, "ROOT", root), patch.object(
                sys, "argv", ["audit-model-catalog.py", "--fetch", "--raw", str(raw)]
            ), patch.object(AUDIT.urllib.request, "urlopen", side_effect=open_public_metadata):
                AUDIT.main()
                self.assertEqual(AUDIT.audit(raw), [])

            manifest = json.loads((raw / "capture.json").read_text())
            filename = manifest["endpoint_files"][model]
            self.assertEqual(filename, "endpoint-p%2Ffree-model%3Afree.json")
            self.assertNotEqual(filename, AUDIT.endpoint_filename("p/free-model%3Afree"))
            self.assertEqual(json.loads((raw / filename).read_text()), endpoints)
            self.assertIn("providers=1, operational=1", (root / "report.md").read_text())
            self.assertTrue(all(":" not in item.name for item in raw.iterdir()))

    def test_hint_only_price_drift_and_acknowledged_conditions(self):
        with tempfile.TemporaryDirectory() as directory:
            original_root = AUDIT.ROOT
            self.addCleanup(setattr, AUDIT, "ROOT", original_root)
            AUDIT.ROOT = Path(directory)
            snapshot = AUDIT.ROOT / "crates/squad-agents/src/catalog"
            snapshot.mkdir(parents=True)
            (snapshot / "builtin-models.json").write_text('{"data":[]}')
            (AUDIT.ROOT / "catalog.json").write_text(json.dumps({"models": {"p/hint": {}, "p/gone": {"hidden": True}}}))
            raw = AUDIT.ROOT / "raw"
            raw.mkdir()
            (raw / "capture.json").write_text(json.dumps({"captured_utc": datetime.now(timezone.utc).isoformat()}))
            live = {"data": [{"id": "p/hint", "pricing": {"prompt": "1", "completion": "2"}}]}
            (raw / "models.json").write_text(json.dumps(live))
            (raw / "p__hint.json").write_text('{"data":{"endpoints":[{"status":0}]}}')
            (raw / "p__gone.json").write_text('{"data":{"endpoints":[]}}')
            AUDIT.audit(raw, True)
            self.assertEqual(AUDIT.audit(raw), [])
            live["data"][0]["pricing"]["prompt"] = "3"
            (raw / "models.json").write_text(json.dumps(live))
            self.assertEqual(len(AUDIT.audit(raw)), 1)
            live["data"] = []
            (raw / "models.json").write_text(json.dumps(live))
            self.assertTrue(AUDIT.audit(raw))

    def test_old_capture_is_refused_before_writing(self):
        with tempfile.TemporaryDirectory() as directory:
            raw = Path(directory)
            (raw / "capture.json").write_text(json.dumps({
                "captured_utc": (datetime.now(timezone.utc) - timedelta(days=2)).isoformat()}))
            with self.assertRaisesRegex(ValueError, "stale"):
                AUDIT.audit(raw, True)

    def test_known_conditions_pass_but_new_drift_fails_including_hint_only(self):
        known = {"metadata": {"pricing": {"prompt": "0"}}, "conditions": ["gone"]}
        self.assertEqual(AUDIT.drift(known, known), [])
        self.assertTrue(AUDIT.drift(known, {**known, "conditions": ["no provider endpoints"]}))
        changed = {**known, "metadata": {"pricing": {"prompt": "1"}}}
        self.assertTrue(AUDIT.drift(known, changed))

    def test_unavailable_hides_preserves_proof_and_does_not_add_replacement(self):
        with tempfile.TemporaryDirectory() as directory:
            original_root = AUDIT.ROOT
            self.addCleanup(setattr, AUDIT, "ROOT", original_root)
            AUDIT.ROOT = Path(directory)
            snapshot = AUDIT.ROOT / "crates/squad-agents/src/catalog"
            snapshot.mkdir(parents=True)
            hint = {"schema_version": 1, "models": {"p/old:free": {"proven": {"ballot": True}}}}
            (AUDIT.ROOT / "catalog.json").write_text(json.dumps(hint))
            (snapshot / "builtin-models.json").write_text(json.dumps({"data": [{"id": "p/old:free"}]}))
            raw = AUDIT.ROOT / "raw"
            raw.mkdir()
            (raw / "models.json").write_text(json.dumps({"data": [{"id": "p/new:free"}]}))
            (raw / "p__old:free.json").write_text('{"error":{"code":404}}')
            (raw / "capture.json").write_text(json.dumps({"captured_utc": datetime.now(timezone.utc).isoformat()}))
            self.assertEqual(AUDIT.audit(raw, True), ["p/old:free: gone"])
            result = json.loads((AUDIT.ROOT / "catalog.json").read_text())
            self.assertTrue(result["models"]["p/old:free"]["hidden"])
            self.assertEqual(result["models"]["p/old:free"]["proven"], {"ballot": True})
            self.assertNotIn("p/new:free", result["models"])
            self.assertEqual(json.loads((snapshot / "builtin-models.json").read_text()), {"data": []})


if __name__ == "__main__":
    unittest.main()
