#!/usr/bin/env bash
# Run pre-built measurements five times, capturing contemporaneous shared-host load.
# Usage: scripts/ux-speed.sh OUTPUT COMMAND [ARGS...]
# Build first; this runner intentionally never builds while sampling.
# Render-path allocation/frame matrix (offline, no provider process):
# CARGO_TARGET_DIR=/data/cache/targets/perf-render CARGO_BUILD_JOBS=8 \
#   CARGO_PROFILE_BENCH_DEBUG=1 cargo bench -p squad-tui --bench render_path --no-run
# scripts/ux-speed.sh docs/reports/perf-v080/after.log <prebuilt render_path binary>
# RENDER_FRAMES (default 200), RENDER_MESSAGES and RENDER_SCENARIO select samples.
# RENDER_ENFORCE=1 enables the 8ms p95 and 32-allocation unchanged-frame gates.
set -euo pipefail
if [[ ${1:-} == --startup ]]; then
    shift
    python3 - "$(dirname -- "${BASH_SOURCE[0]}")" "$@" <<'PYTHON'
import os, pathlib, shlex, shutil, subprocess, sys, tempfile, time
sys.path.insert(0, os.path.abspath(sys.argv.pop(1)))
from ux_probe_cleanup import reap
binary, fixture = map(os.path.abspath, sys.argv[1:3])
seed = pathlib.Path(sys.argv[3]).resolve() if len(sys.argv) > 3 else None
width, height = os.environ.get("UX_SPEED_VIEWPORT", "140x42").split("x")
server = os.environ.get("UX_SPEED_SERVER", "r4h")
with tempfile.TemporaryDirectory(prefix="squad-speed-") as root:
    scenario = os.environ.get("UX_SPEED_SCENARIO", "happy")
    provider = subprocess.Popen([fixture, "--scenario", scenario], stdout=subprocess.PIPE, text=True)
    environment = {"PATH": os.environ["PATH"], "HOME": root, "TERM": "xterm-256color"}
    try:
        for line in provider.stdout:
            if line.startswith("export "):
                key, value = line[7:].strip().split("=", 1)
                environment[key] = shlex.split(value)[0]
                if key == "SQUAD_DEBATE_CONFIRM_USD": break
        for mode in (["resume"] if seed else ["cold", "resume"]):
            for run in range(5):
                data = pathlib.Path(root) / f"data-{run}"
                if seed: shutil.copytree(seed, data)
                command = ["env", "-i", *[f"{k}={v}" for k,v in environment.items()], binary,
                           "--env-file", "/dev/null", "--data-dir", str(data)]
                if mode == "resume": command.append("-r")
                print(f"mode={mode} run={run+1} seed={seed} scenario={scenario}", flush=True)
                subprocess.run(["uptime"], check=True)
                count = subprocess.run(["pgrep", "-x", "cargo|rustc"], capture_output=True, text=True)
                print("cargo_rustc_processes=" + str(len(count.stdout.splitlines())), flush=True)
                start = time.monotonic()
                subprocess.run(["tmux", "-L", server, "new-session", "-d", "-s", "speed", "-x", width, "-y", height, shlex.join(command)], check=True)
                while True:
                    capture = subprocess.run(["tmux", "-L", server, "capture-pane", "-p", "-t", "speed"], capture_output=True, text=True)
                    if "Resolving" in capture.stdout and "Ctrl+C to quit" in capture.stdout:
                        print(f"first_frame_upper_bound_ms={(time.monotonic()-start)*1000:.3f}", flush=True)
                        break
                    if time.monotonic()-start > 5:
                        raise RuntimeError("No startup frame within 5s: " + capture.stdout)
                    time.sleep(.001)
                if seed:
                    while True:
                        capture = subprocess.run(["tmux", "-L", server, "capture-pane", "-p", "-t", "speed"], capture_output=True, text=True)
                        if "Historical message" in capture.stdout:
                            print(f"resume_history_visible_upper_bound_ms={(time.monotonic()-start)*1000:.3f}", flush=True)
                            break
                        if time.monotonic()-start > 5:
                            raise RuntimeError("History not visible within 5s: " + capture.stdout)
                        time.sleep(.001)
                # Allow the session store/index to be created for the subsequent -r run.
                time.sleep(2)
                subprocess.run(["tmux", "-L", server, "send-keys", "-t", "speed", "C-c"], check=True)
                time.sleep(.2)
                subprocess.run(["tmux", "-L", server, "kill-session", "-t", "speed"], stderr=subprocess.DEVNULL)
                reap(binary, root)
    finally:
        subprocess.run(["tmux", "-L", server, "kill-session", "-t", "speed"], stderr=subprocess.DEVNULL)
        reap(binary, root)
        provider.terminate()
        provider.wait()
PYTHON
    exit
fi
output=${1:?output file required}; shift
(($#)) || { echo 'measurement command required' >&2; exit 2; }
mkdir -p -- "$(dirname -- "$output")"
status=0
for run in 1 2 3 4 5; do
    {
        echo "run=$run date=$(date -u +%Y-%m-%dT%H:%M:%SZ) host=$(hostname)"
        printf 'cargo_rustc_processes='; { pgrep -x 'cargo|rustc' || true; } | wc -l
        uptime
        printf 'command='; printf '%q ' "$@"; echo
        if "$@"; then
            echo "exit_code=0"
        else
            result=$?
            echo "exit_code=$result"
            status=$result
        fi
    } >> "$output" 2>&1
done
exit "$status"
