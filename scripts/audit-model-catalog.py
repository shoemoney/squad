#!/usr/bin/env python3
"""Audit public metadata; optionally regenerate the existing release snapshot.

No credentials or generation requests. New IDs never acquire qualification.
"""
import argparse
import json
import sys
import math
from decimal import Decimal, InvalidOperation
from pathlib import Path
import urllib.request
import urllib.error
from datetime import datetime, timezone

ROOT = Path(__file__).resolve().parent.parent
FIELDS = ("pricing", "context_length", "top_provider", "supported_parameters")


def valid_prices(model):
    prices = model.get("pricing") if model else None
    def row_valid(row, required):
        if not isinstance(row, dict) or (required and not {"prompt", "completion"} <= row.keys()):
            return False
        for key, value in row.items():
            if key == "overrides":
                if not isinstance(value, list) or not all(row_valid(tier, False) for tier in value):
                    return False
            elif key == "min_prompt_tokens" and not required:
                if type(value) is not int or not 0 <= value < 2**64 - 1:
                    return False
            else:
                if type(value) not in (str, int, float):
                    return False
                if isinstance(value, str) and value != value.strip():
                    return False
                try:
                    number = Decimal(str(value))
                    if not number.is_finite() or number.is_signed() or not math.isfinite(float(number)):
                        return False
                except (InvalidOperation, ValueError, OverflowError):
                    return False
        return True
    return row_valid(prices, True)


def zero_prices(model):
    def row_zero(row):
        return all(all(row_zero(tier) for tier in value) if key == "overrides"
                   else True if key == "min_prompt_tokens" else Decimal(str(value)) == 0
                   for key, value in row.items())
    return valid_prices(model) and row_zero(model["pricing"])


class UnpricedModels(ValueError):
    def __init__(self, models):
        self.models = models
        super().__init__("\n".join(self.notice(model) for model in models))

    @staticmethod
    def notice(model):
        return (f"UNPRICED_MODEL: {model}: complete valid pricing is unavailable.\n"
                f"1. Skip that model (recommended): --skip-unpriced {model}; retain prior valid data.\n"
                "2. Stop without writing. No catalog files have been changed.")


def validate_capture(raw):
    stamp = datetime.fromisoformat(json.loads((raw / "capture.json").read_text())["captured_utc"])
    age = (datetime.now(timezone.utc) - stamp).total_seconds()
    if not 0 <= age <= 86400:
        raise ValueError("stale capture: fetch into a fresh directory before regeneration")


def drift(before, now):
    return [] if before == now else ["metadata or availability changed"]


def write_retirements(hints, baseline):
    reasons = {}
    for mid, hint in hints["models"].items():
        if hint.get("hidden", False):
            conditions = baseline.get(mid, {}).get("conditions", [])
            reasons[mid] = "; ".join(conditions) or "excluded from chat discovery: " + hint.get("note", "not a supported chat candidate")
    (ROOT / "crates/squad-agents/src/catalog/builtin-retired.json").write_text(
        json.dumps(reasons, indent=2, sort_keys=True) + "\n")


def uncovered_policy_selectors(root, tracked):
    path = root / "crates/squad-protocol/src/catalog-policy.json"
    if not path.exists():
        return []
    policy = json.loads(path.read_text())
    selectors = {
        *(model for _, model in policy["paid_defaults"]),
        *(entry["model"] for entry in policy["free_candidates"]),
        policy["free_judge"],
        *policy["replacements"],
        *policy["replacements"].values(),
        *policy["bounded_search_models"],
    }
    return sorted(selectors.difference(tracked))


