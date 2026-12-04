#!/usr/bin/env python3
"""Offline stock-PATH smoke tests. Driver: Python 3.9+; product: system tools.

--seed-missing-tool proves the success oracle rejects an undeclared executable.
No host profiles, providers, compilation or network are used.
"""
import hashlib
import io
from pathlib import Path
import platform
import shlex
import shutil
import subprocess
import sys
import tarfile
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
STOCK = "/usr/bin:/bin:/usr/sbin:/sbin"
SEED = "--seed-missing-tool" in sys.argv
if SEED:
    sys.argv.remove("--seed-missing-tool")


class StockMachine(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="squad-stock-ci-")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.home = self.root / "home"
        self.home.mkdir()
        self.env = {"HOME": str(self.home), "PATH": STOCK, "TERM": "xterm-256color"}

    def run_script(self, path, *args, env=None, input=None):
        result = subprocess.run(["/bin/bash", str(path), *args], input=input,
                                cwd=self.home, env=env or self.env, text=True,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=20)
        self.assertNotIn("command not found", result.stdout, result.stdout)
        self.assertNotIn("Traceback", result.stdout, result.stdout)
        return result

    def test_native_tar_checksum_install_upgrade_pipe_uninstall(self):
        target = "aarch64-apple-darwin" if platform.system() == "Darwin" else "x86_64-unknown-linux-gnu"
        archive = self.root / ("squad-cli-" + target + ".tar.xz")
        payload = b"#!/bin/bash\nprintf 'squad 99.88.77\\n'\n"
        with tarfile.open(archive, "w:xz") as output:
            entry = tarfile.TarInfo("squad-cli-" + target + "/squad")
            entry.size = len(payload)
            entry.mode = 0o755
            output.addfile(entry, io.BytesIO(payload))
        sidecar = archive.with_name(archive.name + ".sha256")
        sidecar.write_text(hashlib.sha256(archive.read_bytes()).hexdigest() + "  " + archive.name + "\n")
        installer = self.root / "install.sh"
        source = (ROOT / "install.sh").read_text()
        # The stock tools are real, but libc loader presence is a fixture fact.
        # Isolate it from optional musl development packages on a glibc host.
        loaders = self.root / "lib"
        loaders.mkdir()
        self.assertEqual(source.count("/lib/ld-musl-*"), 1)
        source = source.replace("/lib/ld-musl-*", shlex.quote(str(loaders)) + "/ld-musl-*")
        if SEED:
            source = source.replace('main "$@"', 'squad_undeclared_tool --version\nmain "$@"')
        installer.write_text(source)
        env = dict(self.env, SQUAD_BASE_URL=self.root.as_uri(), SQUAD_VERSION="v99.88.77")
        dest = self.home / ".local/bin/squad"
        result = self.run_script(installer, "--dry-run", env=env)
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertFalse(dest.parent.exists(), result.stdout)
        for args in [(), (), ("--dry-run",)]:
            result = self.run_script(installer, *args, env=env)
            self.assertEqual(result.returncode, 0, result.stdout)
            self.assertTrue(dest.is_file(), result.stdout)
            self.assertEqual(list(dest.parent.iterdir()), [dest])
        result = self.run_script("/dev/stdin", "--dir", str(self.home / "piped"), env=env, input=source)
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertTrue((self.home / "piped/squad").is_file())
        result = self.run_script(installer, "--uninstall", env=env)
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertFalse(dest.exists())
        dest.write_bytes(payload)
        dest.chmod(0o755)
        archive.write_bytes(b"corrupt")
        result = self.run_script(installer, env=env)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("checksum mismatch", result.stdout)
        self.assertEqual(dest.read_bytes(), payload)
        self.assertEqual(list(dest.parent.iterdir()), [dest])

    def test_offline_room_bash32_full_launcher(self):
        # Substitute only the built Rust artifacts, never system utilities.
        repo = self.root / "checkout"
        (repo / "scripts").mkdir(parents=True)
        (repo / "target/debug/examples").mkdir(parents=True)
        launcher = repo / "scripts/offline-room.sh"
        shutil.copyfile(ROOT / "scripts/offline-room.sh", launcher)
        mock = repo / "target/debug/examples/mock_openrouter"
        mock.write_text("#!/bin/bash\ntrap 'exit 0' TERM INT\nprintf 'export SQUAD_DEBATE_CONFIRM_USD=100\\n'\nwhile :; do sleep 0.1; done\n")
        squad = repo / "target/debug/squad"
        squad.write_text("#!/bin/bash\n[ \"$SQUAD_DEBATE_CONFIRM_USD\" = 100 ] || exit 9\nprintf 'fixture app reached\\n'\n")
        for binary in (mock, squad):
            binary.chmod(0o755)
        result = self.run_script(launcher, "--run")
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertIn("fixture app reached", result.stdout)

    def test_user_entry_points_help_and_prerequisite_diagnostics(self):
        for script in ["install.sh", "setup.sh", "scripts/demo/preflight.sh", "scripts/demo/prepare-session.sh"]:
            with self.subTest(script=script):
                result = self.run_script(ROOT / script, "--help")
                if result.returncode:
                    self.assertEqual(result.returncode, 2, result.stdout)
                    self.assertIn("Missing python3", result.stdout)
                    self.assertIn("brew install python", result.stdout)
                else:
                    self.assertIn("usage:", result.stdout.lower())
        tools = self.root / "no-dev-tools"
        tools.mkdir()
        for name in ("dirname", "bash"):
            (tools / name).symlink_to(shutil.which(name, path=STOCK))
        result = self.run_script(ROOT / "scripts/offline-room.sh", "--tmux", "80x24", env=dict(self.env, PATH=str(tools)))
        self.assertEqual(result.returncode, 2, result.stdout)
        self.assertTrue("Missing cargo" in result.stdout or "Missing tmux" in result.stdout, result.stdout)

    def test_documented_recording_and_maintainer_help(self):
        # Service installers are inspected via their explicit non-mutating help
        # paths; starting them would violate the shared-host audit constraint.
        for script in ["scripts/install-ci-linux.sh", "scripts/install-ci-macos.sh",
                       "scripts/update-homebrew-tap.sh", "scripts/ci-ensure-nextest.sh",
                       "scripts/test-install.sh", "scripts/test-setup-doctor.sh",
                       "docs/demo/record-peer-tournament.sh", "docs/demo/new/record-all.sh",
                       "docs/demo/tools/mkgif.sh", "docs/demo/typeahead-record.sh",
                       "docs/media/v0.8.0/record-all.sh"]:
            with self.subTest(script=script):
                result = self.run_script(ROOT / script, "--help")
                self.assertEqual(result.returncode, 0, result.stdout)
                self.assertIn("usage:", result.stdout.lower())
        result = self.run_script(ROOT / "scripts/update-homebrew-tap.sh", "v0.8.0", "--dry-run")
        # gh is outside the stock PATH; no authentication or tap change occurs.
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertTrue("Missing" in result.stdout or "auth" in result.stdout.lower(), result.stdout)

    def test_demo_missing_python_is_actionable(self):
        tools = self.root / "tools"
        tools.mkdir()
        for name in ["dirname", "bash"]:
            (tools / name).symlink_to(shutil.which(name, path=STOCK))
        for script in ["preflight.sh", "prepare-session.sh"]:
            result = self.run_script(ROOT / "scripts/demo" / script, "--help", env=dict(self.env, PATH=str(tools)))
            self.assertEqual(result.returncode, 2, result.stdout)
            self.assertIn("Missing python3", result.stdout)
            self.assertIn("rerun", result.stdout)


    def test_peer_recorder_missing_ffprobe_precedes_build_and_capture(self):
        tools = self.root / "record-tools"
        tools.mkdir()
        started = self.root / "unexpected-side-effect"
        for name in ["cargo", "python3", "vhs", "ffmpeg", "gifsicle", "tesseract", "tmux"]:
            path = tools / name
            path.write_text('#!/bin/bash\nprintf invoked >> "$TEST_STARTED"\nexit 99\n')
            path.chmod(0o755)
        result = self.run_script(ROOT / "docs/demo/record-peer-tournament.sh",
                                 env=dict(self.env, PATH=str(tools), TEST_STARTED=str(started)))
        self.assertEqual(result.returncode, 2, result.stdout)
        self.assertIn("Missing ffprobe", result.stdout)
        self.assertIn("nothing was recorded", result.stdout)
        self.assertFalse(started.exists(), "build or capture ran before the prerequisite check")


    def test_doctor_finds_cargo_home_without_hiding_missing_cargo(self):
        for installed in (False, True):
            with self.subTest(cargo_installed=installed):
                base = self.root / ("cargo-present" if installed else "cargo-absent")
                tools = base / "tools"
                tools.mkdir(parents=True)
                cargo_home = base / "cargo"
                (cargo_home / "bin").mkdir(parents=True)
                for name in ["dirname", "python3"]:
                    (tools / name).symlink_to(sys.executable if name == "python3" else shutil.which(name, path=STOCK))
                barrier = tools / "mktemp"
                barrier.write_text('#!/bin/bash\necho "prerequisite barrier reached" >&2\nexit 73\n')
                barrier.chmod(0o755)
                if installed:
                    cargo = cargo_home / "bin/cargo"
                    cargo.write_text('#!/bin/bash\nexit 99\n')
                    cargo.chmod(0o755)
                result = self.run_script(ROOT / "scripts/test-setup-doctor.sh",
                                         env=dict(self.env, PATH=str(tools), CARGO_HOME=str(cargo_home)))
                if installed:
                    self.assertEqual(result.returncode, 73, result.stdout)
                    self.assertIn("prerequisite barrier reached", result.stdout)
                    self.assertNotIn("Missing cargo", result.stdout)
                else:
                    self.assertEqual(result.returncode, 2, result.stdout)
                    self.assertIn("Missing cargo", result.stdout)
                    self.assertNotIn("prerequisite barrier reached", result.stdout)


    def test_nextest_checks_cargo_after_adding_its_install_directory(self):
        for installed in (False, True):
            with self.subTest(cargo_installed=installed):
                base = self.root / ("nextest-present" if installed else "nextest-absent")
                tools = base / "tools"
                tools.mkdir(parents=True)
                cargo_home = base / "cargo"
                (cargo_home / "bin").mkdir(parents=True)
                (tools / "grep").symlink_to(shutil.which("grep", path=STOCK))
                if installed:
                    cargo = cargo_home / "bin/cargo"
                    cargo.write_text("#!/bin/bash\nprintf 'cargo-nextest 0.9.152\\n'\n")
                    cargo.chmod(0o755)
                result = self.run_script(ROOT / "scripts/ci-ensure-nextest.sh",
                                         env=dict(self.env, PATH=str(tools), CARGO_HOME=str(cargo_home)))
                if installed:
                    self.assertEqual(result.returncode, 0, result.stdout)
                    self.assertIn("already installed", result.stdout)
                    self.assertNotIn("Missing cargo", result.stdout)
                else:
                    self.assertEqual(result.returncode, 2, result.stdout)
                    self.assertIn("Missing cargo", result.stdout)


if __name__ == "__main__":
    unittest.main(verbosity=2)
