#!/usr/bin/env python3
"""Render the formula from the release version and downloaded build archives."""
import argparse
import hashlib
import os
from pathlib import Path
import re

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--rehearsal-target', choices=('aarch64-apple-darwin', 'x86_64-unknown-linux-gnu'),
                    help='render only this platform from real local archives; never publish this formula')
parser.add_argument('--artifacts-dir', type=Path)
parser.add_argument('--base-url', help='rehearsal archive mirror (no publication)')
args = parser.parse_args()
if (args.artifacts_dir or args.base_url) and not args.rehearsal_target:
    parser.error('artifact/mirror overrides require --rehearsal-target')
root = Path(__file__).resolve().parents[2]
# Release runners ship Python 3.10 (no tomllib), so read the version without it.
manifest = (root / "Cargo.toml").read_text()
section = re.search(r"^\[workspace\.package\]\s*$(.*?)(?=^\[|\Z)", manifest, re.M | re.S)
match = section and re.search(r'^version\s*=\s*"([^"]+)"', section.group(1), re.M)
if not match:
    raise SystemExit("workspace.package.version not found in Cargo.toml")
version = match.group(1)
values = {"VERSION": version, "TAG": os.environ.get("GITHUB_REF_NAME", f"v{version}")}
for target, placeholder in (
    ("aarch64-apple-darwin", "SHA256_MACOS_ARM64"),
    ("x86_64-unknown-linux-gnu", "SHA256_LINUX_X64"),
):
    if args.rehearsal_target and target != args.rehearsal_target:
        continue
    archive = (args.artifacts_dir or root / "target" / "distrib") / f"squad-cli-{target}.tar.xz"
    # Missing archives fail the global build; never ship guessed checksums.
    digest = hashlib.sha256()
    with archive.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1 << 20), b""):
            digest.update(chunk)
    values[placeholder] = digest.hexdigest()
formula = (root / "dist/homebrew/squad.rb").read_text()
if args.rehearsal_target:
    # Omit the unsupported platform rather than inventing a checksum for it.
    omit = 'on_linux' if args.rehearsal_target == 'aarch64-apple-darwin' else 'on_macos'
    formula = re.sub(r'^  ' + omit + r' do\n.*?^  end\n', '', formula, flags=re.M | re.S)
    formula = re.sub(r'\n{3,}', '\n\n', formula)
    formula = '# LOCAL REHEARSAL ONLY: one platform; do not publish.\n' + formula
    if args.base_url:
        formula = formula.replace('https://github.com/shoemoney/squad/releases/download/@TAG@', args.base_url.rstrip('/'))
for placeholder, value in values.items():
    formula = formula.replace(f"@{placeholder}@", value)
if re.search(r"@[A-Z0-9_]+@", formula):
    raise SystemExit("unfilled Homebrew formula placeholder")
output = root / "target" / "homebrew" / "squad.rb"
output.parent.mkdir(parents=True, exist_ok=True)
output.write_text(formula)
print(output)
