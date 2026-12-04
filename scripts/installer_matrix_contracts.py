#!/usr/bin/env python3
"""Strict output oracles for the installer matrix; no network or product imports."""
import argparse
from functools import partial
import hashlib
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import json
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


def version_matches(output, tag, target):
    expected = tag.removeprefix("v")
    match = VERSION.fullmatch(output.rstrip("\n"))
    if not match or match["version"] != expected:
        return False
    if match["target"] is not None and match["target"] != target:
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


def doctor_missing_api_key(output, returncode):
    # Doctor emits this status only when the missing key is its sole failure.
    statuses = [line for line in output.splitlines() if line.startswith("SQUAD_DOCTOR_STATUS=")]
    return returncode == 1 and statuses == ["SQUAD_DOCTOR_STATUS=missing_api_key"]


def archive_digest(path):
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for block in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def pin_archives(directory):
    pins = {}
    for archive in sorted(directory.glob("*.tar.xz")):
        digest = archive_digest(archive)
        sidecar_path = archive.with_name(archive.name + ".sha256")
        sidecar = sidecar_path.read_text().split()
        if not sidecar or not re.fullmatch(r"[0-9a-fA-F]{64}", sidecar[0]):
            raise ValueError(f"Invalid sidecar for {archive.name}")
        if sidecar[0].lower() != digest:
            raise ValueError(f"Archive/sidecar mismatch: {archive.name}")
        pins[archive.name] = {"sha256": digest, "sidecar_sha256": archive_digest(sidecar_path)}
    if not pins:
        raise ValueError("No archive bytes were captured")
    return pins


def remeasure_archives(directory, pins):
    return pin_archives(directory) == pins


def serve(directory, bind, port, ready):
    # Bind once, then publish the actual port. A failed bind cannot impersonate
    # readiness through an unrelated process already listening on the port.
    with ThreadingHTTPServer((bind, port), partial(SimpleHTTPRequestHandler, directory=str(directory))) as server:
        ready.write_text(str(server.server_address[1]) + "\n")
        server.serve_forever()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    version = sub.add_parser("version")
    version.add_argument("tag")
    version.add_argument("target")
    version.add_argument("output")
    refusal = sub.add_parser("musl-refusal")
    refusal.add_argument("returncode", type=int)
    refusal.add_argument("log", type=Path)
    doctor = sub.add_parser("doctor")
    doctor.add_argument("returncode", type=int)
    doctor.add_argument("log", type=Path)
    for command in ("pin", "remeasure"):
        archive = sub.add_parser(command)
        archive.add_argument("directory", type=Path)
        if command == "remeasure":
            archive.add_argument("pins", type=Path)
    digest = sub.add_parser("digest")
    digest.add_argument("pins", type=Path)
    digest.add_argument("archive")
    receipt = sub.add_parser("receipt")
    receipt.add_argument("expected")
    receipt.add_argument("path", type=Path)
    identity = sub.add_parser("identity")
    identity.add_argument("path", type=Path)
    server = sub.add_parser("serve")
    server.add_argument("directory", type=Path)
    server.add_argument("bind")
    server.add_argument("port", type=int)
    server.add_argument("ready", type=Path)
    args = parser.parse_args()
    if args.command == "serve":
        serve(args.directory, args.bind, args.port, args.ready)
        return 0
    if args.command == "pin":
        print(json.dumps(pin_archives(args.directory), sort_keys=True))
        return 0
    if args.command == "digest":
        print(json.loads(args.pins.read_text())[args.archive]["sha256"])
        return 0
    if args.command == "remeasure":
        return 0 if remeasure_archives(args.directory, json.loads(args.pins.read_text())) else 1
    if args.command == "identity":
        print(archive_digest(args.path))
        return 0
    if args.command == "receipt":
        return 0 if args.path.is_file() and args.path.read_text() == args.expected + "\n" else 1
    if args.command == "version":
        ok = version_matches(args.output, args.tag, args.target)
    elif args.command == "doctor":
        ok = doctor_missing_api_key(args.log.read_text(), args.returncode)
    else:
        ok = clean_musl_refusal(args.log.read_text(), args.returncode)
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
