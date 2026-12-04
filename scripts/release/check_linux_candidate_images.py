#!/usr/bin/env python3
"""Qualify the local v1.0.0 Linux archive in eight pinned disposable images."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import uuid

from archive_snapshot import ArchiveSnapshot

ROOT = Path(__file__).resolve().parents[2]
TARGET = "x86_64-unknown-linux-gnu"
IMAGES = {
    "debian-stable": ("debian", "apt"),
    "ubuntu-24.04": ("ubuntu", "apt"),
    "fedora": ("fedora", "dnf"),
    "ubuntu-22.04": ("ubuntu", "apt"),
    "rockylinux-10": ("rockylinux", "dnf"),
    "opensuse-tumbleweed": ("opensuse/tumbleweed", "zypper"),
    "archlinux": ("archlinux", "pacman"),
    "alpine": ("alpine", "apk"),
}
BOOTSTRAP = {
    "apt": "apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq bash curl ca-certificates tar xz-utils python3",
    "dnf": "dnf install -y --allowerasing bash curl ca-certificates tar xz python3",
    "zypper": "zypper --non-interactive install bash curl ca-certificates tar xz python3",
    "pacman": "pacman -Syu --noconfirm bash curl ca-certificates tar xz python",
    "apk": "apk add --no-cache bash curl ca-certificates xz python3",
}
# The glibc Linux product smoke is the installed --version from the standalone
# checker. The Alpine probe must run the actual installer and make no requests.
ALPINE_PROBE = r"""
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import subprocess
import sys
from threading import Thread

sys.path.insert(0, '/input/scripts')
from installer_matrix_contracts import clean_musl_refusal

class NoFetch(BaseHTTPRequestHandler):
    hits = []
    def do_GET(self):
        self.hits.append(self.path)
        self.send_error(404)
    do_HEAD = do_GET

def inventory():
    roots = [Path('/work'), Path('/tmp'), Path('/var/tmp'), Path('/dev/shm')]
    rows = {}
    for root in roots:
        if not root.is_dir():
            raise RuntimeError(f'missing audit root {root}')
        for path in root.rglob('*'):
            stat = path.lstat()
            payload = None
            if path.is_symlink():
                payload = str(path.readlink())
            elif path.is_file():
                payload = hashlib.sha256(path.read_bytes()).hexdigest()
            rows[str(path)] = (stat.st_mode, stat.st_uid, stat.st_gid, payload)
    return rows

with ThreadingHTTPServer(('127.0.0.1', 0), NoFetch) as server:
    thread = Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        before = inventory()
        result = subprocess.run(
            ['/bin/bash', '/input/install.sh', '--version', 'v1.0.0'],
            env={'PATH': '/usr/bin:/bin', 'HOME': '/work', 'TMPDIR': '/tmp',
                 'SQUAD_BASE_URL': f'http://127.0.0.1:{server.server_port}',
                 'SQUAD_EXPECTED_ARCHIVE_SHA256': sys.argv[1],
                 'SQUAD_INSTALL_RECEIPT': '/work/archive-receipt'},
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=120,
        )
        print(result.stdout, end='')
        print(f'installer exit={result.returncode}, mirror requests={NoFetch.hits}')
        if not clean_musl_refusal(result.stdout, result.returncode):
            raise RuntimeError('expected exact musl refusal')
        if inventory() != before or NoFetch.hits:
            raise RuntimeError('musl refusal attempted fetch or changed owned state')
    finally:
        server.shutdown()
        thread.join()
