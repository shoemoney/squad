#!/usr/bin/env python3
"""Export a committed validation source tree without inspecting dotenv contents; retain the required tracked example."""
import pathlib
import subprocess
import sys
import tarfile
import tempfile

repo, commit, destination = sys.argv[1:]
dest = pathlib.Path(destination)
assert not dest.exists(), f"Refusing to reuse {dest}"
paths = subprocess.check_output(
    ["git", "-C", repo, "ls-tree", "-rz", "--name-only", commit]
).decode().rstrip("\0").split("\0")
allowed = {p for p in paths if p in {".env.example", ".env.example.free"} or not any(c.startswith(".env") for c in pathlib.PurePosixPath(p).parts)}
prefixes = []

def select(prefix, members):
    if not any(p in allowed for p in members):
        return
    if all(p in allowed for p in members):
        prefixes.append(prefix)
        return
    groups = {}
    for p in members:
        suffix = p[len(prefix) + 1:] if prefix else p
        child = suffix.split("/", 1)[0]
        key = prefix + "/" + child if prefix else child
        groups.setdefault(key, []).append(p)
    for key, values in groups.items():
        if key in values:
            if key in allowed:
                prefixes.append(key)
        else:
            select(key, values)

for top in sorted({p.split("/", 1)[0] for p in paths}):
    select(top, [p for p in paths if p == top or p.startswith(top + "/")])
assert {p for p in paths if any(p == x or p.startswith(x + "/") for x in prefixes)} == allowed
with tempfile.TemporaryDirectory(prefix="squad-source-export-") as temp:
    archive = pathlib.Path(temp) / "source.tar"
    subprocess.run(["git", "-C", repo, "--literal-pathspecs", "archive", "--format=tar", "--output=" + str(archive), commit, "--", *prefixes], check=True)
    dest.mkdir(parents=True)
    with tarfile.open(archive) as data:
        data.extractall(dest, filter="data")
assert not any(p.name.startswith(".env") and p not in {dest / ".env.example", dest / ".env.example.free"} for p in dest.rglob("*"))
print(f"Exported {len(allowed)} committed paths to {dest}")
