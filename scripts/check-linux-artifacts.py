#!/usr/bin/env python3
"""Reject Linux release archives whose ELF ABI violates installer promises."""
import argparse
from pathlib import Path
import re
import subprocess
import tarfile
import tempfile


def check(binary, target):
    def readelf(*args):
        return subprocess.check_output(["readelf", *args, str(binary)], text=True)

    header = readelf("-h")
    machine = "AArch64" if target.startswith("aarch64-") else "Advanced Micro Devices X86-64"
    if machine not in header:
        raise ValueError(f"{target}: unexpected ELF machine")
    dynamic = readelf("-d")
    if target.endswith("-musl"):
        if "NEEDED" in dynamic or "INTERP" in readelf("-l"):
            raise ValueError(f"{target}: musl release must be fully static")
        print(f"{target}: static ELF, no interpreter or shared dependencies")
    else:
        versions = [tuple(map(int, v.split("."))) for v in re.findall(r"GLIBC_([0-9]+\.[0-9]+)", readelf("--version-info"))]
        if not versions:
            raise ValueError(f"{target}: no glibc symbol versions found")
        floor = (2, 28) if target.startswith("aarch64-") else (2, 35)
        actual = max(versions)
        if actual > floor:
            raise ValueError(f"{target}: requires glibc {actual}, advertised {floor}")
        print(f"{target}: maximum required GLIBC_{actual[0]}.{actual[1]}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("targets", nargs="+")
    parser.add_argument("--directory", type=Path, default=Path("target/distrib"))
    parser.add_argument("--binary", type=Path, help="Check one unpackaged binary")
    args = parser.parse_args()
    for target in args.targets:
        if "-linux-" not in target:
            continue
        if args.binary:
            check(args.binary, target)
            continue
        stem = f"squad-cli-{target}"
        with tarfile.open(args.directory / f"{stem}.tar.xz", "r:xz") as archive:
            member = archive.getmember(f"{stem}/squad")
            if not member.isfile():
                raise ValueError(f"{target}: squad is not a regular file")
            with tempfile.TemporaryDirectory(prefix="squad-elf-") as tmp:
                binary = Path(tmp) / "squad"
                with archive.extractfile(member) as src, binary.open("wb") as dst:
                    dst.write(src.read())
                check(binary, target)


if __name__ == "__main__":
    main()
