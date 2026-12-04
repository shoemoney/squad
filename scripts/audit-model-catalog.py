#!/usr/bin/env python3
"""Audit public metadata; optionally regenerate the existing release snapshot.

No credentials or generation requests. New IDs never acquire qualification.
"""
import argparse
import json
from pathlib import Path
import urllib.request
import urllib.error

ROOT = Path(__file__).resolve().parent.parent
FIELDS = ("pricing", "context_length", "top_provider", "supported_parameters")


def audit(raw, write=False):
    snapshot = ROOT / "crates/squad-agents/src/catalog/builtin-models.json"
    hints_path = ROOT / "catalog.json"
    shipped_path = raw / "shipped-models.json"
    hints_saved = raw / "shipped-hints.json"
    old = json.loads((shipped_path if shipped_path.exists() else snapshot).read_text())
    hints = json.loads((hints_saved if hints_saved.exists() else hints_path).read_text())
    live = {m["id"]: m for m in json.loads((raw / "models.json").read_text())["data"]}
    previous = {m["id"]: m for m in old["data"]}
    rows, refreshed, problems = [], [], []
    counts = dict(unchanged=0, price_changed=0, capability_changed=0, gone=0, no_longer_free=0)
    for mid in dict.fromkeys([*hints["models"], *previous]):
        before, now = previous.get(mid), live.get(mid)
        endpoints = json.loads((raw / (mid.replace("/", "__") + ".json")).read_text()).get("data", {}).get("endpoints", [])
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
        if before and now and not unavailable:
            refreshed.append({k: now[k] for k in ("id", "name", *FIELDS) if k in now})
        if not verdict:
            counts["unchanged"] += 1
        else:
            problems.append(mid + ": " + "; ".join(verdict))
        def summary(m, missing):
            if not m:
                return missing
            return json.dumps({k: m.get(k) for k in FIELDS} | {"expiry": m.get("expiration_date")}, separators=(",", ":"))
        verdict_text = ", ".join(verdict) or "unchanged"
        rows.append(f"| `{mid}` | {summary(before, 'not recorded')} | {summary(now, 'absent')}; providers={len(endpoints)}, operational={operational} | {verdict_text} |")
    if write:
        snapshot.write_text(json.dumps({"data": refreshed}, indent=2) + "\n")
        encoded = json.dumps(hints, indent=2, ensure_ascii=False) + "\n"
        hints_path.write_text(encoded)
        (snapshot.parent / "builtin-catalog.json").write_text(encoded)
    report = "# OpenRouter release catalog audit\n\nBase: `c1d41a628747342522c37f8ba848c43489e10df2` (`origin/release-1.0.0`). Branch: `fix/v1.0.0-catalog-refresh`. Capture time: raw/capture.json.\n\n"
    report += "34 curated hints and 22 snapshot rows form 38 distinct shipped IDs. Hints do not record prices or limits. Counts overlap: " + json.dumps(counts) + ".\n\n"
    report += "| ID | Shipped metadata | Live metadata | Verdict |\n|---|---|---|---|\n" + "\n".join(rows)
    report += "\n\n## Problems\n\n" + "\n".join("- " + p for p in sorted(problems, key=lambda p: ("gone" not in p, p))) + "\n"
    (raw.parent / "report.md").write_text(report)
    return problems


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--raw", type=Path, required=True)
    parser.add_argument("--fetch", action="store_true")
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    args.raw.mkdir(parents=True, exist_ok=True)
    if args.fetch:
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
        for mid in dict.fromkeys([*hints, *(m["id"] for m in snapshot["data"])]):
            get("https://openrouter.ai/api/v1/models/" + mid + "/endpoints", args.raw / (mid.replace("/", "__") + ".json"))
    problems = audit(args.raw, args.write)
    print("\n".join(problems) or "No metadata drift.")
    if problems and not args.write:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
