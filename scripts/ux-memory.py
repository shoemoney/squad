#!/usr/bin/env python3
"""Continuous counterpart to ux-soak.sh: 90 questions, five idle minutes, history actions.

Build first, then run on a quiet host (no builds while measuring interaction speed):
  python3 scripts/ux-memory.py /absolute/squad /absolute/mock_openrouter /tmp/memory-run
Append `profile` to record Heaptrack; it uses a short idle and terminates without
Rust destructors to attribute allocations retained by the live room, not exit leaks.
R6_ASKS overrides the question count. No live provider or real configuration is used.
Room stores stay under OUTPUT/room for inspection; only fixture data is written.
"""

import csv
import hashlib
import statistics
import os, sys, subprocess as sp, time, shlex, pathlib, sqlite3, json, signal

binary, fixture, out = sys.argv[1:4]
profile = len(sys.argv) > 4
out = pathlib.Path(out).resolve()
if (
    not profile
    and sp.run(["pgrep", "-x", "cargo|rustc"], capture_output=True).returncode == 0
):
    raise SystemExit("Build activity detected; wait for a quiet host before measuring")
out.mkdir(parents=True, exist_ok=True)
root = out / "room"
root.mkdir(exist_ok=False)
sock = "r6-" + str(os.getpid())
with open(binary, "rb") as executable:
    binary_sha256 = hashlib.file_digest(executable, "sha256").hexdigest()
(out / "environment.json").write_text(
    json.dumps(
        {
            "started_at": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
            "host": os.uname().nodename,
            "load_average": os.getloadavg(),
            "meminfo": pathlib.Path("/proc/meminfo").read_text(),
            "binary_sha256": binary_sha256,
            "profile": profile,
            "malloc_arena_max": os.environ.get("R6_MALLOC_ARENA_MAX"),
            "members": 12,
            "interval_seconds": 3,
            "sample_seconds": 2,
        },
        indent=2,
    )
)


def tm(*a):
    return sp.run(
        ["tmux", "-L", sock, *a], capture_output=True, text=True, check=True
    ).stdout


def keys(*a):
    tm("send-keys", "-t", "s", *a)


def pane():
    return tm("capture-pane", "-p", "-t", "s")


p = sp.Popen(
    [fixture, "--scenario", "soak", "--members", "12"], stdout=sp.PIPE, text=True
)
env = {"PATH": os.environ["PATH"], "HOME": str(root), "TERM": "xterm-256color"}
for line in p.stdout:
    if line.startswith("export "):
        k, v = line[7:].strip().split("=", 1)
        env[k] = shlex.split(v)[0]
        if k == "SQUAD_DEBATE_CONFIRM_USD":
            break
env.pop("SQUAD_FX", None)
# Optional allocator-only control; the normal application environment is unchanged.
if os.environ.get("R6_MALLOC_ARENA_MAX"):
    env["MALLOC_ARENA_MAX"] = os.environ["R6_MALLOC_ARENA_MAX"]
cmd = [binary, "--env-file", "/dev/null", "--data-dir", str(root / "data")]
if profile:
    cmd = ["heaptrack", "-o", str(out / "heap"), *cmd]
command = ["env", "-i", *[f"{k}={v}" for k, v in env.items()], *cmd]
phase = "startup"
t0 = time.monotonic()
last = 0
pid = None
db = None
f = open(out / "samples.tsv", "w", buffering=1)
f.write("seconds\tphase\tquestions\treplies\trss_kib\n")
asks = 0


def sample():
    global last, db
    if time.monotonic() - last < 2:
        return
    last = time.monotonic()
    if (
        not profile
        and sp.run(["pgrep", "-x", "cargo|rustc"], capture_output=True).returncode == 0
    ):
        raise RuntimeError(
            "Build activity interrupted the measurement; rerun on a quiet host"
        )
    if not db:
        files = list((root / "data").glob("sessions/*/squad.db"))
        if files:
            db = sqlite3.connect("file:" + str(files[0]) + "?mode=ro", uri=True)
    replies = 0
    if db:
        replies = db.execute(
            "select count(*) from events where kind='message.final'"
        ).fetchone()[0]
    status = pathlib.Path(f"/proc/{pid}/status").read_text()
    rss = int(next(x for x in status.splitlines() if x.startswith("VmRSS:")).split()[1])
    f.write(f"{time.monotonic() - t0:.2f}\t{phase}\t{asks}\t{replies}\t{rss}\n")


def wait(sec):
    end = time.monotonic() + sec
    while time.monotonic() < end:
        sample()
        time.sleep(0.1)