"""


def image_pins(path):
    pins = json.loads(path.read_text())
    if not isinstance(pins, dict) or set(pins) != set(IMAGES):
        raise ValueError("image pin file must contain exactly these keys: " + ", ".join(IMAGES))
    for name, (repo, _) in IMAGES.items():
        repo_pattern = (r"(?:library/)?" if "/" not in repo else "") + re.escape(repo)
        if repo == "rockylinux":
            repo_pattern = r"(?:(?:library/)?rockylinux|rockylinux/rockylinux)"
        if not isinstance(pins[name], str) or not re.fullmatch(
            r"(?:docker\.io/)?" + repo_pattern + r"@sha256:[0-9a-f]{64}",
            pins[name],
        ):
            raise ValueError(f"{name} needs the locally available {repo}@sha256:<digest> image")
    if len(set(pins.values())) != len(pins):
        raise ValueError("each named image needs its own digest reference")
    return pins


def docker(*args, log=None, timeout=1200):
    return subprocess.run(["docker", *args], text=True, stdout=log,
                          stderr=subprocess.STDOUT if log else None, timeout=timeout)


def run_image(label, image, bootstrap, staging, archive, inventory, source, report):
    log_path = report / (label + ".log")
    row = {"image": image, "status": "FAIL", "log": log_path.name}
    name = "squad-candidate-" + uuid.uuid4().hex
    with log_path.open("w") as log:
        launched = False
        try:
            launched = True
            result = docker("run", "-d", "--pull", "never", "--platform", "linux/amd64",
                            "--network", "bridge", "--name", name, "--cpus", "2", "--memory", "4g",
                            "--mount", f"type=bind,source={staging / 'input'},target=/input,readonly",
                            "--mount", f"type=bind,source={staging / 'artifacts'},target=/artifacts,readonly",
                            image, "sleep", "infinity", log=log)
            if result.returncode:
                raise RuntimeError("could not start pinned image")
            inspected = docker("inspect", "--format", "{{.Image}}", name, log=subprocess.PIPE)
            if inspected.returncode or not re.fullmatch(r"sha256:[0-9a-f]{64}", inspected.stdout.strip()):
                raise RuntimeError("could not confirm container image ID")
            row["image_id"] = inspected.stdout.strip()
            setup = BOOTSTRAP[bootstrap] + " && mkdir /work && chown 1000:1000 /work && cat /etc/os-release"
            if docker("exec", name, "sh", "-ec", setup, log=log).returncode:
                raise RuntimeError("container provisioning failed")
            if label.startswith("ubuntu-") or label == "rockylinux-10":
                release = label.split("-", 1)[1]
                if docker("exec", name, "grep", "-Eq", f'^VERSION_ID="?{re.escape(release)}(\\.[0-9]+)?"?$',
                          "/etc/os-release", log=log).returncode:
                    raise RuntimeError("container OS version does not match its campaign label")
            user = ("exec", "--user", "1000:1000", "--workdir", "/work", name,
                    "env", "-i", "HOME=/work", "PATH=/usr/bin:/bin", "PYTHONDONTWRITEBYTECODE=1")
            if bootstrap == "apk":
                if docker(*user, "python3", "-c", ALPINE_PROBE, archive.sha256, log=log).returncode:
                    raise RuntimeError("Alpine refusal proof failed")
                row["observed"] = "exact musl refusal before fetch; owned state unchanged"
            else:
                cmd = ("python3", "/input/scripts/release/check_installer_archive.py",
                       "--artifacts-dir", "/artifacts", "--inventory-pin", f"/input/{inventory}",
                       "--tag", "v1.0.0", "--target", TARGET, "--source-commit", source,
                       "--report", "/work/receipt")
                status = docker(*user, *cmd, log=log).returncode
                receipt_path = report / (label + "-receipt")
                if docker("cp", name + ":/work/receipt", str(receipt_path), log=log).returncode or status:
                    raise RuntimeError("standalone install proof failed")
                receipt = json.loads((receipt_path / "receipt.json").read_text())
                if (receipt.get("status") != "PASS" or
                   any(receipt.get(field) != archive.sha256 for field in
                       ("archive_sha256", "installer_archive_sha256", "archive_sha256_after"))):
                    raise RuntimeError("standalone receipt does not bind the installed archive")
                row["observed"] = receipt["version"]
                row["installed_archive_sha256"] = receipt["installer_archive_sha256"]
            row["status"] = "PASS"
        except (OSError, ValueError, KeyError, RuntimeError, subprocess.TimeoutExpired) as error:
            row["error"] = str(error)
        finally:
            if launched:
                # A failed start can leave a created container. Probe only our
                # private name, including on bootstrap or smoke failure.
                try:
                    removal = docker("rm", "-f", name, log=subprocess.PIPE, timeout=30)
                    if removal.returncode and "No such container" not in removal.stdout:
                        raise RuntimeError(removal.stdout.strip())
                except (OSError, RuntimeError, subprocess.TimeoutExpired) as error:
                    row["status"] = "FAIL"
                    row["cleanup_error"] = f"retry docker rm -f {name}: {error}"
    return row


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ("artifacts-dir", "inventory-pin", "images", "report"):
        parser.add_argument("--" + arg, type=Path, required=True)
    parser.add_argument("--source-commit", required=True)
    args = parser.parse_args()
    if not re.fullmatch("[0-9a-f]{40}", args.source_commit):
        parser.error("use the full clean trunk candidate commit")
    try:
        pins = image_pins(args.images)
        archive_name = "squad-cli-" + TARGET + ".tar.xz"
        snapshot = ArchiveSnapshot(args.artifacts_dir.resolve() / archive_name)
        inventory = args.inventory_pin.read_bytes()
        args.report.mkdir(parents=True, exist_ok=False)
    except (OSError, ValueError, RuntimeError) as error:
        parser.error(str(error))
    summary = {"archive": archive_name, "archive_sha256": snapshot.sha256,
               "source_commit": args.source_commit, "tag": "v1.0.0",
               "inventory_sha256": hashlib.sha256(inventory).hexdigest(), "rows": {}}
    try:
        with tempfile.TemporaryDirectory(prefix="squad-candidate-") as directory:
            staging = Path(directory)
            artifacts = staging / "artifacts"
            artifacts.mkdir()
            (artifacts / archive_name).write_bytes(snapshot.body)
            (artifacts / (archive_name + ".sha256")).write_bytes(snapshot.sidecar_body)
            inputs = staging / "input"
            (inputs / "scripts/release").mkdir(parents=True)
            (inputs / "candidate-inventory.json").write_bytes(inventory)
            for relative in ("install.sh", "scripts/installer_matrix_contracts.py",
                             "scripts/release/check_installer_archive.py", "scripts/release/archive_snapshot.py",
                             "scripts/release/verify_release.py"):
                shutil.copyfile(ROOT / relative, inputs / relative)
            for label, (_, bootstrap) in IMAGES.items():
                row = run_image(label, pins[label], bootstrap, staging, snapshot,
                                "candidate-inventory.json", args.source_commit, args.report)
                summary["rows"][label] = row
                print(f"{row['status']}  {label}  {pins[label]}", flush=True)
        summary["archive_sha256_after"] = snapshot.recheck()
        if args.inventory_pin.read_bytes() != inventory:
            raise RuntimeError("source inventory pin changed during campaign")
    except (OSError, RuntimeError, ValueError, subprocess.TimeoutExpired) as error:
        summary["error"] = str(error)
    for label in IMAGES:
        if label not in summary["rows"]:
            summary["rows"][label] = {"status": "NOT_RUN", "image": pins[label]}
            print(f"NOT_RUN  {label}  {pins[label]}")
    success = "error" not in summary and all(row["status"] == "PASS" for row in summary["rows"].values())
    summary["status"] = "PASS" if success else "FAIL"
    (args.report / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(f"{summary['status']}  {args.report / 'summary.json'}")
    if not success:
        print("A — Inspect the failed or missing image logs and rerun into a new report directory (recommended). B — Cancel.")
    return 0 if success else 1


if __name__ == "__main__":
    raise SystemExit(main())
