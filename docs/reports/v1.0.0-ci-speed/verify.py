#!/usr/bin/env python3
"""Verify exact CI execution parity and three consecutive sub-25-minute runs."""
import argparse
from collections import Counter
import hashlib
import json
import math
from pathlib import Path
import subprocess
import sys
import unittest

PLATFORMS = ("macos-latest", "ubuntu-latest")


def load(directory):
    data = {key: json.loads((directory / filename).read_text()) for key, filename in
            (("timings", "timings.json"), ("proof", "execution-proof.json"))}
    data["names"] = {}
    for os_name in PLATFORMS:
        pairs = [json.loads(line) for line in
                 (directory / f"executed-{os_name}.txt").read_text().splitlines()]
        if any(not isinstance(pair, list) or len(pair) != 2 or
               not all(isinstance(part, str) and part for part in pair) for pair in pairs):
            raise ValueError(f"Invalid test identity in {directory}/{os_name}")
        data["names"][os_name] = [tuple(pair) for pair in pairs]
    return data


def validate(baseline, runs, remote):
    errors, reports = [], []
    def require(condition, message):
        if not condition:
            errors.append(message)
    require(len(runs) == 3, "Exactly three candidate runs are required")
    for index, data in enumerate([baseline, *runs]):
        timing, proof = data["timings"], data["proof"]
        label = f"run {timing['run_id']}"
        require(proof.get("valid") is True and not proof.get("errors"), f"{label}: invalid execution proof")
        require(proof["run_id"] == timing["run_id"] and proof["head_sha"] == timing["head_sha"],
                f"{label}: timing/proof provenance differs")
        require(timing["status"] == "completed" and timing["conclusion"] == "success",
                f"{label}: workflow is not completed and green")
        jobs = timing["jobs"]
        require(bool(jobs) and all(job["status"] == "completed" and job["conclusion"] == "success"
                                   for job in jobs), f"{label}: not all workflow jobs are green")
        if index:
            require(timing.get("run_attempt") == 1, f"{label}: candidate is a rerun attempt")
        wall = timing["wall_seconds"]
        require(type(wall) in (int, float) and math.isfinite(wall) and wall > 0 and (index == 0 or wall < 1500),
                f"{label}: invalid wall time or candidate is not below 1500 seconds")
        require(set(proof["platforms"]) == set(PLATFORMS), f"{label}: missing or extra platforms")
        report = {"run_id": timing["run_id"], "head_sha": timing["head_sha"], "wall_seconds": wall,
                  "job_seconds": {job["name"]: job["seconds"] for job in jobs}, "platforms": {}}
        for os_name in PLATFORMS:
            platform = proof["platforms"][os_name]
            pairs = data["names"][os_name]
            require(bool(pairs) and len(set(pairs)) == len(pairs), f"{label}/{os_name}: empty or duplicate identities")
            require(platform["summary_run_total"] == platform["summary_passed_total"] == len(pairs)
                    and platform["passed_count"] == len(pairs), f"{label}/{os_name}: summary/name counts differ")
            require(not any(platform.get(key) for key in ("missing", "extra", "duplicates")),
                    f"{label}/{os_name}: coverage differences recorded")
            legacy = proof.get("scope") == "actual unpartitioned execution"
            partitions = platform.get("partitions")
            require((legacy or partitions == [0]) if index == 0 else (not legacy and partitions == [1, 2]),
                    f"{label}/{os_name}: wrong execution scope or partitions")
            expected_jobs = ([f"rust ({os_name})"] if legacy else
                             [f"rust ({os_name}, {part}/2)" for part in ([0] if index == 0 else [1, 2])])
            require(all(sum(job["name"] == name for job in jobs) == 1 for name in expected_jobs),
                    f"{label}/{os_name}: required Rust jobs missing or duplicated")
            if index:
                require(Counter(pairs) == Counter(baseline["names"][os_name]),
                        f"{label}/{os_name}: actual test identities differ from baseline")
            encoded = "".join(json.dumps(pair) + "\n" for pair in sorted(pairs)).encode()
            report["platforms"][os_name] = {"count": len(pairs), "sha256": hashlib.sha256(encoded).hexdigest()}
        reports.append(report)
    shas = {run["timings"]["head_sha"] for run in runs}
    require(len(shas) == 1 and bool(next(iter(shas), "")), "Candidates do not share one head SHA")
    ordered = sorted(runs, key=lambda run: run["timings"]["created_at"], reverse=True)
    candidate_ids = [run["timings"]["run_id"] for run in ordered]
    require(len(set(candidate_ids)) == 3, "Candidate run IDs are not distinct")
    if remote is None:
        errors.append("GitHub run order is unverified")
    else:
        latest = remote[:3]
        require([run["databaseId"] for run in latest] == candidate_ids,
                "Latest three branch CI runs are not exactly these candidates newest-first")
        require(len(latest) == 3 and all(run["status"] == "completed" and run["conclusion"] == "success"
                                       and run["headSha"] in shas for run in latest),
                "Latest three remote CI runs are not all green at the candidate head")
        require([run["createdAt"] for run in latest] == sorted(
            [run["createdAt"] for run in latest], reverse=True), "Remote runs are not newest-first")
    return {"valid": not errors, "errors": errors, "baseline": reports[0], "candidates": reports[1:],
            "candidate_ids_newest_first": candidate_ids, "remote_verified": remote is not None,
            "remote_latest_three": remote[:3] if remote is not None else None}


