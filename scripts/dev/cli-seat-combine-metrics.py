#!/usr/bin/env python3
"""Re-derive native combine counts from a saved PRD, without a model call."""
import argparse
import json
import re
from pathlib import Path


def metrics(prd):
    return {
        "sections": len(re.findall(r"^## [0-9]+\. .+", prd, re.MULTILINE)),
        "prd_words": len(prd.split()),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    args = parser.parse_args()
    path = args.directory / "native-combine.json"
    summary = json.loads(path.read_text())
    summary.update(metrics((args.directory / "native-combine-prd.md").read_text()))
    path.write_text(json.dumps(summary, indent=2, sort_keys=True) + "\n")
    print(json.dumps({k: summary[k] for k in ("sections", "prd_words")}))


if __name__ == "__main__":
    main()
