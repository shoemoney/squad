import subprocess, time, json
from pathlib import Path

def ci_active():
    result = subprocess.run(["pgrep", "-fl", "Runner.Worker|cargo-nextest|nextest"], capture_output=True, text=True)
    for line in result.stdout.splitlines():
        parts = line.split(None, 2)
        if len(parts) < 2:
            continue
        executable = parts[1]
        name = Path(executable).name
        if name == "Runner.Worker":
            return True
        if name in ("cargo-nextest", "nextest") and ("/Users/squad-ci/" in executable or "actions-runner" in executable):
            return True
    return False


def slots():
    ids = set()
    for name in ("cargo", "cargo-nextest"):
        result = subprocess.run(["pgrep", "-x", name], capture_output=True, text=True)
        ids.update(result.stdout.split())
    return len(ids)

prefix = ["nice", "-n", "15", "env", "-u", "NO_COLOR", "-u", "COLORTERM", "-u", "SQUAD_THEME", "-u", "COLORFGBG", "-u", "OPENROUTER_API_KEY", "-u", "OPENAI_API_KEY", "-u", "ANTHROPIC_API_KEY", "TMPDIR=/private/tmp", "CARGO_TARGET_DIR=/Users/shoemoney/squad-retirement-receipts-target", "CARGO_BUILD_JOBS=2", "RUST_TEST_THREADS=4"]
commands = [
("receipts-fmt",["cargo","fmt","--all","--check"]),
("receipts-clippy",["cargo","clippy","--workspace","--all-targets","--","-D","warnings"]),
("receipts-full",["cargo","test","-p","squad-agents","-p","squad-core","-p","squad-cli","-p","squad-tui","--no-fail-fast"]),
]

results = {}
for label, command in commands:
    while True:
        if ci_active() or slots() > 1:
            print("Waiting for CI/build slot before " + label, flush=True)
            time.sleep(15)
            continue
        evidence = subprocess.run(["pgrep", "-fl", "cargo|rustc"], capture_output=True, text=True)
        if ci_active() or slots() > 1:
            continue
        print("Preflight " + label + ": CI idle; nice 15; " + str(slots()) + " other Cargo/nextest processes", flush=True)
        print("\n".join(" ".join(line.split()[:2]) for line in evidence.stdout.splitlines()), flush=True)
        break
    with open("/tmp/squad-retirement-" + label + ".log", "w") as log:
        result = subprocess.run(prefix + command, stdout=log, stderr=subprocess.STDOUT)
    results[label] = result.returncode
    Path("/tmp/squad-receipts-final-results.json").write_text(json.dumps(results))
    print(label + " finished: " + str(result.returncode), flush=True)
    if result.returncode: break