try:
    tm("new-session", "-d", "-s", "s", "-x", "140", "-y", "42", shlex.join(command))
    server_pid = int(tm("display-message", "-p", "#{pid}").strip())
    tm("set-option", "-t", "s", "status", "off")
    pid = int(tm("list-panes", "-t", "s", "-F", "#{pane_pid}").strip())
    if profile:
        time.sleep(2)

        # Inspect only descendants of our private pane, never another session.
        def descendants(parent):
            children = (
                pathlib.Path(f"/proc/{parent}/task/{parent}/children")
                .read_text()
                .split()
            )
            for child in children:
                yield int(child)
                yield from descendants(int(child))

        candidates = [
            child
            for child in descendants(pid)
            if pathlib.Path(f"/proc/{child}/cmdline").read_bytes().split(b"\0")[0]
            == os.fsencode(binary)
        ]
        if len(candidates) != 1:
            raise RuntimeError(f"Expected one profiled child, got {candidates}")
        pid = candidates[0]
    (out / "pid").write_text(str(pid))
    (out / "pids.json").write_text(
        json.dumps({"squad": pid, "fixture": p.pid, "tmux": server_pid})
    )
    end = time.monotonic() + 120
    while "INPUT ·" not in pane():
        if time.monotonic() > end:
            raise RuntimeError(pane())
        time.sleep(0.2)
    wait(4)
    phase = "active"
    for i in range(int(os.environ.get("R6_ASKS", "90"))):
        asks = i + 1
        keys("-l", f"@all Soak question {asks}: explain topic {asks} in detail")
        keys("Enter")
        wait(3)
    phase = "settle"
    wait(15)
    (out / "final-screen.txt").write_text(pane())
    phase = "idle"
    wait(300 if not profile else 10)
    phase = "paging"
    for i in range(50):
        keys("PPage")
        wait(0.2)
    for i in range(50):
        keys("NPage")
        wait(0.2)
    keys("End")
    wait(5)
    phase = "search"
    keys("C-f")
    keys("-l", "SOAK-45-2")
    wait(10)
    keys("Escape")
    keys("Escape")
    wait(5)
    phase = "resize"
    for w, h in [(80, 24), (200, 60), (120, 36), (140, 42)] * 3:
        tm("resize-window", "-t", "s", "-x", str(w), "-y", str(h))
        wait(1)
    phase = "final"
    wait(5)
    if db:
        (out / "event-counts.json").write_text(
            json.dumps(
                dict(db.execute("select kind,count(*) from events group by kind")),
                indent=2,
            )
        )
    if profile:
        # Termination without destructors preserves the live session for retained-byte attribution.
        os.kill(pid, signal.SIGTERM)
        time.sleep(4)
    else:
        keys("C-c")
        time.sleep(2)
finally:
    if pid is not None:
        try:
            os.kill(pid, signal.SIGTERM)
            deadline = time.monotonic() + 2
            while pathlib.Path(f"/proc/{pid}").exists() and time.monotonic() < deadline:
                time.sleep(0.05)
            if pathlib.Path(f"/proc/{pid}").exists():
                os.kill(pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
    if "server_pid" in globals():
        try:
            os.kill(server_pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
    p.terminate()
    p.wait()
    f.close()

rows = list(csv.DictReader(open(out / "samples.tsv"), delimiter="\t"))
summary = {}
for phase_name in dict.fromkeys(r["phase"] for r in rows):
    samples = [r for r in rows if r["phase"] == phase_name]
    xs = [float(r["seconds"]) / 60 for r in samples]
    ys = [int(r["rss_kib"]) / 1024 for r in samples]
    mx, my = statistics.mean(xs), statistics.mean(ys)
    den = sum((x - mx) ** 2 for x in xs)
    summary[phase_name] = {
        "first_mib": ys[0],
        "last_mib": ys[-1],
        "max_mib": max(ys),
        "slope_mib_min": sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / den
        if den
        else 0,
        "first_replies": int(samples[0]["replies"]),
        "last_replies": int(samples[-1]["replies"]),
    }
(out / "summary.json").write_text(json.dumps(summary, indent=2))
print(json.dumps(summary, indent=2))
active = [r for r in rows if r["phase"] == "active" and int(r["replies"]) >= 600]
if not profile and len(active) > 1:
    added = int(active[-1]["replies"]) - int(active[0]["replies"])
    growth = int(active[-1]["rss_kib"]) - int(active[0]["rss_kib"])
    # Warm beyond the fixed 512-layout cap. The full app budget includes
    # canonical events/work/context, not just the view.
    # A fixed 1 MiB sampling/allocator allowance avoids page-granularity flakes;
    # it does not increase the per-reply budget for longer runs.
    assert added > 0 and growth <= added * 64 + 1024, (
        f"{growth} KiB / {added} replies exceeds 64 KiB/reply + 1 MiB fixed allowance"
    )
if db:
    completed = db.execute(
        "select count(*) from events where kind='message.final'"
    ).fetchone()[0]
    assert completed == asks * 12, (asks, completed)
    assert (
        db.execute("select count(*) from work where status='failed'").fetchone()[0] == 0
    )
