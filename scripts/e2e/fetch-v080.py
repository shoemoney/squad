#!/usr/bin/env python3
"""Fetch and verify the immutable v0.8.0 release used by the migration gate."""
import hashlib
import json
from pathlib import Path
import platform
import subprocess
import sys
import tarfile

ASSETS = {
    ("Darwin", "arm64"): ("squad-cli-aarch64-apple-darwin", "2157d7904602f2bdef5b635f3b28cdc4be668e60a0deaf486e219861db38f1f5"),
    ("Linux", "x86_64"): ("squad-cli-x86_64-unknown-linux-gnu", "bac8a817a482479c25ea38bba83435bfbaec30c964dda83e84458394aa1d03e1"),
}


def main():
    if len(sys.argv) != 2:
        raise SystemExit("usage: fetch-v080.py CACHE_DIRECTORY")
    name, expected = ASSETS[(platform.system(), platform.machine())]
    root = Path(sys.argv[1]).resolve()
    root.mkdir(parents=True, exist_ok=True)
    archive = root / (name + ".tar.xz")
    checksum = root / (archive.name + ".sha256")
    if not archive.exists() or not checksum.exists():
        subprocess.run(["gh", "release", "download", "v0.8.0", "--repo", "shoemoney/squad",
                        "--pattern", archive.name, "--pattern", checksum.name,
                        "--dir", str(root), "--clobber"], check=True)
    actual = hashlib.sha256(archive.read_bytes()).hexdigest()
    if actual != expected or checksum.read_text().split()[0] != expected:
        raise SystemExit("v0.8.0 release checksum mismatch")
    with tarfile.open(archive) as bundle:
        members = [m for m in bundle.getmembers() if m.name == name + "/squad"]
        if len(members) != 1 or not members[0].isfile():
            raise SystemExit("release executable missing or unsafe archive entry")
        binary = root / name / "squad"
        binary.parent.mkdir(exist_ok=True)
        with bundle.extractfile(members[0]) as source:
            binary.write_bytes(source.read())
        binary.chmod(0o700)
    version = subprocess.run([str(binary), "--version"], check=True, capture_output=True,
                             text=True, cwd=root, env={"PATH": "/usr/bin:/bin"}).stdout.strip()
    if version != "squad 0.8.0":
        raise SystemExit("release executable reports an unexpected version")
    (binary.parent / "verified-release.json").write_text(json.dumps({
        "version": "v0.8.0", "asset": archive.name, "archive_sha256": actual,
        "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
        "source": "https://github.com/shoemoney/squad/releases/tag/v0.8.0",
    }, indent=2) + "\n")
    print(binary)


if __name__ == "__main__":
    main()
