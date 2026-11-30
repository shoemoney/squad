#!/usr/bin/env python3
"""Offline check that installer guidance never pins a stale release."""
import re
from pathlib import Path
text = (Path(__file__).resolve().parent.parent / "install.sh").read_text()
assert not re.search(r"v\d+\.\d+\.\d+", text), "installer guidance names a stale release"
assert "--version TAG" in text
