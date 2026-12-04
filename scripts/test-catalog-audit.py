#!/usr/bin/env python3
"""Offline regression for release snapshot regeneration; no credentials."""
import importlib.util
import json
import io
from contextlib import redirect_stdout
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from datetime import datetime, timezone, timedelta

SPEC = importlib.util.spec_from_file_location("audit", Path(__file__).with_name("audit-model-catalog.py"))
AUDIT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(AUDIT)


class AuditTests(unittest.TestCase):
    def test_protocol_numeric_snapshot_is_the_generated_agents_snapshot(self):
        self.assertEqual((AUDIT.ROOT / "crates/squad-protocol/src/catalog-models.json").read_bytes(),
                         (AUDIT.ROOT / "crates/squad-agents/src/catalog/builtin-models.json").read_bytes())

    def test_audit_flags_policy_selector_without_metadata_coverage(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.addCleanup(setattr, AUDIT, "ROOT", AUDIT.ROOT)
            AUDIT.ROOT = root
            policy = root / "crates/squad-protocol/src/catalog-policy.json"
            policy.parent.mkdir(parents=True)
            policy.write_text(json.dumps({
                "paid_defaults": [["TEST", "example/untracked"]],
                "free_candidates": [],
                "free_judge": "example/judge",
                "replacements": {},
                "bounded_search_models": [],
            }))
            snapshot = root / "crates/squad-agents/src/catalog/builtin-models.json"
            snapshot.parent.mkdir(parents=True)
            snapshot.write_text('{"data":[]}')
            (root / "catalog.json").write_text('{"models":{"example/judge":{}}}')
            raw = root / "raw"
            raw.mkdir()
            (raw / "models.json").write_text('{"data":[]}')
            self.assertEqual(AUDIT.audit(raw), ["UNCOVERED_POLICY_SELECTOR: example/untracked"])

    def test_long_context_price_overrides_are_valid_and_checked(self):
        model={"pricing":{"prompt":"1","completion":"2","overrides":[{"min_prompt_tokens":272000,"prompt":"3"}]}}
        self.assertTrue(AUDIT.valid_prices(model))
        self.assertFalse(AUDIT.zero_prices(model))
        model["pricing"]["overrides"][0]["prompt"]="NaN"
        self.assertFalse(AUDIT.valid_prices(model))
        self.assertFalse(AUDIT.valid_prices({"pricing":{"prompt":"1e9999","completion":"1"}}))
    def test_unpriced_paid_write_stops_before_any_output_and_audit_never_acknowledges_it(self):
        with tempfile.TemporaryDirectory() as directory:
            original_root = AUDIT.ROOT
            self.addCleanup(setattr, AUDIT, "ROOT", original_root)
            AUDIT.ROOT = Path(directory)
            packaged = AUDIT.ROOT / "crates/squad-agents/src/catalog"
            packaged.mkdir(parents=True)
            model = {"id":"vendor/paid", "context_length":1024, "supported_parameters":["tools"], "pricing":{"prompt":"1","completion":"2"}}
            (packaged / "builtin-models.json").write_text(json.dumps({"data":[model]}))
            (AUDIT.ROOT / "catalog.json").write_text(json.dumps({"schema_version":1,"models":{"vendor/paid":{}}}))
            (packaged / "builtin-catalog.json").write_text("fallback sentinel")
            (packaged / "builtin-retired.json").write_text("{}")
            baseline = AUDIT.ROOT / "catalog-baseline.json"
            baseline.write_text("{}")
            raw=AUDIT.ROOT / "raw";raw.mkdir()
            (raw / "capture.json").write_text(json.dumps({"captured_utc":datetime.now(timezone.utc).isoformat()}))
            (raw / "vendor__paid.json").write_text('{"data":{"endpoints":[{"status":0}]}}')
            for price in [None, {}, {"prompt":"1"}, {"prompt":"NaN","completion":"2"}, {"prompt":"-1","completion":"2"}]:
                live={**model,"pricing":price}
                (raw / "models.json").write_text(json.dumps({"data":[live]}))
                tracked=[AUDIT.ROOT / "catalog.json",baseline,*packaged.iterdir()]
                before={p:p.read_bytes() for p in tracked}
                report = raw.parent / "report.md"
                report.write_text("prior report sentinel")
                before[report] = report.read_bytes()
                with patch.object(AUDIT.urllib.request,"urlopen", side_effect=AssertionError("a request was formed")) as http:
                    with self.assertRaises(AUDIT.UnpricedModels) as refusal:
                        AUDIT.audit(raw,True)
                    for label in ["vendor/paid", "1. Skip that model (recommended)", "2. Stop without writing"]:
                        self.assertIn(label, str(refusal.exception))
                    http.assert_not_called()
                self.assertEqual(before,{p:p.read_bytes() for p in before})
                # Even a poisoned matching baseline cannot turn missing prices green.
                metadata={k:live.get(k) for k in (*AUDIT.FIELDS,"expiration_date")}
                metadata["supported_parameters"]=sorted(metadata["supported_parameters"])
                baseline.write_text(json.dumps({"vendor/paid":{"metadata":metadata,"conditions":[]}}))
                self.assertTrue(AUDIT.audit(raw))
    def test_unpriced_shipped_paid_entry_fails_even_with_valid_live_baseline(self):
        with tempfile.TemporaryDirectory() as directory:
            old_root = AUDIT.ROOT
            self.addCleanup(setattr, AUDIT, "ROOT", old_root)
            AUDIT.ROOT = Path(directory)
            packaged = AUDIT.ROOT / "crates/squad-agents/src/catalog"
            packaged.mkdir(parents=True)
            (AUDIT.ROOT / "catalog.json").write_text('{"models":{}}')
            snapshot = packaged / "builtin-models.json"
            snapshot.write_text('{"data":[{"id":"v/paid","pricing":null}]}')
            live = {"id":"v/paid","pricing":{"prompt":"1","completion":"2"},"supported_parameters":[]}
            metadata = {key:live.get(key) for key in (*AUDIT.FIELDS,"expiration_date")}
            (AUDIT.ROOT / "catalog-baseline.json").write_text(json.dumps({"v/paid":{"metadata":metadata,"conditions":[]}}))
            raw = AUDIT.ROOT / "raw"
            raw.mkdir()
            (raw / "capture.json").write_text(json.dumps({"captured_utc":datetime.now(timezone.utc).isoformat()}))
            (raw / "models.json").write_text(json.dumps({"data":[live]}))
            (raw / "v__paid.json").write_text('{"data":{"endpoints":[{"status":0}]}}')
            problems = AUDIT.audit(raw)
            self.assertTrue(any("UNPRICED_MODEL" in problem for problem in problems), problems)
            # A fresh, valid provider price can repair the corrupted snapshot.
            AUDIT.audit(raw, True)
            self.assertEqual(json.loads(snapshot.read_text())["data"], [live])
            self.assertEqual(snapshot.read_bytes(), (AUDIT.ROOT / "crates/squad-protocol/src/catalog-models.json").read_bytes())
            self.assertEqual(AUDIT.audit(raw), [])

    def test_packaged_retirements_cover_hidden_hints_and_give_reasons(self):
        hints = json.loads((AUDIT.ROOT / "catalog.json").read_text())["models"]
        reasons = json.loads((AUDIT.ROOT / "crates/squad-agents/src/catalog/builtin-retired.json").read_text())
        self.assertEqual(set(reasons), {mid for mid, hint in hints.items() if hint.get("hidden", False)})
        self.assertTrue(all(isinstance(reason, str) and reason for reason in reasons.values()))

    def test_explicit_skip_keeps_valid_prices_and_never_makes_unpriced_audit_green(self):
        with tempfile.TemporaryDirectory() as directory:
            old_root=AUDIT.ROOT;self.addCleanup(setattr,AUDIT,"ROOT",old_root)
            AUDIT.ROOT=Path(directory)
            packaged=AUDIT.ROOT / "crates/squad-agents/src/catalog";packaged.mkdir(parents=True)
            (AUDIT.ROOT / "catalog.json").write_text('{"schema_version":1,"models":{}}')
            model={"id":"v/paid","pricing":{"prompt":"1","completion":"2"},"supported_parameters":["tools"]}
            snapshot=packaged / "builtin-models.json"
            snapshot.write_text(json.dumps({"data":[model]}))
            raw=AUDIT.ROOT / "raw";raw.mkdir()
            (raw / "capture.json").write_text(json.dumps({"captured_utc":datetime.now(timezone.utc).isoformat()}))
            (raw / "models.json").write_text('{"data":[{"id":"v/paid","pricing":null}]}')
            (raw / "v__paid.json").write_text('{"data":{"endpoints":[{"status":0}]}}')
            with patch.object(AUDIT.sys, "argv", ["audit", "--raw", str(raw), "--write", "--skip-unpriced", "v/paid"]), redirect_stdout(io.StringIO()):
                with self.assertRaises(SystemExit) as refusal:
                    AUDIT.main()
                self.assertEqual(refusal.exception.code, 1)
            self.assertTrue(AUDIT.audit(raw,True,["v/paid"]))
            self.assertEqual(json.loads(snapshot.read_text())["data"],[model])
            self.assertTrue(AUDIT.audit(raw))
            # Even a previously poisoned snapshot cannot be written back or
            # disappear from tracking when it has no presentation hint.
            snapshot.write_text('{"data":[{"id":"v/paid","pricing":null}]}')
            (AUDIT.ROOT / "catalog-baseline.json").write_text('{"v/paid":{"metadata":null,"conditions":["price unavailable"]}}')
            self.assertTrue(AUDIT.audit(raw,True,["v/paid"]))
            self.assertEqual(json.loads(snapshot.read_text())["data"],[])
            self.assertTrue(AUDIT.audit(raw))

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