class VerifierTests(unittest.TestCase):
    def fixture(self):
        def run(number, baseline=False):
            jobs = [{"name": f"rust ({os_name}, {part}/2)", "status": "completed", "conclusion": "success", "seconds": 10}
                    for os_name in PLATFORMS for part in ([0] if baseline else [1, 2])]
            timing = {"run_id": number, "head_sha": "old" if baseline else "head", "run_attempt": 1, "status": "completed",
                      "conclusion": "success", "wall_seconds": 1600 if baseline else 1499,
                      "created_at": str(number), "jobs": jobs}
            platform = {"partitions": [0] if baseline else [1, 2], "passed_count": 1,
                        "summary_run_total": 1, "summary_passed_total": 1}
            return {"timings": timing, "proof": {"run_id": number, "head_sha": timing["head_sha"],
                    "valid": True, "errors": [], "platforms": {name: dict(platform) for name in PLATFORMS}},
                    "names": {name: [("binary", "test")] for name in PLATFORMS}}
        baseline, runs = run(1, True), [run(number) for number in (2, 3, 4)]
        remote = [{"databaseId": number, "headSha": "head", "status": "completed", "conclusion": "success",
                   "createdAt": str(number)} for number in (4, 3, 2)]
        return baseline, runs, remote

    def test_valid_and_remote_required(self):
        baseline, runs, remote = self.fixture()
        self.assertTrue(validate(baseline, runs, remote)["valid"])
        self.assertFalse(validate(baseline, runs, None)["valid"])

    def test_legacy_baseline_and_remote_order(self):
        baseline, runs, remote = self.fixture()
        baseline["proof"]["scope"] = "actual unpartitioned execution"
        for job in baseline["timings"]["jobs"]:
            job["name"] = job["name"].replace(", 0/2", "")
        for platform in baseline["proof"]["platforms"].values():
            platform.pop("partitions")
        self.assertTrue(validate(baseline, runs, remote)["valid"])
        self.assertFalse(validate(baseline, runs, remote[::-1])["valid"])

    def test_mismatches_fail(self):
        for failure in ("duplicates", "names", "summary", "slow", "sha", "remote", "job", "attempt"):
            with self.subTest(failure=failure):
                baseline, runs, remote = self.fixture()
                first = runs[0]
                if failure == "duplicates": first["names"][PLATFORMS[0]] *= 2
                if failure == "names": first["names"][PLATFORMS[0]] = [("other", "test")]
                if failure == "summary": first["proof"]["platforms"][PLATFORMS[0]]["summary_run_total"] = 2
                if failure == "slow": first["timings"]["wall_seconds"] = 1500
                if failure == "sha": first["timings"]["head_sha"] = "different"
                if failure == "remote": remote[0]["conclusion"] = "failure"
                if failure == "job": first["timings"]["jobs"][0]["conclusion"] = "failure"
                if failure == "attempt": first["timings"]["run_attempt"] = 2
                self.assertFalse(validate(baseline, runs, remote)["valid"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", required=True, type=Path)
    parser.add_argument("--run", required=True, action="append", type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    try:
        baseline, runs = load(args.baseline), [load(directory) for directory in args.run]
        remote = None
        if len(runs) == 3:
            result = subprocess.run(["gh", "run", "list", "--repo", "shoemoney/squad", "--workflow", "CI",
                                     "--branch", "ci/v1.0.0-faster", "--limit", "10", "--json",
                                     "databaseId,status,conclusion,headSha,createdAt"], capture_output=True, text=True)
            if result.returncode == 0:
                remote = json.loads(result.stdout)
        report = validate(baseline, runs, remote)
    except (OSError, ValueError, KeyError, TypeError, IndexError) as error:
        report = {"valid": False, "errors": [str(error)], "remote_verified": False}
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2))
    return 0 if report["valid"] else 1


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        unittest.main(argv=[sys.argv[0]])
    else:
        sys.exit(main())
