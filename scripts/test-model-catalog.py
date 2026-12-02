#!/usr/bin/env python3
"""Offline regression suite for the scheduled catalog comparison."""
import importlib.util
import json
import sys
sys.dont_write_bytecode = True
from pathlib import Path
import unittest
import os
import shutil
import subprocess
import tempfile
import re
from datetime import date

ROOT = Path(__file__).resolve().parent.parent
SPEC = importlib.util.spec_from_file_location("catalog", ROOT / "scripts/update-model-catalog.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class CatalogTests(unittest.TestCase):
    def test_shipped_free_roster_has_versioned_proof_and_separate_judge(self):
        catalog = json.loads((ROOT / "catalog.json").read_text())
        self.assertEqual(catalog.get("proof_version"), 1)
        self.assertEqual(catalog, json.loads(
            (ROOT / "crates/squad-agents/src/catalog/builtin-catalog.json").read_text()))
        settings = {}
        for line in (ROOT / ".env.example.free").read_text().splitlines():
            line = line.split("#", 1)[0].strip()
            if line and "=" in line:
                key, value = line.split("=", 1)
                self.assertNotIn(key.strip(), settings, "duplicate example setting")
                settings[key.strip()] = value.strip()
        members = {key.removeprefix("SQUAD_MODEL_").lower(): value
                   for key, value in settings.items() if key.startswith("SQUAD_MODEL_")}
        self.assertGreaterEqual(len(members), 3, "free contests need three entrants")
        self.assertEqual(len(set(members.values())), len(members), "entrants must be distinct")
        judge = settings["SQUAD_JUDGE_MODEL"]
        self.assertNotIn(judge, members.values(), "reserve a separate free judge")
        fallbacks = [nick.strip() for nick in settings.get(
            "SQUAD_JUDGE_FALLBACKS", ",".join(members)).split(",") if nick.strip()]
        self.assertTrue(fallbacks, "retain proven fallback judges")
        self.assertEqual(len(set(fallbacks)), len(fallbacks))
        for nick in fallbacks:
            self.assertIn(nick, members, "fallback must name a configured member")

        source = (ROOT / "crates/squad-protocol/src/roster.rs").read_text()
        block = re.search(r"pub const FREE_MODELS:.*?=\s*&\[(.*?)\n\];", source, re.S)
        self.assertIsNotNone(block, "locate the built-in free candidate table")
        builtins = re.findall(r'\bmodel:\s*"([^"\n]+)"', block.group(1))
        self.assertGreaterEqual(len(builtins), 4, "three default entrants plus a judge")
        self.assertEqual(len(set(builtins)), len(builtins))
        free_ids = set(MODULE.free_tool_ids(json.loads(
            (ROOT / "crates/squad-agents/src/catalog/builtin-models.json").read_text())))
        for model_id in set(members.values()) | {judge} | set(builtins):
            with self.subTest(model=model_id):
                self.assertIn(model_id, free_ids, "shipped defaults must have zero advertised prices")
                hint = catalog["models"][model_id]
                self.assertFalse(hint.get("hidden", False))
                proof = hint["proven"]
                for contract in ("ballot", "attack", "ruling", "revise"):
                    self.assertIs(proof.get(contract), True, contract)
                self.assertEqual(date.fromisoformat(proof["checked"]).isoformat(), proof["checked"])
                self.assertRegex(proof["squad_version"], r"^\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?$")

    def test_refresh_preserves_live_and_vanished_paid_proof(self):
        proof = {"ballot": True, "attack": True, "ruling": True,
                 "revise": True, "checked": "2026-12-02"}
        catalog = {"schema_version": 1, "proof_version": 1, "models": {
            "p/paid": {"proven": proof, "note": "Curated"},
            "p/gone": {"proven": proof}}}
        response = {"data": [{"id": "p/paid", "supported_parameters": ["tools"],
                              "pricing": {"prompt": "0.1", "completion": "0.2"}}]}
        updated, added, gone = MODULE.compare(catalog, response)
        self.assertEqual(updated["models"]["p/paid"]["proven"], proof)
        self.assertEqual(updated["proof_version"], 1)
        self.assertEqual(added, [])
        self.assertEqual(gone, ["p/gone"])
        self.assertEqual(updated["models"]["p/gone"], catalog["models"]["p/gone"])
        self.assertIn("p/gone", catalog["models"], "comparison does not mutate its input")
        self.assertNotIn("p/gone", MODULE.free_tool_ids(response), "historical proof does not make a missing model live")

    def test_mass_vanishing_guard_and_capacity_limit(self):
        catalog = {"schema_version": 1, "models": {f"p/m{i}": {"note": "keep"} for i in range(4)}}
        with self.assertRaisesRegex(ValueError, "4 curated IDs vanished.*limit 3"):
            MODULE.compare(catalog, {"data": []})
        updated, _, gone = MODULE.compare(catalog, {"data": []}, max_missing=4)
        self.assertEqual(updated, catalog)
        self.assertEqual(len(gone), 4)
        oversized = {"schema_version": 1, "models": {f"p/m{i}": {} for i in range(513)}}
        with self.assertRaisesRegex(ValueError, "512-entry"):
            MODULE.compare(oversized, {"data": [{"id": k} for k in oversized["models"]]})

    def test_review_request_fee_is_not_free(self):
        response = {"data": [{"id": "p/fee", "supported_parameters": ["tools"], "pricing": {"prompt":"0", "completion":"0", "request":"0.01"}}]}
        self.assertEqual(MODULE.free_tool_ids(response), [])

    def test_saved_live_endpoint(self):
        response = json.loads((ROOT / "scripts/fixtures/catalog/live-2026-11-30.json").read_text())
        catalog = json.loads((ROOT / "scripts/fixtures/catalog/seed.json").read_text())
        updated, added, gone = MODULE.compare(catalog, response)
        self.assertEqual(len(MODULE.free_tool_ids(response)), 11)
        self.assertEqual(added, [
            "nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free",
            "google/gemma-4-26b-a4b-it:free",
        ])
        self.assertEqual(gone, [])  # Still upstream; no longer free/tools is not disappearance.
        self.assertEqual(MODULE.compare(updated, response)[1:], ([], []))

    def test_vanished_paid_non_tool_and_intentional_hides(self):
        response = json.loads((ROOT / "crates/squad-agents/tests/fixtures/catalog/models.json").read_text())
        catalog = {"schema_version": 1, "models": {
            "p/gone": {"note": "old"}, "p/paid": {}, "p/no-tools": {},
            "p/hidden": {"hidden": True}, "p/first": {"recommended_judge": True},
        }}
        updated, added, gone = MODULE.compare(catalog, response)
        self.assertEqual(gone, ["p/gone"])
        for key, hint in catalog["models"].items():
            self.assertEqual(updated["models"][key], hint)
        self.assertIn("p/new", added)
        self.assertIn("Needs a note", updated["models"]["p/new"]["note"])
        self.assertTrue(updated["models"]["p/hidden"]["hidden"])
        self.assertTrue(updated["models"]["p/first"]["recommended_judge"])
        self.assertEqual(MODULE.compare(updated, response)[1:], ([], ["p/gone"]))

    def test_invalid_prices_and_endpoint_shape_fail_closed(self):
        for price in [None, "bad", "NaN", "Infinity", "1e-9999", "-0", False]:
            model = {"id": "p/m", "supported_parameters": ["tools"],
                     "pricing": {"prompt": price, "completion": "0"}}
            self.assertEqual(MODULE.free_tool_ids({"data": [model]}), [])
        with self.assertRaises(ValueError):
            MODULE.compare({"schema_version": 2}, {"data": []})
        with self.assertRaises(ValueError):
            MODULE.free_tool_ids({"error": "unavailable"})

    def test_pr_writer_duplicate_no_change_and_change_paths(self):
        # Real local git history; fake HTTP/GitHub and push transport. No external calls.
        actual_git = shutil.which("git")
        seed = json.loads((ROOT / "scripts/fixtures/catalog/seed.json").read_text())
        response = json.loads((ROOT / "scripts/fixtures/catalog/live-2026-11-30.json").read_text())
        current = MODULE.compare(seed, response)[0]
        missing = {**current, "models": {**current["models"], "p/gone": {"note": "Keep"}}}
        cases = [("1", seed, "duplicate"), ("0", current, "same"),
                 ("0", seed, "pr"), ("0", seed, "denied"),
                 ("0", seed, "stale"), ("0", missing, "missing")]
        for existing, catalog, expected in cases:
            with self.subTest(expected=expected), tempfile.TemporaryDirectory() as directory:
                work = Path(directory)
                (work / "scripts").mkdir()
                shutil.copy(ROOT / "scripts/update-model-catalog.py", work / "scripts")
                (work / "crates/squad-agents/src/catalog").mkdir(parents=True)
                (work / "catalog.json").write_text(json.dumps(catalog, indent=2) + "\n")
                (work / "response.json").write_text(json.dumps(response))
                binary = work / "bin"
                binary.mkdir()
                log = work / "calls.log"
                scripts = {
                    "gh": '#!/bin/sh\nif [ "$1" = api ]; then\n  if [ "$TEST_EXISTING" = 1 ]; then echo automation/model-catalog; fi\nelse echo "PR $*" >> "$TEST_LOG"; exit "$TEST_PR_EXIT"; fi\n',
                    "curl": '#!/bin/sh\necho HTTP >> "$TEST_LOG"\ncat "$TEST_RESPONSE"\n',
                    "git": '#!/bin/sh\nif [ "$1" = push ]; then echo "PUSH $*" >> "$TEST_LOG"; elif [ "$1" = ls-remote ]; then echo "$TEST_REMOTE"; else exec "' + actual_git + '" "$@"; fi\n',
                }
                for name, body in scripts.items():
                    (binary / name).write_text(body)
                    (binary / name).chmod(0o755)
                environment = dict(os.environ, PATH=str(binary) + os.pathsep + os.environ["PATH"],
                                   GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_SYSTEM=os.devnull,
                                   TEST_EXISTING=existing, TEST_LOG=str(log),
                                   TEST_PR_EXIT="1" if expected == "denied" else "0",
                                   TEST_REMOTE="abc refs/heads/automation/model-catalog" if expected == "stale" else "",
                                   GH_REPO="fixture/repo", GITHUB_STEP_SUMMARY=str(work / "summary.md"),
                                   GITHUB_RUN_ID="123", GITHUB_RUN_ATTEMPT="1",
                                   TEST_RESPONSE=str(work / "response.json"), DEFAULT_BRANCH="main")
                def git(*args):
                    return subprocess.check_output([actual_git, *args], cwd=work, env=environment, stderr=subprocess.DEVNULL).decode().strip()
                git("init", "-b", "main")
                git("config", "user.name", "Fixture")
                git("config", "user.email", "fixture@example.invalid")
                git("add", "catalog.json")
                git("commit", "-m", "fixture")
                before = git("rev-parse", "main")
                subprocess.run(["bash", str(ROOT / "scripts/propose-model-catalog.sh")],
                               cwd=work, env=environment, check=True, stdout=subprocess.DEVNULL)
                calls = log.read_text() if log.exists() else ""
                self.assertEqual(git("rev-parse", "main"), before)
                if expected in ("pr", "denied", "stale", "missing"):
                    self.assertIn("PUSH push origin HEAD:refs/heads/automation/model-catalog", calls)
                    self.assertNotIn("--force", calls)
                    self.assertIn("PR pr create --base main --head automation/model-catalog", calls)
                    self.assertEqual(git("branch", "--show-current"), "automation/model-catalog-123-1" if expected == "stale" else "automation/model-catalog")
                    summary = (work / "summary.md").read_text()
                    self.assertIn("compare/main...automation/model-catalog", summary)
                    if expected == "denied":
                        self.assertIn("Allow GitHub Actions to create and approve pull requests", summary)
                else:
                    self.assertNotIn("PUSH", calls)
                    self.assertNotIn("PR", calls)
                if expected == "duplicate":
                    self.assertNotIn("HTTP", calls)

    def test_cli_separate_removal_body_and_guard_are_non_destructive(self):
        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory)
            catalog = work / "catalog.json"
            response = work / "models.json"
            body = work / "body.md"
            original = {"schema_version": 1, "models": {"p/gone": {"note": "Human opinion", "order": 1}}}
            catalog.write_text(json.dumps(original))
            response.write_text(json.dumps({"data": []}))
            command = [sys.executable, str(ROOT / "scripts/update-model-catalog.py"),
                       "--models", str(response), "--catalog", str(catalog), "--write", "--body", str(body)]
            subprocess.run(command, check=True, capture_output=True)
            self.assertEqual(json.loads(catalog.read_text()), original)
            self.assertIn("Proposed removals", body.read_text())
            self.assertIn("NOT applied", body.read_text())
            self.assertIn("`p/gone`", body.read_text())
            body.unlink()
            original["models"].update({f"p/gone{i}": {"note": "Keep"} for i in range(3)})
            catalog.write_text(json.dumps(original))
            before = catalog.read_bytes()
            result = subprocess.run(command, capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("limit 3", result.stderr)
            self.assertEqual(catalog.read_bytes(), before)
            self.assertFalse(body.exists())

    def test_builtin_metadata_matches_root(self):
        self.assertEqual((ROOT / "catalog.json").read_bytes(),
                         (ROOT / "crates/squad-agents/src/catalog/builtin-catalog.json").read_bytes())


if __name__ == "__main__":
    unittest.main()
