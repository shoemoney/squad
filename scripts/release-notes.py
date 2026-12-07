#!/usr/bin/env python3
"""Print only the requested, nonempty CHANGELOG release section; fail before hosting."""
import re
import sys
from pathlib import Path


def release_notes(tag, changelog, manifest):
    if not re.fullmatch(r"v\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?", tag):
        raise ValueError("use a vMAJOR.MINOR.PATCH tag, optionally with a prerelease suffix")
    version = tag[1:]
    section = re.search(r"^\[workspace\.package\]\s*$(.*?)(?=^\[|\Z)", manifest, re.M | re.S)
    current = section and re.search(r'^version\s*=\s*"([^"]+)"', section[1], re.M)
    if not current or current[1] != version:
        raise ValueError(f"workspace version must equal {version}; bump manifests and lockfile first")
    headings = list(re.finditer(r"^## \[([^\]]+)\][^\n]*$", changelog, re.M))
    matches = [i for i, heading in enumerate(headings) if heading[1] == version]
    if len(matches) != 1:
        raise ValueError(f"expected exactly one CHANGELOG section for {version}")
    i = matches[0]
    end = headings[i + 1].start() if i + 1 < len(headings) else len(changelog)
    body = changelog[headings[i].end():end].strip()
    if not body:
        raise ValueError(f"CHANGELOG section for {version} is empty")
    return f"{headings[i][0]}\n\n{body}\n"


if __name__ == "__main__":
    try:
        if len(sys.argv) != 2:
            raise ValueError("usage: python3 scripts/release-notes.py vVERSION")
        root = Path(__file__).resolve().parents[1]
        print(release_notes(sys.argv[1], (root / "CHANGELOG.md").read_text(),
                            (root / "Cargo.toml").read_text()), end="")
    except (ValueError, OSError) as error:
        sys.exit(f"Release blocked: {error}. Fix the source and rerun; no release was created.")
