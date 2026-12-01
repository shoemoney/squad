#!/usr/bin/env bash
# Repeatable sustained-use run of the OPTIMIZED real TUI against the offline `soak` provider:
# a 12-member room, an @all question every --interval seconds (each draws twelve ~2.9 KB
# Markdown replies), with paging, transcript search, resizes and one quit-and-resume
# (`squad -r`) mixed in. It records input-to-echo latency probes, CPU and RSS per process
# (pidstat) and a summary. No live provider, no credentials; the child environment is cleared.
#
#   cargo build --release -p squad-cli --bin squad --example mock_openrouter   # once, first
#   scripts/ux-soak.sh                       # 30 minutes
#   scripts/ux-soak.sh --minutes 2 --out /tmp/soak-smoke
#
# It never builds. Timing is meaningless while anything else is compiling or the machine is
# busy, so it waits for a quiet box (no cargo/rustc, 1-minute load below --max-load) for up
# to --wait-quiet minutes and otherwise exits 3; --force runs anyway and records what else
# was running. The latency probe types one character through `tmux send-keys` and polls
# `tmux capture-pane` until it is drawn, so every figure includes tmux's own cost; a baseline
# against a pane running `cat` measures that floor and is reported beside the TUI figures.
set -euo pipefail
# This measurement harness uses procfs, procps and pidstat. The application and
# the offline launcher support macOS; these Linux CPU/RSS measurements do not.
if [[ $(uname -s) != Linux ]]; then
    echo 'This CPU/RSS harness requires Linux. Run it on a Linux dev box, or use scripts/offline-room.sh for an interactive macOS fixture; exit status 2.' >&2
    exit 2
fi
repo=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
minutes=30 members=12 interval=20 size=140x42 fx=on max_load=6 wait_quiet=20 force=false out=
while (($#)); do
    case "$1" in
        --minutes) minutes=${2:?}; shift 2 ;;
        --members) members=${2:?}; shift 2 ;;
        --interval) interval=${2:?}; shift 2 ;;
        --size) size=${2:?}; shift 2 ;;
        --fx) fx=${2:?}; shift 2 ;;
        --max-load) max_load=${2:?}; shift 2 ;;
        --wait-quiet) wait_quiet=${2:?}; shift 2 ;;
        --out) out=${2:?}; shift 2 ;;
        --force) force=true; shift ;;
        *) echo "Usage: $0 [--minutes N] [--members N] [--interval S] [--size WxH] [--fx on|off] [--out DIR] [--max-load L] [--wait-quiet MIN] [--force]" >&2; exit 2 ;;
    esac
done
[[ $size =~ ^[0-9]+x[0-9]+$ ]] || { echo 'Expected --size WxH' >&2; exit 2; }
[[ $fx == on || $fx == off ]] || { echo 'Expected --fx on|off' >&2; exit 2; }
squad=$repo/target/release/squad
mock=$repo/target/release/examples/mock_openrouter
for binary in "$squad" "$mock"; do
    [[ -x $binary ]] || { echo "Missing $binary. Build once first: cargo build --release -p squad-cli --bin squad --example mock_openrouter" >&2; exit 2; }
done
for tool in tmux pidstat python3; do
    command -v "$tool" >/dev/null || { echo "Missing tool: $tool" >&2; exit 2; }
done
[[ -n $out ]] || out=$repo/docs/reports/ux-rounds/round-4-soak/run-$(date +%Y-%m-%d)
mkdir -p "$out/screens"
out=$(cd -- "$out" && pwd)

busy() { pgrep -x -a 'cargo|rustc|cc1|ld|rust-lld|link' >/dev/null 2>&1; }
load1() { cut -d' ' -f1 /proc/loadavg; }
deadline=$((SECONDS + wait_quiet * 60))
while true; do
    quiet=true
    busy && quiet=false
    awk -v l="$(load1)" -v m="$max_load" 'BEGIN{exit !(l>=m)}' && quiet=false
    $quiet && break
    if ((SECONDS >= deadline)); then
        if $force; then echo "Not quiet (load $(load1)); running anyway (--force)" >&2; break; fi
        echo "Machine never went quiet within ${wait_quiet} min (load $(load1)); not measuring. Use --force to override." >&2
        exit 3
    fi
    sleep 15
