#!/usr/bin/env python3
"""Measure CI disk headroom without removing files or starting Cargo."""

import argparse
from datetime import datetime, timezone
import json
import math
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch


GIB = 1024**3


def existing_ancestor(path):
    path = Path(path).resolve()
    while not path.exists():
        if path.parent == path:
            raise OSError(f"No existing ancestor for {path}")
        path = path.parent
    return path


def probe(path):
    ancestor = existing_ancestor(path)
    usage = shutil.disk_usage(ancestor)
    return {
        "path": str(path),
        "probe_path": str(ancestor),
        "free_bytes": usage.free,
        "total_bytes": usage.total,
    }


def target_allocation(path):
    if not path.exists():
        return 0
    result = subprocess.run(
        ["du", "-sk", str(path)], capture_output=True, text=True, check=False
    )
    if result.returncode:
        raise OSError(f"du could not measure {path} (exit {result.returncode})")
    try:
        kib = int(result.stdout.split()[0])
        if kib < 0:
            raise ValueError("negative allocation")
        return kib
    except (ValueError, IndexError) as error:
        raise OSError(f"du returned invalid allocation for {path}") from error


def collect(phase, workspace, target, minimum):
    report = {
        "phase": phase,
        "timestamp": datetime.now(timezone.utc).isoformat(),
        "minimum_free_gib": minimum,
        "workspace": {"path": str(workspace)},
        "target": {"path": str(target)},
        "target_allocated_kib": None,
        "errors": [],
    }
    for name, path in (("workspace", workspace), ("target", target)):
        try:
            report[name] = probe(path)
            free = report[name]["free_bytes"] / GIB
            print(f"CI disk {phase}: {name}={path}; free={free:.2f} GiB")
            if phase == "before" and report[name]["free_bytes"] < minimum * GIB:
                report["errors"].append(
                    f"Need {minimum:g} GiB free on {name} filesystem ({path}); "
                    f"free only {free:.2f} GiB. Clean only an idle owned runner "
                    "target or free host space; rerun CI."
                )
        except (OSError, ValueError) as error:
            report["errors"].append(
                f"Cannot measure {name} filesystem ({path}): {error}. "
                "Check path access and disk health; rerun CI."
            )
    try:
        report["target_allocated_kib"] = target_allocation(target)
        print(f"CI disk {phase}: target allocated={report['target_allocated_kib']} KiB")
    except OSError as error:
        report["errors"].append(
            f"Cannot measure target allocation: {error}. Check du and target access; rerun CI."
        )
    report["valid"] = not report["errors"]
    return report


class DiskSpaceTests(unittest.TestCase):
    def test_exact_threshold_passes_but_one_byte_below_fails(self):
        with patch("shutil.disk_usage") as usage, patch("subprocess.run") as du:
            du.return_value = subprocess.CompletedProcess([], 0, "7\t/path\n", "")
            usage.return_value = shutil._ntuple_diskusage(100 * GIB, 40 * GIB, 60 * GIB)
            self.assertTrue(collect("before", Path.cwd(), Path.cwd(), 60)["valid"])
            usage.return_value = shutil._ntuple_diskusage(100 * GIB, 40 * GIB + 1, 60 * GIB - 1)
            self.assertFalse(collect("before", Path.cwd(), Path.cwd(), 60)["valid"])

    def test_missing_target_uses_ancestor_and_zero_allocation(self):
        with tempfile.TemporaryDirectory() as directory:
            missing = Path(directory) / "not-created" / "target"
            self.assertEqual(existing_ancestor(missing), Path(directory).resolve())
            self.assertEqual(target_allocation(missing), 0)

    def test_either_filesystem_can_block_preflight(self):
        ample = shutil._ntuple_diskusage(100 * GIB, 20 * GIB, 80 * GIB)
        low = shutil._ntuple_diskusage(100 * GIB, 90 * GIB, 10 * GIB)
        for disks in ((low, ample), (ample, low)):
            with self.subTest(disks=disks), patch("shutil.disk_usage", side_effect=disks), patch(
                __name__ + ".target_allocation", return_value=0
            ):
                report = collect("before", Path.cwd(), Path.cwd(), 60)
                self.assertFalse(report["valid"])
                self.assertEqual(len(report["errors"]), 1)

    def test_after_reports_low_space_without_failure(self):
        with patch("shutil.disk_usage", return_value=shutil._ntuple_diskusage(GIB, GIB, 0)), patch(
            __name__ + ".target_allocation", return_value=0
        ):
            self.assertTrue(collect("after", Path.cwd(), Path.cwd(), 60)["valid"])

    def test_probe_and_allocation_errors_are_explicit(self):
        with patch("shutil.disk_usage", side_effect=OSError("probe unavailable")), patch(
            __name__ + ".target_allocation", side_effect=OSError("du unavailable")
        ):
            report = collect("after", Path.cwd(), Path.cwd(), 60)
            self.assertFalse(report["valid"])
            self.assertEqual(len(report["errors"]), 3)
            self.assertIsNone(report["target_allocated_kib"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--phase", choices=("before", "after"))
    parser.add_argument("--output", type=Path)
    parser.add_argument("--minimum-free-gib", type=float, default=60)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        suite = unittest.defaultTestLoader.loadTestsFromTestCase(DiskSpaceTests)
        return 0 if unittest.TextTestRunner().run(suite).wasSuccessful() else 1
    if not args.phase or args.output is None:
        parser.error("--phase and --output are required unless --self-test is used")
    if not math.isfinite(args.minimum_free_gib) or args.minimum_free_gib < 0:
        parser.error("--minimum-free-gib must be a finite nonnegative number")
    try:
        workspace = Path.cwd().resolve()
        target = Path(os.environ.get("CARGO_TARGET_DIR") or workspace / "target").resolve()
        report = collect(args.phase, workspace, target, args.minimum_free_gib)
        for error in report["errors"]:
            print(error, file=sys.stderr)
        try:
            args.output.parent.mkdir(parents=True, exist_ok=True)
            args.output.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
        except OSError as error:
            print(
                f"Cannot write CI disk evidence to {args.output}: {error}. "
                "Free host space or fix output access; rerun CI.",
                file=sys.stderr,
            )
            return 1
        return 0 if report["valid"] else 1
    except (OSError, ValueError, RuntimeError) as error:
        print(
            f"Cannot measure CI disk space: {error}. "
            "Check workspace/target access and disk health; rerun CI.",
            file=sys.stderr,
        )
        return 1


if __name__ == "__main__":
    sys.exit(main())
