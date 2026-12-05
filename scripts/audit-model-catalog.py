#!/usr/bin/env python3
"""Audit public metadata; optionally regenerate the existing release snapshot.

No credentials or generation requests. New IDs never acquire qualification.
"""
import argparse
import json
from pathlib import Path
import urllib.request
import urllib.error
from urllib.parse import quote
from datetime import datetime, timezone

ROOT = Path(__file__).resolve().parent.parent
FIELDS = ("pricing", "context_length", "top_provider", "supported_parameters")


def endpoint_filename(model_id):
    return "endpoint-" + quote(model_id, safe="") + ".json"


def read_capture(raw):
    path = raw / "capture.json"
    return json.loads(path.read_text()) if path.exists() else {}


def endpoint_path(raw, capture, model_id):
    mapping = capture.get("endpoint_files")
    if mapping is None:
        return raw / (model_id.replace("/", "__") + ".json")
    filename = mapping[model_id]
    if filename != endpoint_filename(model_id):
        raise ValueError(f"invalid endpoint filename for {model_id}")
    return raw / filename


def validate_capture(capture):
    stamp = datetime.fromisoformat(capture["captured_utc"])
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


def audit(raw, write=False):
    capture = read_capture(raw)
    if write:
        validate_capture(capture)
    snapshot = ROOT / "crates/squad-agents/src/catalog/builtin-models.json"
    hints_path = ROOT / "catalog.json"
    old = json.loads(snapshot.read_text())
    hints = json.loads(hints_path.read_text())
    baseline_path = ROOT / "catalog-baseline.json"
    baseline = json.loads(baseline_path.read_text()) if baseline_path.exists() else {}
    observed = {}
    live = {m["id"]: m for m in json.loads((raw / "models.json").read_text())["data"]}
    previous = {m["id"]: m for m in old["data"]}
    rows, refreshed, problems = [], [], []
    counts = dict(unchanged=0, price_changed=0, capability_changed=0, gone=0, no_longer_free=0)
    for mid in dict.fromkeys([*hints["models"], *previous]):
        before = baseline.get(mid, {}).get("metadata") or previous.get(mid)
        now = live.get(mid)
        endpoints = json.loads(endpoint_path(raw, capture, mid).read_text()).get("data", {}).get("endpoints", [])
        operational = sum(e.get("status") == 0 for e in endpoints)
        verdict = []
        if now is None:
            counts["gone"] += 1
            verdict.append("gone")
        else:
            if before and before.get("pricing") != now.get("pricing"):
                counts["price_changed"] += 1
                verdict.append("price changed")
            if before and any(before.get(k) != now.get(k) for k in FIELDS[1:]):
                counts["capability_changed"] += 1
                verdict.append("capability changed (includes previously unrecorded limits)")
            if mid.endswith(":free") and any(float(now["pricing"].get(k, 0)) != 0 for k in ("prompt", "completion")):
                counts["no_longer_free"] += 1
                verdict.append("no longer free")
            if not endpoints:
                verdict.append("no provider endpoints")
            elif not operational:
                verdict.append("no operational provider endpoints")
            if now.get("expiration_date"):
                verdict.append("expires " + now["expiration_date"])
        unavailable = now is None or not operational or "no longer free" in verdict
        if unavailable and mid in hints["models"]:
            hints["models"][mid]["hidden"] = True
        if mid in previous and now and not unavailable:
            refreshed.append({k: now[k] for k in ("id", "name", *FIELDS) if k in now})
        metadata = {k: now.get(k) for k in (*FIELDS, "expiration_date")} if now else None
        if metadata:
            metadata["supported_parameters"] = sorted(metadata.get("supported_parameters") or [])
        conditions = [v for v in verdict if v in ("gone", "no provider endpoints", "no operational provider endpoints", "no longer free") or v.startswith("expires ")]
        observed[mid] = {"metadata": metadata, "conditions": conditions}
        changed = drift(baseline[mid], observed[mid]) if mid in baseline else verdict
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
    report = "# OpenRouter release catalog audit\n\n"
    if captured := capture.get("captured_utc"):
        report += f"Captured {captured}. See [capture manifest](raw/capture.json).\n\n"
    report += f"{len(hints['models'])} curated hints and {len(previous)} snapshot rows. Numeric and availability baselines cover {len(observed)} IDs. Counts overlap: " + json.dumps(counts) + ".\n\n"
    report += "| ID | Shipped metadata | Live metadata | Verdict |\n|---|---|---|---|\n" + "\n".join(rows)
    findings = "\n".join("- " + p for p in sorted(problems, key=lambda p: ("gone" not in p, p)))
    report += "\n\n## Problems\n\n" + (findings or "No metadata drift.") + "\n"
    (raw.parent / "report.md").write_text(report)
    return problems


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--raw", type=Path, required=True)
    parser.add_argument("--fetch", action="store_true")
    parser.add_argument("--write", action="store_true")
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
        ids = dict.fromkeys([*hints, *(m["id"] for m in snapshot["data"])])
        files = {mid: endpoint_filename(mid) for mid in ids}
        for mid, filename in files.items():
            get("https://openrouter.ai/api/v1/models/" + mid + "/endpoints", args.raw / filename)
        capture = {"captured_utc": datetime.now(timezone.utc).isoformat(), "endpoint_files": files}
        (args.raw / "capture.json").write_text(json.dumps(capture, indent=2) + "\n")
    problems = audit(args.raw, args.write)
    print("\n".join(problems) or "No metadata drift.")
    if problems and not args.write:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
