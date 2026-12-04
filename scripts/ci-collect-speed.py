#!/usr/bin/env python3
"""Collect real CI timings and prove executed Nextest partition coverage."""

import argparse
from collections import Counter, defaultdict
from datetime import datetime
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest
import zipfile

REPOSITORY = "shoemoney/squad"
ANSI = re.compile(r"\x1b\[[0-?]*[ -/]*[@-~]")
RESULT = re.compile(r"\b(PASS|FAIL|SKIP|TIMEOUT|ABORT|LEAK)\s+\[[^\]]*\]\s+"
                    r"(?:\(\s*\d+/\d+\)\s+)?(\S+)\s+(.+?)\s*$")
SUMMARY = re.compile(r"\bSummary\s+\[\s*([\d.]+)s\]\s+([\d,]+) tests run:\s+([\d,]+) passed(.*)$")
RUST_JOB = re.compile(r"rust \(([^,]+), (\d+)/2\)")
LEGACY_RUST_JOB = re.compile(r"rust \((macos-latest|ubuntu-latest)\)")
BASELINE_SKIPPED_JOBS = {"build Linux tests", "build Linux release fixture",
                         "Linux archive partitions (baseline skip)"}


def modern_baseline(jobs):
    matches = [RUST_JOB.fullmatch(job["name"]) for job in jobs]
    matches = [match for match in matches if match]
    return bool(matches) and all(match.group(2) == "0" for match in matches)


def expected_baseline_skip(job, baseline):
    return (baseline and job["name"] in BASELINE_SKIPPED_JOBS
            and job.get("status") == "completed" and job.get("conclusion") == "skipped"
            and all(step.get("conclusion") == "skipped" for step in (job.get("steps") or [])))


def unsuccessful_jobs(jobs, baseline):
    return [job["name"] for job in jobs
            if not (job.get("status") == "completed" and job.get("conclusion") == "success")
            and not expected_baseline_skip(job, baseline)]


