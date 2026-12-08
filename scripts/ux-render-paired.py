#!/usr/bin/env python3
"""Run prebuilt before/after render fixtures on one P-core; wrap in ux-speed.sh."""
import argparse
import os
import subprocess

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("before")
parser.add_argument("after")
parser.add_argument("--cpu", default="8")
args = parser.parse_args()
for variant in ("before", "after"):
    print("variant=" + variant, flush=True)
    environment = os.environ.copy()
    environment.pop("RENDER_ENFORCE", None)
    if variant == "after":
        environment["RENDER_ENFORCE"] = "1"
    subprocess.run(
        ["taskset", "-c", args.cpu, getattr(args, variant)],
        env=environment,
        check=True,
    )
