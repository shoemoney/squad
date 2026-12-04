#!/usr/bin/env python3
"""Strict output oracles for the installer matrix; no network or product imports."""
import argparse
from datetime import datetime
from pathlib import Path
import re

NUM = r"(?:0|[1-9][0-9]*)"
IDENT = r"[0-9A-Za-z-]+"
# Numeric prerelease identifiers cannot have leading zeroes (SemVer 2.0).
PRE = rf"(?:{NUM}|[0-9]*[A-Za-z-][0-9A-Za-z-]*)"
SEMVER = rf"{NUM}\.{NUM}\.{NUM}(?:-{PRE}(?:\.{PRE})*)?(?:\+{IDENT}(?:\.{IDENT})*)?"
VERSION = re.compile(
    rf"squad (?P<version>{SEMVER})(?: \(commit (?P<commit>[0-9a-f]{{40}}|unknown); "
    r"built (?P<date>[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z|[0-9]+ UTC Unix seconds|unknown); "
    r"target (?P<target>[A-Za-z0-9_]+(?:-[A-Za-z0-9_]+)+)\))?"
)
MUSL_REFUSAL = """This looks like a musl system (for example Alpine). The Squad release is built
for glibc and will not run here, so it was not installed.

There is no verified musl build; Linux ARM64 and musl are planned for 2.0.
A — Use a supported glibc distribution (recommended).
B — Advanced manual source compilation is unverified; check prerequisites:
    https://github.com/shoemoney/squad/blob/main/docs/install.md#from-source
C — Cancel; nothing installed."""


def version_matches(output, tag):
    expected = tag.removeprefix("v")
    match = VERSION.fullmatch(output.rstrip("\n"))
    if not match or match["version"] != expected:
        return False
    date = match["date"]
    if date and "T" in date and date.endswith("Z"):
        try:
            datetime.strptime(date, "%Y-%m-%dT%H:%M:%SZ")
        except ValueError:
            return False
    return True


def clean_musl_refusal(output, returncode):
    # Require the actual refusal, including its recommended recovery and exit.
    # A package-manager failure mentioning musl is not an installer refusal.
    return returncode == 1 and ("\n" + MUSL_REFUSAL + "\n") in ("\n" + output + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    version = sub.add_parser("version")
    version.add_argument("tag")
    version.add_argument("output")
    refusal = sub.add_parser("musl-refusal")
    refusal.add_argument("returncode", type=int)
    refusal.add_argument("log", type=Path)
    args = parser.parse_args()
    if args.command == "version":
        ok = version_matches(args.output, args.tag)
    else:
        ok = clean_musl_refusal(args.log.read_text(), args.returncode)
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
