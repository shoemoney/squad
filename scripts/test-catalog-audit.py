#!/usr/bin/env python3
"""Offline regression for release snapshot regeneration; no credentials."""
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

SPEC = importlib.util.spec_from_file_location("audit", Path(__file__).with_name("audit-model-catalog.py"))
AUDIT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(AUDIT)


class AuditTests(unittest.TestCase):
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
            self.assertEqual(AUDIT.audit(raw, True), ["p/old:free: gone"])
            result = json.loads((AUDIT.ROOT / "catalog.json").read_text())
            self.assertTrue(result["models"]["p/old:free"]["hidden"])
            self.assertEqual(result["models"]["p/old:free"]["proven"], {"ballot": True})
            self.assertNotIn("p/new:free", result["models"])
            self.assertEqual(json.loads((snapshot / "builtin-models.json").read_text()), {"data": []})


if __name__ == "__main__":
    unittest.main()
