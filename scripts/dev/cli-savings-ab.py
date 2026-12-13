#!/usr/bin/env python3
"""Export secret-free attempted-pair records and enforce the cache washout gate."""
import argparse
import datetime as dt
import json
from pathlib import Path


def timestamp(value):
    return dt.datetime.fromisoformat(value.replace("Z", "+00:00"))


def first_arm(pair):
    return "A" if pair % 2 else "B"


def ready(record, arm, now):
    first = record["firstArm"]
    if arm == first:
        return arm not in record["arms"], 0
    previous = record["arms"].get(first)
    if previous is None:
        return False, None
    # Failed/no-pack attempts still wait from their end, rather than inventing a cache hit.
    since = previous["lastPackCallEndedAt"] or previous["endedAt"]
    remaining = 3601 - (now - timestamp(since)).total_seconds()
    return remaining <= 0 and arm not in record["arms"], max(0, int(remaining + 0.999))


def export(summary, run):
    turns = run.get("turns", [])
    pack_calls = [t["endedAt"] for t in turns if t.get("pack") and t.get("dispatched")]
    # Select fields; never export folder names, prompts, stderr, keys or environment.
    return {
        "complete": summary["success"],
        "actualMicros": summary["actualMicros"],
        "maxUsd": summary["maxUsd"],
        "startedAt": summary.get("startedAt"),
        "endedAt": summary["endedAt"],
        "lastPackCallEndedAt": max(pack_calls) if pack_calls else None,
        "stopReason": "completed" if summary["success"] else (
            "CLI prompt limit" if any("limit" in e.get("reason", "").lower() for e in summary.get("events", []) if "seatIssue" in e)
            else "run stopped; see private evidence"
        ),
        "cliCalls": run.get("cliCalls", 0),
        "seatFallbacks": run.get("seatFallbacks", 0),
        "turns": [{key: turn[key] for key in ["model", "servedModel", "outcome", "costMicros", "promptTokens", "completionTokens", "cacheReadTokens", "cacheWriteTokens", "dispatched", "pack", "endedAt", "framing", "seat"] if key in turn} for turn in turns],
        "quality": None,
        "sectionCompleteness": None,
        "wordCounts": None,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["check", "record"])
    parser.add_argument("pair", type=int)
    parser.add_argument("arm", choices=["A", "B"])
    parser.add_argument("record", type=Path)
    parser.add_argument("--summary", type=Path)
    parser.add_argument("--run", type=Path)
    args = parser.parse_args()
    record = json.loads(args.record.read_text()) if args.record.exists() else {
        "schemaVersion": 1, "pair": args.pair, "firstArm": first_arm(args.pair),
        "roster": "Squad defaults; B routes all fitting members and leader to Muse",
        "arms": {}, "comparableCompleteRun": False,
    }
    if record["pair"] != args.pair or record["firstArm"] != first_arm(args.pair):
        parser.error("Pair/order mismatch; choose the matching record or a new pair")
    if args.action == "check":
        ok, seconds = ready(record, args.arm, dt.datetime.now(dt.timezone.utc))
        print(json.dumps({"ready": ok, "waitSeconds": seconds, "arm": args.arm}))
        print("Next: 1. Run this arm if ready (recommended). 2. Inspect the pair record. 3. Exit and resume later.")
        return 0 if ok else 1
    if args.summary is None:
        parser.error("record requires --summary; optionally supply --run for per-call measurements")
    if args.arm in record["arms"]:
        parser.error("Attempt already recorded; keep it and create a new pair")
    summary = json.loads(args.summary.read_text())
    run = json.loads(args.run.read_text()) if args.run else {}
    if args.arm != record["firstArm"] and record["firstArm"] not in record["arms"]:
        record["orderValid"] = False
    else:
        record.setdefault("orderValid", True)
    arm = export(summary, run)
    if args.run:
        pack_hash = args.run.parent / "code-pack.sha256"
        arm["packSha256"] = pack_hash.read_text().split()[0] if pack_hash.exists() else None
    record["arms"][args.arm] = arm
    second = "B" if record["firstArm"] == "A" else "A"
    first = record["arms"].get(record["firstArm"], {})
    later = record["arms"].get(second, {})
    end = first.get("lastPackCallEndedAt")
    start = later.get("startedAt")
    record["washoutSeconds"] = (timestamp(start) - timestamp(end)).total_seconds() if start and end else None
    record["washoutValid"] = record["washoutSeconds"] is not None and record["washoutSeconds"] > 3600
    record["comparableCompleteRun"] = bool(record["orderValid"] and record["washoutValid"] and first.get("complete") and later.get("complete") and first.get("packSha256") and first.get("packSha256") == later.get("packSha256"))
    args.record.parent.mkdir(parents=True, exist_ok=True)
    args.record.write_text(json.dumps(record, indent=2) + "\n")
    print("Attempt recorded. Next: 1. Inspect and commit the record (recommended). 2. Check the next arm's washout gate. 3. Exit.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
