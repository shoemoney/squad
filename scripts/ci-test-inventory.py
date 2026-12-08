#!/usr/bin/env python3
"""Prove that nextest partitions execute the unpartitioned test selection once.

Generate inputs with `cargo nextest list --message-format json` and exactly the
same run filters/profile/partition arguments used by the corresponding run.
Ignored tests are excluded because CI does not request --run-ignored.
"""

import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import sys
import unittest


def selected_tests(document):
    """Read nextest's TestListSummary; fail closed on incomplete metadata."""
    suites = document["rust-suites"]
    if not isinstance(suites, dict) or not suites:
        raise ValueError("rust-suites must be a nonempty object")
    selected = []
    for suite in suites.values():
        binary = suite["binary-id"]
        if not isinstance(binary, str) or not binary:
            raise ValueError("binary-id must be a nonempty string")
        for name, case in suite["testcases"].items():
            if type(case["ignored"]) is not bool:
                raise ValueError(f"{binary}/{name}: ignored must be a boolean")
            status = case["filter-match"]["status"]
            if status not in ("matches", "mismatch"):
                raise ValueError(f"{binary}/{name}: unknown filter status {status!r}")
            if status == "matches" and not case["ignored"]:
                selected.append((binary, name))
    return selected


def comparison(reference, partitions):
    expected = Counter(reference)
    actual = Counter(test for partition in partitions for test in partition)
    missing = sorted((expected - actual).elements())
    extra = sorted((actual - expected).elements())
    duplicates = sorted(test for test, count in actual.items() if count != 1)
    reference_duplicates = sorted(test for test, count in expected.items() if count != 1)
    return {
        "valid": bool(reference) and not (missing or extra or duplicates or reference_duplicates),
        "reference_count": len(reference),
        "partition_counts": [len(partition) for partition in partitions],
        "partition_total": sum(map(len, partitions)),
        "missing": missing,
        "extra": extra,
        "duplicates": duplicates,
        "reference_duplicates": reference_duplicates,
    }


def write_names(path, tests):
    # JSON pairs preserve the full identity without delimiter ambiguity.
    contents = "".join(json.dumps(test, ensure_ascii=True) + "\n" for test in sorted(tests))
    path.write_text(contents, encoding="utf-8")
    return hashlib.sha256(contents.encode("utf-8")).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", required=True, type=Path)
    parser.add_argument("--partition", required=True, action="append", type=Path)
    parser.add_argument("--output-dir", required=True, type=Path)
    args = parser.parse_args()
    try:
        reference = selected_tests(json.loads(args.reference.read_text(encoding="utf-8")))
        partitions = [selected_tests(json.loads(path.read_text(encoding="utf-8")))
                      for path in args.partition]
        summary = comparison(reference, partitions)
        args.output_dir.mkdir(parents=True, exist_ok=True)
        summary["reference_sha256"] = write_names(args.output_dir / "reference-tests.txt", reference)
        summary["partition_sha256"] = write_names(
            args.output_dir / "partition-tests.txt", [test for part in partitions for test in part])
        for index, tests in enumerate(partitions, 1):
            write_names(args.output_dir / f"partition-{index}-tests.txt", tests)
        (args.output_dir / "inventory-summary.json").write_text(
            json.dumps(summary, indent=2) + "\n", encoding="utf-8")
        print(json.dumps(summary, indent=2))
        if not summary["valid"]:
            print("Inventory mismatch: inspect inventory-summary.json, fix partition selection, "
                  "then rerun CI. Exit: status 1.", file=sys.stderr)
            return 1
        print("Inventory verified. Next: execute these partitions; exit: status 0.")
        return 0
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as error:
        print(f"Invalid inventory: {error}. Next: regenerate nextest JSON lists and rerun. "
              "Exit: status 1.", file=sys.stderr)
        return 1


class InventoryTests(unittest.TestCase):
    def test_exact_partition_union(self):
        self.assertTrue(comparison([("a", "one"), ("b", "one")],
                                   [[("a", "one")], [("b", "one")]])["valid"])

    def test_duplicates_cannot_mask_missing_tests(self):
        result = comparison([("a", "one"), ("a", "two")],
                            [[("a", "one")], [("a", "one")]])
        self.assertFalse(result["valid"])
        self.assertEqual(result["missing"], [("a", "two")])
        self.assertEqual(result["duplicates"], [("a", "one")])

    def test_empty_reference_is_not_proof(self):
        self.assertFalse(comparison([], [[], []])["valid"])

    def test_extra_test_fails(self):
        self.assertFalse(comparison([("a", "one")],
                                    [[("a", "one"), ("a", "two")]])["valid"])

    def test_filters_and_ignored_tests(self):
        cases = {"selected": {"ignored": False, "filter-match": {"status": "matches"}},
                 "ignored": {"ignored": True, "filter-match": {"status": "matches"}},
                 "other-partition": {"ignored": False,
                                     "filter-match": {"status": "mismatch"}}}
        self.assertEqual(selected_tests({"rust-suites": {
            "a": {"binary-id": "a", "testcases": cases}}}), [("a", "selected")])

    def test_incomplete_metadata_fails(self):
        with self.assertRaises(KeyError):
            selected_tests({"rust-suites": {
                "a": {"binary-id": "a", "testcases": {"one": {"ignored": False}}}}})


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        unittest.main(argv=[sys.argv[0]])
    else:
        sys.exit(main())