def gh(*args):
    result = subprocess.run(["gh", *args], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if result.returncode:
        raise RuntimeError(f"gh command failed ({result.returncode}): "
                           + result.stderr.decode(errors="replace").strip())
    return result.stdout


def timestamp(value):
    if not value or value.startswith("0001-"):
        return None
    return datetime.fromisoformat(value.replace("Z", "+00:00"))


def seconds(start, end):
    first, last = timestamp(start), timestamp(end)
    return round((last - first).total_seconds(), 3) if first and last else None


def parse_nextest(contents):
    results = defaultdict(list)
    summaries = []
    for raw in contents.splitlines():
        line = ANSI.sub("", raw)
        match = RESULT.search(line)
        if match:
            status, binary, name = match.groups()
            results[status].append((binary, name))
        match = SUMMARY.search(line)
        if match:
            duration, run, passed, remainder = match.groups()
            counts = {key: int(value.replace(",", "")) for value, key in
                      re.findall(r"([\d,]+) (failed|skipped|leaky|timed out)", remainder)}
            summaries.append({"seconds": float(duration), "run": int(run.replace(",", "")),
                              "passed": int(passed.replace(",", "")), **counts})
    return dict(results), summaries


def verified_shellcheck_versions(contents):
    return sorted(set(re.findall(r"Verified ShellCheck ([0-9]+\.[0-9]+\.[0-9]+)\.", ANSI.sub("", contents))))


def compare(expected, passed):
    wanted, got = Counter(expected), Counter(passed)
    return {"expected_count": len(expected), "passed_count": len(passed),
            "missing": sorted((wanted - got).elements()),
            "extra": sorted((got - wanted).elements()),
            "duplicates": sorted(pair for pair, count in got.items() if count != 1)}


def names(path):
    result = []
    for line in path.read_text(encoding="utf-8").splitlines():
        pair = json.loads(line)
        if not isinstance(pair, list) or len(pair) != 2 or not all(isinstance(x, str) for x in pair):
            raise ValueError(f"Invalid binary/test pair in {path.name}")
        result.append(tuple(pair))
    if not result:
        raise ValueError(f"Empty test inventory: {path.name}")
    return result


def save_json(path, value):
    path.write_text(json.dumps(value, indent=2) + "\n", encoding="utf-8")


def save_names(path, values):
    path.write_text("".join(json.dumps(pair) + "\n" for pair in sorted(values)), encoding="utf-8")


def legacy_execution_proof(jobs, job_logs, output, errors):
    """Validate observed serial execution, without asserting expected selection."""
    proofs = []
    platforms = {}
    seen = Counter()
    for job in jobs:
        if not job["name"].startswith("rust ("):
            continue
        match = LEGACY_RUST_JOB.fullmatch(job["name"])
        if not match:
            errors.append(f"Unexpected legacy Rust job name: {job['name']}")
            continue
        os_name = match.group(1)
        seen[os_name] += 1
        proof = {"job": job["name"], "os": os_name}
        proofs.append(proof)
        logs = job_logs.get(job["name"], [])
        if len(logs) != 1:
            errors.append(f"Expected one top-level workflow log for {job['name']}, found {len(logs)}")
            continue
        source, contents = logs[0]
        results, summaries = parse_nextest(contents)
        passed = results.get("PASS", [])
        duplicates = sorted(pair for pair, count in Counter(passed).items() if count != 1)
        proof.update({"log_source": source, "passed_count": len(passed),
                      "unique_passed_count": len(set(passed)), "duplicates": duplicates,
                      "result_counts": {status: len(values) for status, values in results.items()},
                      "summaries": summaries})
        if duplicates:
            errors.append(f"Duplicate passing identities in {job['name']}")
        if any(results.get(status) for status in ("FAIL", "TIMEOUT", "ABORT", "LEAK")):
            errors.append(f"Nonpassing test results in {job['name']}")
        if (len(summaries) != 1 or not passed
                or summaries[0]["run"] != len(passed)
                or summaries[0]["passed"] != len(passed)
                or any(summaries[0].get(status, 0) for status in ("failed", "timed out", "leaky"))):
            errors.append(f"Legacy Nextest summary missing or mismatched in {job['name']}")
        save_names(output / f"executed-{os_name}.txt", passed)
        save_names(output / f"skipped-{os_name}.txt", results.get("SKIP", []))
        platforms[os_name] = {"passed_count": len(passed), "unique_passed_count": len(set(passed)),
                              "duplicates": duplicates,
                              "summary_run_total": sum(summary["run"] for summary in summaries),
                              "summary_passed_total": sum(summary["passed"] for summary in summaries)}
    if seen != Counter({"macos-latest": 1, "ubuntu-latest": 1}):
        errors.append("Expected exactly one unpartitioned Rust job for each of macOS and Linux")
    return proofs, platforms


def finish_collection(proofs, timings, output):
    proofs["valid"] = not proofs["errors"]
    save_json(output / "execution-proof.json", proofs)
    print(json.dumps({"run_id": proofs["run_id"], "wall_seconds": timings["wall_seconds"],
                      "scope": proofs["scope"], "valid": proofs["valid"],
                      "errors": proofs["errors"]}, indent=2))
    success_next = ("compare these observed identities against candidate inventories."
                    if proofs["scope"] == "actual unpartitioned execution"
                    else "continue the consecutive-run measurement.")
    print("Next: review timings.json and execution-proof.json; "
          + (success_next if proofs["valid"] else "fix the reported evidence or CI failure and rerun."))
    return 0 if proofs["valid"] else 1


def collect(run_id, output, legacy_baseline=False):
    output.mkdir(parents=True, exist_ok=True)
    errors = []
    run = json.loads(gh("api", f"repos/{REPOSITORY}/actions/runs/{run_id}"))
    jobs = []
    page_number = 1
    while True:
        page = json.loads(gh("api", f"repos/{REPOSITORY}/actions/runs/{run_id}/jobs"
                            f"?per_page=100&page={page_number}"))
        jobs.extend(page["jobs"])
        if len(page["jobs"]) < 100:
            break
        page_number += 1
    end_times = [job["completed_at"] for job in jobs if timestamp(job.get("completed_at"))]
    ended = max(end_times) if end_times and run["status"] == "completed" else None
    timings = {"run_id": run_id, "run_attempt": run.get("run_attempt"),
               "url": run["html_url"], "head_sha": run["head_sha"],
               "branch": run["head_branch"], "status": run["status"], "conclusion": run["conclusion"],
               "created_at": run["created_at"], "completed_at": ended,
               "updated_at": run["updated_at"],
               "wall_seconds": seconds(run["created_at"], ended),
               "completion_source": "latest job completed_at", "jobs": []}
    for job in jobs:
        timings["jobs"].append({"id": job["id"], "name": job["name"],
                                "status": job["status"], "conclusion": job["conclusion"],
                                "runner": job.get("runner_name"),
                                "started_at": job.get("started_at"),
                                "completed_at": job.get("completed_at"),
                                "seconds": (seconds(job.get("started_at"), job.get("completed_at"))
                                            if job.get("conclusion") != "skipped" else None),
                                "steps": [{"name": step["name"], "conclusion": step["conclusion"],
                                           "started_at": step.get("started_at"),
                                           "completed_at": step.get("completed_at"),
                                           "seconds": seconds(step.get("started_at"), step.get("completed_at"))}
                                          for step in job.get("steps", [])]})
    save_json(output / "timings.json", timings)
    if run["status"] != "completed" or run["conclusion"] != "success":
        errors.append("Workflow is incomplete or unsuccessful")
    if run.get("name") != "CI":
        errors.append("Run is not the CI workflow")
    baseline = modern_baseline(jobs)
    unsuccessful = unsuccessful_jobs(jobs, baseline)
    if not jobs or unsuccessful:
        errors.append("Workflow jobs did not complete successfully: " + ", ".join(unsuccessful))
    proofs = {"run_id": run_id, "head_sha": run["head_sha"], "jobs": [], "platforms": {},
              "scope": ("actual unpartitioned execution" if legacy_baseline
                        else "partition execution against unpartitioned inventory"),
              "expected_baseline_skips": sorted(job["name"] for job in jobs
                                                if expected_baseline_skip(job, baseline)),
              "errors": errors}
    with tempfile.TemporaryDirectory(prefix="squad-ci-speed-") as directory:
        temporary = Path(directory)
        workflow_job_logs = defaultdict(list)
        try:
            log_path = temporary / "workflow-logs.zip"
            log_path.write_bytes(gh("api", f"repos/{REPOSITORY}/actions/runs/{run_id}/logs"))
            archive = zipfile.ZipFile(log_path)
            # Inspect in memory: do not extract arbitrary archive paths or publish full job logs.
            proofs["workflow_log_files"] = len(archive.namelist())
            log_summaries = {}
            shellcheck_versions = {}
            for entry in archive.namelist():
                if "/" in entry or not entry.endswith(".txt"):
                    continue
                contents = archive.read(entry).decode(errors="replace")
                job_name = re.sub(r"^\d+_", "", entry[:-4])
                versions = verified_shellcheck_versions(contents)
                if versions:
                    shellcheck_versions[job_name] = versions
                if "rust (" in entry:
                    _, summaries = parse_nextest(contents)
                    log_summaries[entry] = summaries
                    workflow_job_logs[job_name].append((entry, contents))
            proofs["workflow_log_summaries"] = log_summaries
            proofs["shellcheck_versions_by_job"] = shellcheck_versions
            archive.close()
        except (RuntimeError, zipfile.BadZipFile) as error:
            errors.append(str(error))
        if legacy_baseline:
            proofs["jobs"], proofs["platforms"] = legacy_execution_proof(
                jobs, workflow_job_logs, output, errors)
            return finish_collection(proofs, timings, output)
        try:
            gh("run", "download", str(run_id), "--repo", REPOSITORY,
               "--pattern", "test-inventory-*", "--dir", str(temporary))
        except RuntimeError as error:
            errors.append(str(error))
        platform_references = {}
        platform_expected = defaultdict(list)
        platform_passed = defaultdict(list)
        platform_summaries = defaultdict(list)
        platform_partitions = defaultdict(list)
        rust_jobs = [job for job in jobs if job["name"].startswith("rust (")]
        if not rust_jobs:
            errors.append("No Rust jobs found")
        for job in rust_jobs:
            match = RUST_JOB.fullmatch(job["name"])
            if not match:
                errors.append(f"Rust job has no partition identity: {job['name']}")
                continue
            os_name, partition_text = match.groups()
            partition = int(partition_text)
            label = f"{os_name}-{partition}"
            proof = {"job": job["name"], "partition": partition, "os": os_name}
            proofs["jobs"].append(proof)
            platform_partitions[os_name].append(partition)
            artifact = temporary / f"test-inventory-{label}"
            # gh puts a single matched artifact directly in --dir on some versions.
            if not artifact.is_dir() and (temporary / "nextest.log").exists() and len(rust_jobs) == 1:
                artifact = temporary
            # Retain disk diagnostics even when preflight prevented inventory generation.
            disk = {}
            for filename in ("disk-before.json", "disk-after.json"):
                path = artifact / filename
                if path.is_file():
                    try:
                        disk[filename] = json.loads(path.read_text(encoding="utf-8"))
                    except (OSError, ValueError) as error:
                        errors.append(f"Invalid disk evidence in {job['name']}: {filename}: {error}")
            if disk:
                proof["disk"] = disk
                save_json(output / f"disk-{label}.json", disk)
            try:
                reference = names(artifact / "reference-tests.txt")
                expected = names(artifact / ("reference-tests.txt" if partition == 0
                                             else f"partition-{partition}-tests.txt"))
                if os_name in platform_references and Counter(reference) != Counter(platform_references[os_name]):
                    errors.append(f"Reference inventories differ between {os_name} runners")
                platform_references[os_name] = reference
                results, summaries = parse_nextest((artifact / "nextest.log").read_text(encoding="utf-8"))
                passed = results.get("PASS", [])
                proof.update(compare(expected, passed))
                proof["summaries"] = summaries
                proof["result_counts"] = {status: len(values) for status, values in results.items()}
                telemetry = {}
                for filename in ("fixture-storage.json", "fixture-resources.json",
                                 "test-build-info.json", "release-build-info.json"):
                    path = artifact / filename
                    if path.is_file():
                        telemetry[filename] = json.loads(path.read_text(encoding="utf-8"))
                if telemetry:
                    proof["telemetry"] = telemetry
                    save_json(output / f"resources-{label}.json", telemetry)
                if "test-build-info.json" in telemetry:
                    for filename in ("test-build-info.json", "release-build-info.json"):
                        if telemetry.get(filename, {}).get("head") != run["head_sha"]:
                            errors.append(f"Build provenance mismatch in {job['name']}: {filename}")
                if os_name == "ubuntu-latest" and partition != 0:
                    for filename in ("fixture-storage.json", "fixture-resources.json"):
                        if filename not in telemetry:
                            errors.append(f"Missing fixture resource evidence in {job['name']}: {filename}")
                    resources = telemetry.get("fixture-resources.json", {})
                    if resources.get("oom_kill_delta") not in (None, 0):
                        errors.append(f"OOM kill observed during {job['name']}")
                if any(proof[key] for key in ("missing", "extra", "duplicates")):
                    errors.append(f"Executed identities mismatch in {job['name']}")
                if any(results.get(status) for status in ("FAIL", "TIMEOUT", "ABORT", "LEAK")):
                    errors.append(f"Nonpassing test results in {job['name']}")
                if (len(summaries) != 1 or summaries[0]["run"] != len(expected)
                        or summaries[0]["passed"] != len(expected)
                        or summaries[0].get("failed", 0) or summaries[0].get("timed out", 0)):
                    errors.append(f"Nextest summary missing or mismatched in {job['name']}")
                save_names(output / f"executed-{label}.txt", passed)
                save_names(output / f"skipped-{label}.txt", results.get("SKIP", []))
                save_names(output / f"reference-{os_name}.txt", reference)
                platform_expected[os_name].extend(expected)
                platform_passed[os_name].extend(passed)
                platform_summaries[os_name].extend(summaries)
            except (OSError, ValueError, KeyError) as error:
                proof["error"] = str(error)
                errors.append(f"Missing or invalid evidence for {job['name']}: {error}")
        if set(platform_partitions) != {"macos-latest", "ubuntu-latest"}:
            errors.append("Expected both macOS and Linux Rust platforms")
        for os_name, partitions in platform_partitions.items():
            if sorted(partitions) not in ([0], [1, 2]):
                errors.append(f"Incomplete or duplicate partition jobs for {os_name}: {partitions}")
        for os_name, reference in platform_references.items():
            union = compare(reference, platform_passed[os_name])
            union["partitions"] = sorted(platform_partitions[os_name])
            union["summary_run_total"] = sum(summary["run"] for summary in platform_summaries[os_name])
            union["summary_passed_total"] = sum(summary["passed"] for summary in platform_summaries[os_name])
            if any(union[key] for key in ("missing", "extra", "duplicates")):
                errors.append(f"Executed partition union mismatch on {os_name}")
            if Counter(platform_expected[os_name]) != Counter(reference):
                errors.append(f"Selected partition union mismatch on {os_name}")
            proofs["platforms"][os_name] = union
            save_names(output / f"executed-{os_name}.txt", platform_passed[os_name])
    return finish_collection(proofs, timings, output)


class ParsingTests(unittest.TestCase):
    def test_ansi_counters_and_summary(self):
        results, summaries = parse_nextest(
            "2026-12-03T00:00:00Z \x1b[32;1m PASS\x1b[0m [ 0.012s] ( 1/2) squad-core::suite test::one\n"
            " PASS [ 0.02s] squad-core test::two\n"
            " SKIP [        ] squad-core ignored::one\n"
            " Summary [ 12.345s] 2 tests run: 2 passed (1 slow), 1 skipped\n")
        self.assertEqual(results["PASS"], [("squad-core::suite", "test::one"), ("squad-core", "test::two")])
        self.assertEqual(len(results["SKIP"]), 1)
        self.assertEqual(summaries, [{"seconds": 12.345, "run": 2, "passed": 2, "skipped": 1}])

    def test_failures_and_incomplete_run(self):
        results, summaries = parse_nextest(" FAIL [0.2s] pkg::suite bad\n")
        self.assertEqual(results, {"FAIL": [("pkg::suite", "bad")]})
        self.assertEqual(summaries, [])

    def test_duplicate_does_not_replace_missing_identity(self):
        proof = compare([("pkg", "one"), ("pkg", "two")], [("pkg", "one"), ("pkg", "one")])
        self.assertEqual(proof["missing"], [("pkg", "two")])
        self.assertEqual(proof["duplicates"], [("pkg", "one")])

    def test_failed_summary(self):
        _, summary = parse_nextest(" Summary [1.23s] 3,611 tests run: 3,610 passed, 1 failed, 16 skipped")
        self.assertEqual(summary[0]["failed"], 1)
        self.assertEqual(summary[0]["run"], 3611)

    def test_timestamp_missing_and_duration(self):
        self.assertIsNone(seconds("2026-12-03T00:00:00Z", "0001-01-01T00:00:00Z"))
        self.assertEqual(seconds("2026-12-03T00:00:00Z", "2026-12-03T00:01:02Z"), 62)

    def test_only_verified_shellcheck_version_markers_are_recorded(self):
        text = "version: 0.11.0\nVerified ShellCheck 0.12.0.\nVerified ShellCheck 0.12.0.\n"
        self.assertEqual(verified_shellcheck_versions(text), ["0.12.0"])
        self.assertEqual(verified_shellcheck_versions(text + "Verified ShellCheck 0.13.0.\n"),
                         ["0.12.0", "0.13.0"])

    def test_modern_baseline_only_allows_named_unexecuted_skips(self):
        jobs = [{"name": f"rust ({name}, 0/2)", "status": "completed", "conclusion": "success"}
                for name in ("macos-latest", "ubuntu-latest")]
        skips = [{"name": name, "status": "completed", "conclusion": "skipped", "steps": []}
                 for name in BASELINE_SKIPPED_JOBS]
        self.assertTrue(modern_baseline(jobs + skips))
        self.assertEqual(unsuccessful_jobs(jobs + skips, True), [])
        skips[0]["steps"] = [{"name": "unexecuted step", "conclusion": "skipped"}]
        self.assertEqual(unsuccessful_jobs(jobs + skips, True), [])
        self.assertEqual(len(unsuccessful_jobs(jobs + skips, False)), 3)
        self.assertEqual(unsuccessful_jobs(jobs + [{"name": "shellcheck", "status": "completed",
                                                  "conclusion": "skipped"}], True), ["shellcheck"])
        skips[0]["steps"] = [{"name": "executed step", "conclusion": "success"}]
        self.assertEqual(unsuccessful_jobs(jobs + skips, True), [skips[0]["name"]])
        jobs[0]["conclusion"] = "failure"
        self.assertIn(jobs[0]["name"], unsuccessful_jobs(jobs + skips, True))

    def test_legacy_execution_scope_has_no_expected_selection(self):
        jobs = [{"name": f"rust ({os_name})"} for os_name in ("macos-latest", "ubuntu-latest")]
        logs = {job["name"]: [("source.txt", " PASS [0.1s] pkg test\n"
                              " Summary [1s] 1 tests run: 1 passed\n")] for job in jobs}
        errors = []
        with tempfile.TemporaryDirectory() as directory:
            proofs, platforms = legacy_execution_proof(jobs, logs, Path(directory), errors)
        self.assertEqual(errors, [])
        self.assertEqual(len(platforms), 2)
        self.assertEqual(proofs[0]["passed_count"], 1)
        self.assertNotIn("expected_count", proofs[0])

    def test_legacy_missing_platform_duplicates_and_summary_mismatch_fail(self):
        job = {"name": "rust (macos-latest)"}
        logs = {job["name"]: [("source.txt", " PASS [0.1s] pkg test\n"
                              " PASS [0.1s] pkg test\n Summary [1s] 1 tests run: 1 passed\n")]}
        errors = []
        with tempfile.TemporaryDirectory() as directory:
            legacy_execution_proof([job], logs, Path(directory), errors)
        self.assertTrue(any("Duplicate" in error for error in errors))
        self.assertTrue(any("summary" in error for error in errors))
        self.assertTrue(any("each of macOS and Linux" in error for error in errors))

    def test_legacy_fail_line_is_rejected_even_if_summary_claims_green(self):
        jobs = [{"name": f"rust ({os_name})"} for os_name in ("macos-latest", "ubuntu-latest")]
        logs = {job["name"]: [("source.txt", " FAIL [0.1s] pkg bad\n PASS [0.1s] pkg test\n"
                              " Summary [1s] 1 tests run: 1 passed\n")] for job in jobs}
        errors = []
        with tempfile.TemporaryDirectory() as directory:
            legacy_execution_proof(jobs, logs, Path(directory), errors)
        self.assertTrue(any("Nonpassing" in error for error in errors))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run", required=True, type=int)
    parser.add_argument("--output-dir", required=True, type=Path)
    parser.add_argument("--legacy-baseline", action="store_true",
                        help="collect actual serial execution from workflow logs without inventory artifacts")
    args = parser.parse_args()
    try:
        return collect(args.run, args.output_dir, legacy_baseline=args.legacy_baseline)
    except (RuntimeError, ValueError, KeyError, OSError) as error:
        args.output_dir.mkdir(parents=True, exist_ok=True)
        save_json(args.output_dir / "collection-error.json", {"run_id": args.run, "error": str(error)})
        print(f"Collection failed: {error}. Next: correct access/input and rerun; exit status 1.", file=sys.stderr)
        return 1


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        unittest.main(argv=[sys.argv[0]])
    else:
        sys.exit(main())