def audit(raw, write=False, skip_unpriced=()):
    if write:
        validate_capture(raw)
    snapshot = ROOT / "crates/squad-agents/src/catalog/builtin-models.json"
    hints_path = ROOT / "catalog.json"
    old = json.loads(snapshot.read_text())
    hints = json.loads(hints_path.read_text())
    baseline_path = ROOT / "catalog-baseline.json"
    baseline = json.loads(baseline_path.read_text()) if baseline_path.exists() else {}
    observed = {}
    live = {m["id"]: m for m in json.loads((raw / "models.json").read_text())["data"]}
    previous = {m["id"]: m for m in old["data"]}
    ids = dict.fromkeys([*hints["models"], *previous, *baseline])
    missing = uncovered_policy_selectors(ROOT, ids)
    if missing:
        return [f"UNCOVERED_POLICY_SELECTOR: {model}" for model in missing]
    unpriced = {mid for mid in ids if mid in live and not valid_prices(live[mid])}
    if write and unpriced - set(skip_unpriced):
        # Validate the entire batch before touching any generated output.
        raise UnpricedModels(sorted(unpriced - set(skip_unpriced)))
    rows, refreshed, problems = [], [], []
    counts = dict(unchanged=0, price_changed=0, capability_changed=0, gone=0, no_longer_free=0)
    for mid in ids:
        before = baseline.get(mid, {}).get("metadata") or previous.get(mid)
        now = live.get(mid)
        endpoints = json.loads((raw / (mid.replace("/", "__") + ".json")).read_text()).get("data", {}).get("endpoints", [])
        operational = sum(e.get("status") == 0 for e in endpoints)
        verdict = []
        if now is None:
            counts["gone"] += 1
            verdict.append("gone")
        else:
            if mid in unpriced:
                verdict.append("price unavailable")
            if before and before.get("pricing") != now.get("pricing"):
                counts["price_changed"] += 1
                verdict.append("price changed")
            if before and any(before.get(k) != now.get(k) for k in FIELDS[1:]):
                counts["capability_changed"] += 1
                verdict.append("capability changed (includes previously unrecorded limits)")
            if mid not in unpriced and mid.endswith(":free") and not zero_prices(now):
                counts["no_longer_free"] += 1
                verdict.append("no longer free")
            if not endpoints:
                verdict.append("no provider endpoints")
            elif not operational:
                verdict.append("no operational provider endpoints")
            if now.get("expiration_date"):
                verdict.append("expires " + now["expiration_date"])
        unavailable = now is None or not operational or "no longer free" in verdict
        if unavailable and mid in hints["models"] and mid not in unpriced:
            hints["models"][mid]["hidden"] = True
        if mid in previous and now and not unavailable and mid not in unpriced:
            refreshed.append({k: now[k] for k in ("id", "name", *FIELDS) if k in now})
        metadata = {k: now.get(k) for k in (*FIELDS, "expiration_date")} if now else None
        if metadata:
            metadata["supported_parameters"] = sorted(metadata.get("supported_parameters") or [])
        conditions = [v for v in verdict if v in ("gone", "no provider endpoints", "no operational provider endpoints", "no longer free") or v.startswith("expires ")]
        observed[mid] = {"metadata": metadata, "conditions": conditions}
        changed = drift(baseline[mid], observed[mid]) if mid in baseline else verdict
        if mid in unpriced:
            # Missing prices are never an acknowledged green condition.
            changed = [f"UNPRICED_MODEL: {mid}: price unavailable"]
            if write:
                prior = baseline.get(mid, {})
                prior_metadata = prior.get("metadata")
                old_row = previous.get(mid)
                if old_row and valid_prices(old_row):
                    refreshed.append(old_row)
                if prior_metadata and valid_prices(prior_metadata):
                    observed[mid] = prior
                elif old_row and valid_prices(old_row):
                    observed[mid] = {"metadata": {k: old_row.get(k) for k in (*FIELDS, "expiration_date")}, "conditions": []}
                    observed[mid]["metadata"]["supported_parameters"] = sorted(old_row.get("supported_parameters", []))
                else:
                    # Keep tracking an invalid pre-existing entry without
                    # publishing its invalid numeric metadata again.
                    observed[mid] = {"metadata": None, "conditions": ["price unavailable"]}
        if not write and mid not in unpriced and mid in previous and not valid_prices(previous[mid]):
            # The shipped numeric data must be usable independently of the
            # provider/baseline. Only a write from valid live data repairs it.
            changed = [*changed, f"UNPRICED_MODEL: {mid}: shipped snapshot price unavailable"]
            verdict.append("shipped snapshot price unavailable")
        if not changed:
            counts["unchanged"] += 1
        else:
            problems.append(mid + ": " + "; ".join(changed))
        def summary(m, missing):
            if not m:
                return missing
            return json.dumps({k: m.get(k) for k in FIELDS} | {"expiry": m.get("expiration_date")}, separators=(",", ":"))
        verdict_text = ", ".join(verdict) or "unchanged"
        rows.append(f"| `{mid}` | {summary(before, 'not recorded')} | {summary(now, 'absent')}; providers={len(endpoints)}, operational={operational} | {verdict_text} |")
    if write:
        write_retirements(hints, observed)
        baseline_path.write_text(json.dumps(observed, indent=2, sort_keys=True) + "\n")
        snapshot.write_text(json.dumps({"data": refreshed}, indent=2) + "\n")
        encoded = json.dumps(hints, indent=2, ensure_ascii=False) + "\n"
        hints_path.write_text(encoded)
        (snapshot.parent / "builtin-catalog.json").write_text(encoded)
        protocol_snapshot = ROOT / "crates/squad-protocol/src/catalog-models.json"
        protocol_snapshot.parent.mkdir(parents=True, exist_ok=True)
        protocol_snapshot.write_bytes(snapshot.read_bytes())
    report = "# OpenRouter release catalog audit\n\nBase: `c1d41a628747342522c37f8ba848c43489e10df2` (`origin/release-1.0.0`). Branch: `fix/v1.0.0-catalog-refresh`. Capture time: raw/capture.json.\n\n"
    report += f"{len(hints['models'])} curated hints and {len(previous)} snapshot rows. Numeric and availability baselines cover {len(observed)} IDs. Counts overlap: " + json.dumps(counts) + ".\n\n"
    report += "| ID | Shipped metadata | Live metadata | Verdict |\n|---|---|---|---|\n" + "\n".join(rows)
    findings = "\n".join("- " + p for p in sorted(problems, key=lambda p: ("gone" not in p, p)))
    report += "\n\n## Problems\n\n" + (findings or "No new drift.") + "\n"
    (raw.parent / "report.md").write_text(report)
    return problems


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--raw", type=Path, required=True)
    parser.add_argument("--fetch", action="store_true")
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--skip-unpriced", action="append", default=[], metavar="MODEL",
                        help="explicitly skip an unpriced model update; audits still fail until pricing is valid")
    args = parser.parse_args()
    if args.fetch:
        if args.raw.exists() and any(args.raw.iterdir()):
            parser.error("fetch requires a fresh empty raw directory")
        args.raw.mkdir(parents=True, exist_ok=True)
        def get(url, path):
            try:
                with urllib.request.urlopen(url, timeout=20) as response:
                    data = response.read(8 * 1024 * 1024 + 1)
            except urllib.error.HTTPError as error:
                if error.code != 404:
                    raise
                data = error.read()
            if len(data) > 8 * 1024 * 1024:
                raise ValueError("response too large")
            path.write_bytes(data)
        get("https://openrouter.ai/api/v1/models", args.raw / "models.json")
        hints = json.loads((ROOT / "catalog.json").read_text())["models"]
        snapshot = json.loads((ROOT / "crates/squad-agents/src/catalog/builtin-models.json").read_text())
        baseline_path = ROOT / "catalog-baseline.json"
        baseline = json.loads(baseline_path.read_text()) if baseline_path.exists() else {}
        for mid in dict.fromkeys([*hints, *(m["id"] for m in snapshot["data"]), *baseline]):
            get("https://openrouter.ai/api/v1/models/" + mid + "/endpoints", args.raw / (mid.replace("/", "__") + ".json"))
        (args.raw / "capture.json").write_text(json.dumps({"captured_utc": datetime.now(timezone.utc).isoformat()}) + "\n")
    try:
        problems = audit(args.raw, args.write, args.skip_unpriced)
    except UnpricedModels as error:
        if not (args.write and sys.stdin.isatty() and sys.stderr.isatty()):
            print(error, file=sys.stderr)
            raise SystemExit(1)
        skipped = set(args.skip_unpriced)
        for model in error.models:
            print(error.notice(model), file=sys.stderr)
            print("Choice [1]: ", end="", file=sys.stderr, flush=True)
            line = sys.stdin.readline()
            if not line or line.strip() not in ("", "1"):
                print("Stopped without writing.", file=sys.stderr)
                raise SystemExit(1)
            skipped.add(model)
        problems = audit(args.raw, True, skipped)
    print("\n".join(problems) or "No metadata drift.")
    if (problems and not args.write) or any(problem.startswith(("UNPRICED_MODEL:", "UNCOVERED_POLICY_SELECTOR:")) or "UNPRICED_MODEL:" in problem for problem in problems):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
