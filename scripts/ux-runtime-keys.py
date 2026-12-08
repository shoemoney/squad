#!/usr/bin/env python3
"""Paired real-terminal upper bounds against a disposable 500-message fixture.

Usage: python3 scripts/ux-runtime-keys.py BEFORE AFTER FIXTURE SEED_DATA
Run with scripts/ux-speed.sh for five pairs. No builds or live providers.
"""

import argparse
import json
import os
import pathlib
import shlex
import shutil
import signal
import sqlite3
import subprocess as sp
import sys
import tempfile
import time
import traceback

parser = argparse.ArgumentParser(description=__doc__)
for name in ["before", "after", "fixture", "seed"]:
    parser.add_argument(name)
args = parser.parse_args()
before, after, fixture, seed = map(
    os.path.abspath, [args.before, args.after, args.fixture, args.seed]
)


def next_actions():
    print(
        "Next actions:\n  Exit [default, automatic]: return to the shell.\n  Help [--help]: "
        + shlex.join([sys.executable, sys.argv[0], "--help"])
        + "\n  Repeat [command]: "
        + shlex.join([sys.executable, sys.argv[0], before, after, fixture, seed]),
        file=sys.stderr,
    )


def failure(kind, value, trace):
    with tempfile.NamedTemporaryFile(
        mode="w", prefix="squad-key-error-", suffix=".log", delete=False
    ) as log:
        log.write("".join(traceback.format_exception(kind, value, trace)))
    print(f"Comparison stopped: {value}. Details: {log.name}", file=sys.stderr)
    next_actions()


sys.excepthook = failure
width, height = os.environ.get("UX_SPEED_VIEWPORT", "140x42").split("x")
seed_db = next(pathlib.Path(seed).glob("sessions/*/squad.db"))
with sqlite3.connect(f"file:{seed_db}?mode=ro", uri=True) as db:
    assert (
        db.execute(
            "select count(*) from events where kind in ('user.message','message.final')"
        ).fetchone()[0]
        == 500
    )
    assert (
        db.execute(
            "select count(*) from work where status not in ('completed','failed','cancelled')"
        ).fetchone()[0]
        == 0
    )


def measure(binary, label):
    sock = f"r6-keys-{os.getpid()}-{label}"
    app_pid = server_pid = None
    provider = None
    temporary = tempfile.TemporaryDirectory(prefix="r6-terminal-")

    def tm(*args):
        return sp.run(
            ["tmux", "-L", sock, *args], capture_output=True, text=True, check=True
        ).stdout

    def capture():
        return tm("capture-pane", "-p", "-t", "keys")

    def send(*keys):
        tm("send-keys", "-t", "keys", *keys)

    def wait(predicate, timeout=5):
        end = time.monotonic() + timeout
        while time.monotonic() < end:
            screen = capture()
            if predicate(screen):
                return screen
        raise RuntimeError(f"{label}: expected frame was not drawn: {capture()}")

    def input_line(screen):
        return next((line for line in screen.splitlines() if line.startswith("> ")), "")

    def body(screen):
        # Exclude the header and rotating tips/editor/footer. Styles are not
        # captured, so idle rail effects cannot acknowledge a navigation key.
        return "\n".join(screen.splitlines()[3:-9])

    def editor_ack():
        send("-l", "Z")
        wait(lambda s: "Z" in input_line(s))
        send("BSpace")
        wait(lambda s: "Z" not in input_line(s))

    def percentile(samples):
        samples.sort()
        return {
            "n": len(samples),
            "p50_ms": samples[len(samples) // 2],
            "p99_ms": samples[-2],
            "max_ms": samples[-1],
        }

    try:
        root = temporary.name
        shutil.copytree(seed, root + "/data")
        provider = sp.Popen(
            [fixture, "--scenario", "soak", "--members", "12"],
            stdout=sp.PIPE,
            text=True,
        )
        env = {"PATH": os.environ["PATH"], "HOME": root, "TERM": "xterm-256color"}
        for line in provider.stdout:
            if line.startswith("export "):
                key, value = line[7:].strip().split("=", 1)
                env[key] = shlex.split(value)[0]
                if key == "SQUAD_DEBATE_CONFIRM_USD":
                    break
        env.pop("SQUAD_FX", None)
        command = [
            "env",
            "-i",
            *[f"{k}={v}" for k, v in env.items()],
            binary,
            "--env-file",
            "/dev/null",
            "--data-dir",
            root + "/data",
            "-r",
        ]
        tm(
            "new-session",
            "-d",
            "-s",
            "keys",
            "-x",
            width,
            "-y",
            height,
            shlex.join(command),
        )
        server_pid = int(tm("display-message", "-p", "#{pid}").strip())
        app_pid = int(tm("list-panes", "-t", "keys", "-F", "#{pane_pid}").strip())
        tm("set-option", "-t", "keys", "status", "off")
        wait(lambda s: "Historical message" in s and "INPUT ·" in s, 15)
        time.sleep(1)
        result = {"label": label, "binary": binary, "viewport": f"{width}x{height}"}
        status = pathlib.Path(f"/proc/{app_pid}/status").read_text()
        result["threads"] = int(
            next(s for s in status.splitlines() if s.startswith("Threads:")).split()[1]
        )
        samples = []
        for _ in range(100):
            start = time.perf_counter()
            send("-l", "Z")
            wait(lambda s: "Z" in input_line(s))
            samples.append((time.perf_counter() - start) * 1000)
            send("BSpace")
            wait(lambda s: "Z" not in input_line(s))
        result["input"] = percentile(samples)
        for key, prepare in [
            ("PPage", "End"),
            ("NPage", "PPage"),
            ("End", "PPage"),
        ]:
            samples = []
            for _ in range(100):
                send(prepare)
                editor_ack()  # acknowledges End even when already at bottom
                previous = body(capture())
                start = time.perf_counter()
                send(key)
                wait(lambda s: body(s) != previous)
                samples.append((time.perf_counter() - start) * 1000)
            result[key] = percentile(samples)
        print(json.dumps(result), flush=True)
        send("C-c")
        time.sleep(0.3)
    finally:
        if app_pid is not None:
            try:
                os.kill(app_pid, signal.SIGTERM)
                end = time.monotonic() + 2
                while (
                    pathlib.Path(f"/proc/{app_pid}").exists() and time.monotonic() < end
                ):
                    time.sleep(0.05)
                if pathlib.Path(f"/proc/{app_pid}").exists():
                    os.kill(app_pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
        if server_pid is not None:
            try:
                os.kill(server_pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
        if provider is not None:
            provider.terminate()
            provider.wait()
        temporary.cleanup()


for binary, label in [(before, "before"), (after, "after")]:
    measure(binary, label)

next_actions()
