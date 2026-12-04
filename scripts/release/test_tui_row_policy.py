"""TUI owner approvals must refer to real, independently executed shipping rows."""
import copy
import json
from pathlib import Path
import sys
import unittest

import verify_release

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/e2e"))
import tui_inventory


class TuiPolicy(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.policy = json.loads((ROOT / "scripts/release/row-policy.json").read_text())["tui"]
        cls.evidence_run = json.loads((ROOT / "docs/reports/v1.0.0-release-rehearsal-macos/evidence/acceptance/tui/results.json").read_text())
        cls.features = {row["id"]: row for row in cls.evidence_run["features"]}
        cls.registry = {row["id"]: row for row in tui_inventory.inventory()}

    def assert_counterparts(self, policy):
        verify_release.validate_policy(policy, list(policy))
        for identifier, row in policy.items():
            if row["execution"] != "development":
                continue
            counterpart = row["shipping_counterpart"]
            self.assertIn(counterpart, self.registry, identifier)
            self.assertEqual(self.registry[counterpart]["test"], self.features[counterpart]["test"])
            self.assertEqual(self.features[counterpart]["status"], "PASS", identifier)
            evidence = row["shipping_evidence"]
            self.assertEqual(evidence["binary_sha256"], self.evidence_run["manifest"]["binary_sha256"])
            self.assertEqual(evidence["candidate_source"], self.evidence_run["manifest"]["candidate_source"])
            self.assertEqual(evidence["journeys"], self.features[counterpart]["journeys"])
            for journey in evidence["journeys"]:
                observation = next(j for j in self.evidence_run["journeys"] if j["journey"] == journey)
                self.assertEqual(observation["status"], "PASS")
                self.assertIn(counterpart, observation["feature_ids"])

    def test_every_approved_counterpart_exists_and_has_shipping_pass_evidence(self):
        self.assert_counterparts(self.policy)

    def test_nonexistent_counterpart_is_rejected(self):
        policy = copy.deepcopy(self.policy)
        row = next(v for v in policy.values() if v["execution"] == "development")
        row["shipping_counterpart"] = "tui-invented-shipping-check"
        with self.assertRaises(RuntimeError):
            self.assert_counterparts(policy)

    def test_development_counterpart_is_rejected(self):
        policy = copy.deepcopy(self.policy)
        identifier, row = next((k, v) for k, v in policy.items() if v["execution"] == "development")
        row["shipping_counterpart"] = identifier
        with self.assertRaises(RuntimeError):
            self.assert_counterparts(policy)

    def test_missing_runner_registration_is_rejected(self):
        registry = self.registry
        try:
            self.registry = {}
            with self.assertRaises(AssertionError):
                self.assert_counterparts(self.policy)
        finally:
            self.registry = registry

    def test_all_707_deferred_rows_have_approval_or_an_explicit_gap(self):
        deferred = {k for k, v in self.features.items() if v["status"] == "NEEDS_DEV_BUILD"}
        self.assertEqual(len(deferred), 707)
        for identifier in deferred:
            row = self.policy[identifier]
            if row["execution"] == "development":
                self.assertNotIn("development_gap", row)
            else:
                self.assertEqual(row["execution"], "shipping")
                self.assertNotIn("shipping_counterpart", row)
                gap = row["development_gap"]
                self.assertTrue(gap["hooks"] and gap["reason"])
                self.assertEqual(gap["smallest_shipping_journey"]["assertion"], self.features[identifier]["feature"])
                self.assertTrue(gap["smallest_shipping_journey"]["steps"])

    def test_failing_shipping_counterpart_still_blocks_acceptance(self):
        identifier, row = next((k, v) for k, v in self.policy.items() if v["execution"] == "development")
        shipping = {"features": {identifier: {"status": "NEEDS_DEV_BUILD"}, row["shipping_counterpart"]: {"status": "FAIL"}}}
        development = {"features": {identifier: {"status": "PASS"}}}
        result = verify_release.merge_development(shipping, development, [identifier], Path("/development"), "hash", "1" * 40, self.policy)
        self.assertNotEqual(result["features"][identifier]["status"], "PASS")