done

root=$(mktemp -d)
sock=ux-soak-$$
mock_pid=
# Invoked by the EXIT trap; older shellcheck reports that as unreachable (SC2317), newer as unused (SC2329).
# shellcheck disable=SC2317,SC2329
cleanup() {
    tmux -L "$sock" kill-server 2>/dev/null || true
    if [[ -s $root/pids ]]; then xargs kill < "$root/pids" 2>/dev/null || true; fi
    if [[ -n $mock_pid ]]; then kill "$mock_pid" 2>/dev/null || true; wait "$mock_pid" 2>/dev/null || true; fi
    rm -rf -- "$root"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

"$mock" --scenario soak --members "$members" > "$root/environment" &
mock_pid=$!
ready=false
for ((i = 0; i < 400; i++)); do
    kill -0 "$mock_pid" 2>/dev/null || { echo 'Fixture failed to start' >&2; exit 1; }
    [[ $(tail -n 1 "$root/environment") == 'export SQUAD_DEBATE_CONFIRM_USD=100' ]] && { ready=true; break; }
    sleep 0.05
done
$ready || { echo 'Fixture startup timed out' >&2; exit 1; }
sed -e 's/^export //' -e "s/'//g" "$root/environment" > "$root/exports"
if [[ $fx == on ]]; then
    sed '/^SQUAD_FX=/d' "$root/exports" > "$root/exports.tmp"
    mv "$root/exports.tmp" "$root/exports"
fi
mkdir -p "$root/home" "$root/data"

cat > "$root/run-squad.sh" <<EOF
#!/usr/bin/env bash
mapfile -t exports < "$root/exports"
cd "$root/home"
exec env -i "PATH=$PATH" "HOME=$root/home" "TERM=xterm-256color" "\${exports[@]}" \\
    "$squad" --env-file /dev/null --data-dir "$root/data" "\$@"
EOF
chmod +x "$root/run-squad.sh"

{
    echo "date_utc=$(date -u +%FT%TZ)"
    echo "date_local=$(date +%FT%T%z)"
    echo "host=$(hostname) kernel=$(uname -r) cpus=$(nproc)"
    echo "cpu=$(grep -m1 'model name' /proc/cpuinfo | cut -d: -f2- | sed 's/^ //')"
    echo "mem_total_kib=$(awk '/MemTotal/{print $2}' /proc/meminfo)"
    echo "rustc=$(rustc --version 2>/dev/null || echo unknown)"
    echo "git_head=$(git -C "$repo" rev-parse HEAD) dirty=$(git -C "$repo" status --porcelain | wc -l)"
    echo "squad_sha256=$(sha256sum "$squad" | cut -d' ' -f1)"
    echo "tmux=$(tmux -V) pidstat=$(pidstat -V 2>&1 | head -1)"
    echo "args: minutes=$minutes members=$members interval=${interval}s size=$size fx=$fx"
    echo "load_at_start=$(cat /proc/loadavg)"
    echo "--- busiest processes at start"
    ps -eo pcpu,rss,args --sort=-pcpu | head -8 | cut -c1-150
} > "$out/environment.txt"
cp "$root/environment" "$out/fixture-environment.txt"

set +e
SOAK_OUT=$out SOAK_ROOT=$root SOAK_SOCK=$sock SOAK_MINUTES=$minutes SOAK_INTERVAL=$interval \
SOAK_SIZE=$size SOAK_MEMBERS=$members SOAK_MOCK_PID=$mock_pid SOAK_FX=$fx \
    python3 -I - <<'PY'
import json, math, os, re, signal, sqlite3, statistics, subprocess, sys, time, glob

OUT = os.environ["SOAK_OUT"]; ROOT = os.environ["SOAK_ROOT"]; SOCK = os.environ["SOAK_SOCK"]
MINUTES = float(os.environ["SOAK_MINUTES"]); INTERVAL = float(os.environ["SOAK_INTERVAL"])
W, H = map(int, os.environ["SOAK_SIZE"].split("x")); MEMBERS = int(os.environ["SOAK_MEMBERS"])
MOCK_PID = int(os.environ["SOAK_MOCK_PID"])
SIZES = [(W, H), (80, 24), (200, 60), (120, 36), (W, H)]
events = open(f"{OUT}/events.log", "w", buffering=1)
lat = open(f"{OUT}/latency.tsv", "w", buffering=1)
lat.write("t_s\tkind\tms\n")
T0 = time.time()
stalls = []

def log(msg):
    events.write(f"{time.time() - T0:8.1f}s {msg}\n")

def tmux(*args, check=False, text=True):
    return subprocess.run(["tmux", "-L", SOCK, *args], capture_output=True, text=text, check=check)

def pane(target="s"):
    return tmux("capture-pane", "-p", "-t", target).stdout

def keys(*k, literal=False, target="s"):
    tmux("send-keys", "-t", target, *(["-l"] if literal else []), *k)

def wait_for(pattern, timeout=60, target="s"):
    end = time.time() + timeout
    rx = re.compile(pattern, re.M)
    while time.time() < end:
        screen = pane(target)
        if rx.search(screen):
            return screen
        time.sleep(0.25)
    return None

def alive():
    r = tmux("display-message", "-p", "-t", "s", "#{pane_dead}")
    return r.returncode == 0 and r.stdout.strip() == "0"

def record_death(where):
    r = tmux("display-message", "-p", "-t", "s", "status=#{pane_dead_status} signal=#{pane_dead_signal} time=#{pane_dead_time}")
    log(f"DEATH at {where}: {r.stdout.strip()}")
    open(f"{OUT}/screens/death.txt", "w").write(pane())
    log("last screen saved to screens/death.txt")

def input_line(screen):
    for line in screen.splitlines():
        if line.startswith("> "):
            return line
    return ""

def probe(kind, target="s", char="Z", timeout=3.0):
    """Type one character, time until its cell is drawn in the input line, then erase it."""
    t0 = time.perf_counter()
    keys(char, literal=True, target=target)
    ms = None
    while time.perf_counter() - t0 < timeout:
        if char in input_line(pane(target)):
            ms = (time.perf_counter() - t0) * 1000
            break
    if ms is None:
        ms = timeout * 1000
        log(f"PROBE TIMEOUT {kind}: {char!r} never drawn")
    lat.write(f"{time.time() - T0:.1f}\t{kind}\t{ms:.2f}\n")
    if ms > 250 and not kind.startswith("baseline"):
        stalls.append((time.time() - T0, kind, ms))
        log(f"STALL {kind} {ms:.0f} ms")
    keys("BSpace", target=target)
    end = time.time() + 3
    while time.time() < end and char in input_line(pane(target)):
        time.sleep(0.02)
    return ms

# --- baseline: the same probe against a pane that simply echoes (tmux's own floor)
tmux("new-session", "-d", "-s", "base", "-x", "100", "-y", "10", "cat")
time.sleep(0.5)
def cat_probe():
    t0 = time.perf_counter()
    keys("Z", literal=True, target="base")
    while time.perf_counter() - t0 < 3:
        if "Z" in pane("base"):
            return (time.perf_counter() - t0) * 1000
    return 3000.0
for i in range(100):
    ms = cat_probe()
    lat.write(f"0.0\tbaseline\t{ms:.2f}\n")
    keys("BSpace", target="base"); keys("BSpace", target="base")
    time.sleep(0.05)
tmux("kill-session", "-t", "base")
log("baseline done")

# --- room lifecycle
segments = []   # (name, squad pid, pidstat Popen)
def start_squad(resume=False):
    t = time.perf_counter()
    tmux("new-session", "-d", "-s", "s", "-x", str(W), "-y", str(H),
         f"{ROOT}/run-squad.sh" + (" -r" if resume else ""))
    tmux("set-option", "-t", "s", "remain-on-exit", "on")
    screen = wait_for(r"Resumed session" if resume else r"Start here|SQUAD", 120)
    # The first frame is not enough: wait until the input line accepts focus.
    wait_for(r"INPUT ·", 60)
    startup = time.perf_counter() - t
    pid = int(tmux("list-panes", "-t", "s", "-F", "#{pane_pid}").stdout.split()[0])
    name = f"squad-seg{len(segments) + 1}"
    p = subprocess.Popen(["pidstat", "-h", "-u", "-r", "-p", str(pid), "5"], env={**os.environ, "S_TIME_FORMAT": "ISO"},
                         stdout=open(f"{OUT}/pidstat-{name}.txt", "w"), stderr=subprocess.DEVNULL)
    open(f"{ROOT}/pids", "a").write(f"{p.pid}\n")
    segments.append((name, pid, p))
    log(f"{'resumed' if resume else 'started'} squad pid={pid} startup={startup:.1f}s")
    return startup, screen

mock_ps = subprocess.Popen(["pidstat", "-h", "-u", "-r", "-p", str(MOCK_PID), "5"], env={**os.environ, "S_TIME_FORMAT": "ISO"},
                           stdout=open(f"{OUT}/pidstat-mock.txt", "w"), stderr=subprocess.DEVNULL)
open(f"{ROOT}/pids", "a").write(f"{mock_ps.pid}\n")
def settle_size(w, h):
    tmux("set-option", "-t", "s", "window-size", "manual")
    tmux("resize-window", "-t", "s", "-x", str(w), "-y", str(h))
    time.sleep(0.4)
startup1, _ = start_squad()
settle_size(W, H)

def snap(name):
    open(f"{OUT}/screens/{name}.txt", "w").write(pane())

def ensure_input_focus():
    for _ in range(5):
        if "INPUT ·" in pane():
            return True
        keys("Escape"); time.sleep(0.15)
        keys("F6"); time.sleep(0.3)
    log("WARNING: could not confirm input focus")
    return False

end = T0 + MINUTES * 60
resume_at = T0 + MINUTES * 30
resumed = False
resume_startup = None
asks = 0
fatal = False
checks = {"paging": [], "search": [], "resize": []}
next_ask = time.time()
while time.time() < end:
    now = time.time()
    if now < next_ask:
        time.sleep(min(0.5, next_ask - now))
        continue
    next_ask += INTERVAL
    asks += 1
    k = asks
    if not alive():
        record_death(f"before ask {k}")
        log("FATAL: the TUI is gone before ask %d" % k)
        fatal = True
        break
    ensure_input_focus()
    keys(f"@all Soak question {k}: explain topic {k} in detail", literal=True)
    keys("Enter")
    build = subprocess.run(["pgrep", "-x", "cargo|rustc"], capture_output=True, text=True).stdout.split()
    log(f"ask {k} sent load={open('/proc/loadavg').read().split()[0]} cargo_rustc_procs={len(build)}")
    time.sleep(0.3)
    probe("tui-busy")            # replies are streaming in right now
    if k % 3 == 0:               # paging up and back down while the room is busy
        for _ in range(6):
            keys("PageUp"); time.sleep(0.1)
        up = pane()
        for _ in range(6):
            keys("PageDown"); time.sleep(0.1)
        keys("End"); time.sleep(0.3)
        down = pane()
        checks["paging"].append({"ask": k, "page_changed": up != down})
        if k == 3: snap("paged-up")
        log(f"paging ask={k} changed={up != down}")
        ensure_input_focus()
    if k % 4 == 0 and k > 4:     # search an older marker, then leave search
        marker = f"SOAK-{k // 2}-2"
        keys("C-f"); time.sleep(0.4)
        keys(marker, literal=True); time.sleep(0.8)
        screen = pane()
        found = marker in screen
        checks["search"].append({"ask": k, "marker": marker, "found": found})
        if k == 8: snap("search")
        log(f"search ask={k} marker={marker} found={found}")
        keys("Escape"); time.sleep(0.3); keys("Escape"); time.sleep(0.3)
        ensure_input_focus()
    if k % 6 == 0:               # resize cycle through the SIZES
        for w, h in SIZES:
            settle_size(w, h)
            screen = pane()
            ok = "SQUAD" in screen and not re.search(r"too small|minimum", screen, re.I)
            checks["resize"].append({"ask": k, "size": f"{w}x{h}", "drawn": ok})
            if k == 6: snap(f"resize-{w}x{h}")
        log(f"resize cycle ask={k}")
        ensure_input_focus()
    if not resumed and time.time() >= resume_at:
        resumed = True
        keys("C-c")
        for _ in range(60):
            if not alive():
                break
            time.sleep(0.5)
        else:
            log("WARNING: squad did not exit on Ctrl+C")
        log("quit status: " + tmux("display-message", "-p", "-t", "s", "status=#{pane_dead_status} signal=#{pane_dead_signal}").stdout.strip())
        tmux("kill-session", "-t", "s")
        name, pid, p = segments[-1]; p.send_signal(signal.SIGINT); p.wait(timeout=10)
        log("quit; resuming")
        resume_startup, screen = start_squad(resume=True)
        m = re.search(r"Resumed session \S+ · (\d+) messages", screen or "")
        log(f"resume shows {m.group(0) if m else 'NO MESSAGE COUNT'}")
        settle_size(W, H)
        snap("resumed")
    # one idle probe a few seconds before the next ask
    wait = next_ask - time.time() - 4
    if wait > 0:
        time.sleep(wait)
        if not alive():
            record_death("idle wait")
            fatal = True
            break
        ensure_input_focus()
        probe("tui-idle")

# let the last replies land, then quit cleanly
time.sleep(10)
if not fatal:
    snap("final")
if alive():
    keys("C-c")
    for _ in range(60):
        if not alive():
            break
        time.sleep(0.5)
for name, pid, p in segments:
    if p.poll() is None:
        p.send_signal(signal.SIGINT)
        try: p.wait(timeout=10)
        except Exception: p.kill()
mock_ps.send_signal(signal.SIGINT); mock_ps.wait(timeout=10)

# keep the app's own log (compressed tail) beside the measurements
import gzip
for lg in glob.glob(f"{ROOT}/data/logs/squad.jsonl"):
    with open(lg, "rb") as f, gzip.open(f"{OUT}/squad-log-tail.jsonl.gz", "wb") as g:
        g.writelines(f.readlines()[-3000:])

# --- durable truth from the session database (read-only)
db_path = glob.glob(f"{ROOT}/data/sessions/*/squad.db")[0]
c = sqlite3.connect(f"file:{db_path}?mode=ro", uri=True)
work = dict(c.execute("select status, count(*) from work group by status"))
kinds = dict(c.execute("select kind, count(*) from events group by kind"))
db = {"work_by_status": work, "events_by_kind": kinds, "asks_sent": asks}

# --- summarise
def pct(xs, p):
    if not xs: return None
    xs = sorted(xs); i = min(len(xs) - 1, math.ceil(p / 100 * len(xs)) - 1); return xs[i]
rows = [l.rstrip("\n").split("\t") for l in open(f"{OUT}/latency.tsv")][1:]
latency = {}
for kind in sorted({r[1] for r in rows}):
    xs = [float(r[2]) for r in rows if r[1] == kind]
    latency[kind] = {"n": len(xs), "p50_ms": pct(xs, 50), "p95_ms": pct(xs, 95),
                     "p99_ms": pct(xs, 99), "max_ms": max(xs)}

def parse_pidstat(path):
    cols, samples = None, []
    for line in open(path):
        parts = line.split()
        if line.startswith("#") and "Command" in line:
            cols = parts[1:]; continue
        if cols and parts and re.match(r"\d\d:\d\d:\d\d$", parts[0]) and len(parts) >= len(cols):
            d = dict(zip(cols, parts)); samples.append(d)
    return samples

def trajectory(path):
    s = parse_pidstat(path)
    if not s: return None
    t = [5.0 * i for i in range(len(s))]; cpu = [float(x["%CPU"]) for x in s]; rss = [float(x["RSS"]) for x in s]
    t0 = t[0]; xs = [(a - t0) / 60 for a in t]
    slope = None
    if len(xs) > 2 and xs[-1] > 0:
        mx, my = statistics.fmean(xs), statistics.fmean(rss)
        den = sum((x - mx) ** 2 for x in xs)
        slope = sum((x - mx) * (y - my) for x, y in zip(xs, rss)) / den if den else None
    third = max(1, len(rss) // 3)
    return {"samples": len(s), "minutes": round(xs[-1], 1), "cpu_mean_pct": round(statistics.fmean(cpu), 2),
            "cpu_p95_pct": pct(cpu, 95), "cpu_max_pct": max(cpu),
            "rss_first_kib": rss[0], "rss_max_kib": max(rss), "rss_last_kib": rss[-1],
            "rss_first_third_mean_kib": round(statistics.fmean(rss[:third])),
            "rss_last_third_mean_kib": round(statistics.fmean(rss[-third:])),
            "rss_slope_kib_per_min": None if slope is None else round(slope, 1)}

lt = time.localtime(T0); T0_SOD = lt.tm_hour * 3600 + lt.tm_min * 60 + lt.tm_sec + (T0 % 1)
with open(f"{OUT}/timeline.tsv", "w") as tl:
    tl.write("t_s\tprocess\tcpu_pct\trss_kib\n")
    for name in [n for n, _, _ in segments] + ["mock"]:
        day = 0; last = None
        for d in parse_pidstat(f"{OUT}/pidstat-{name}.txt"):
            h, m, sec = map(int, d["Time"].split(":")); sod = h * 3600 + m * 60 + sec + day
            if last is not None and sod < last: day += 86400; sod += 86400
            last = sod
            tl.write(f"{sod - T0_SOD:.0f}\t{name}\t{d['%CPU']}\t{d['RSS']}\n")
processes = {name: trajectory(f"{OUT}/pidstat-{name}.txt") for name, _, _ in segments}
processes["mock"] = trajectory(f"{OUT}/pidstat-mock.txt")
summary = {"minutes": MINUTES, "members": MEMBERS, "interval_s": INTERVAL, "size": f"{W}x{H}",
           "asks": asks, "squad_startup_s": round(startup1, 2),
           "resume_startup_s": None if resume_startup is None else round(resume_startup, 2),
           "latency": latency, "stalls_over_250ms": [{"t_s": round(a, 1), "kind": b, "ms": round(c_, 1)} for a, b, c_ in stalls],
           "checks": checks, "db": db, "processes": processes}
json.dump(summary, open(f"{OUT}/summary.json", "w"), indent=2)
log("summary written")
print(json.dumps({k: summary[k] for k in ("asks", "latency", "stalls_over_250ms", "db")}, indent=2))
for n, v in processes.items():
    print(n, v)
ok = (not fatal and all(c["found"] for c in checks["search"]) and all(c["page_changed"] for c in checks["paging"])
      and all(c["drawn"] for c in checks["resize"]) and work.get("failed", 0) == 0)
print("CHECKS", "PASS" if ok else "FAIL")
sys.exit(0 if ok else 1)
PY
status=$?
set -e
{
    echo "load_at_end=$(cat /proc/loadavg)"
    echo "--- busiest processes at end"
    ps -eo pcpu,rss,args --sort=-pcpu | head -8 | cut -c1-150
} >> "$out/environment.txt"
echo "Raw measurements: $out"
exit "$status"
