#!/usr/bin/env python3
"""Compare a saved public OpenRouter response with repo presentation hints. No HTTP."""
import argparse
import copy
import difflib
import json
import re
from decimal import Decimal, InvalidOperation
from pathlib import Path


def free_tool_ids(response):
    if not isinstance(response, dict) or not isinstance(response.get("data"), list):
        raise ValueError("expected models data array")
    ids = []
    for model in response["data"]:
        prices = model.get("pricing", {})
        try:
            free = all(
                Decimal(str(prices.get(key, "NaN"))) == 0
                and not str(prices.get(key, "")).startswith("-")
                for key in set(prices) | {"prompt", "completion"}
            )
        except (InvalidOperation, ValueError):
            free = False
        model_id = model.get("id", "")
        if (free and "tools" in model.get("supported_parameters", [])
                and re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._:/+-]{0,255}", model_id)
                and model_id not in ids):
            ids.append(model_id)
    return ids


def compare(catalog, response, max_missing=3):
    if catalog.get("schema_version") != 1:
        raise ValueError("unsupported catalog schema")
    updated = copy.deepcopy(catalog)
    hints = updated["models"]
    ids = free_tool_ids(response)
    added = [model_id for model_id in ids if model_id not in hints]
    # The endpoint controls availability, never ownership of curated opinions.
    present = {model.get("id") for model in response["data"]}
    gone = [model_id for model_id in hints
            if model_id not in present and not hints[model_id].get("hidden", False)]
    if len(gone) > max_missing:
        raise ValueError(f"{len(gone)} curated IDs vanished upstream (limit {max_missing}); "
                         "refusing to write. Review the saved response and rerun locally "
                         "with --max-missing only after checking each missing ID: "
                         + ", ".join(gone))
    for model_id in added:
        hints[model_id] = {"note": "Needs a note: newly discovered free tool-capable model."}
    if len(hints) > 512:
        raise ValueError("current free model catalog exceeds the client 512-entry limit; review before publishing")
    return updated, added, gone


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--models", type=Path, required=True)
    parser.add_argument("--catalog", type=Path, default=Path("catalog.json"))
    parser.add_argument("--write", action="store_true", help="write catalog only when changed")
    parser.add_argument("--body", type=Path, help="write a pull request body")
    parser.add_argument("--max-missing", type=int, default=3,
                        help="stop before writing if more IDs vanished (default: 3); never deletes entries")
    args = parser.parse_args()
    if args.max_missing < 0:
        parser.error("--max-missing must be nonnegative")
    before = args.catalog.read_text()
    if args.models.stat().st_size > 8 * 1024 * 1024:
        raise ValueError("models response too large")
    updated, added, gone = compare(json.loads(before), json.loads(args.models.read_text()), args.max_missing)
    if not added and not gone:
        print("No catalog changes.")
        return
    after = json.dumps(updated, indent=2, ensure_ascii=False) + "\n"
    print("".join(difflib.unified_diff(before.splitlines(True), after.splitlines(True),
                                      fromfile="a/catalog.json", tofile="b/catalog.json")), end="")
    if args.write:
        args.catalog.write_text(after)
    if args.body:
        body = ("OpenRouter's public models endpoint was compared with the curated catalog.\n\n"
                "All existing entries, notes, proof and intentional hides are preserved. "
                "New free tool-capable models are flagged **Needs a note** for review.\n\n")
        body += "Added:\n" + ("\n".join(f"- `{value}`" for value in added) or "- None")
        body += "\n\n## Proposed removals — review separately (NOT applied)\n\n"
        body += "These exact IDs vanished upstream. Paid/non-tool models still present are retained without a removal proposal.\n\n"
        body += ("\n".join(f"- `{value}`" for value in gone) or "- None") + "\n"
        args.body.write_text(body)


if __name__ == "__main__":
    main()
