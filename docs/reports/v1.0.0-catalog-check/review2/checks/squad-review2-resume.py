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

prefix = ["nice", "-n", "15", "env", "-u", "NO_COLOR", "-u", "COLORTERM", "-u", "SQUAD_THEME", "-u", "COLORFGBG", "-u", "OPENROUTER_API_KEY", "-u", "OPENAI_API_KEY", "-u", "ANTHROPIC_API_KEY", "TMPDIR=/private/tmp", "CARGO_TARGET_DIR=/Users/shoemoney/squad-retirement-review2-target", "CARGO_BUILD_JOBS=2", "RUST_TEST_THREADS=4"]
commands = [('review2-format', ['cargo', 'fmt', '--all']), ('review2-fmt-check', ['cargo', 'fmt', '--all', '--check']), ('review2-clippy', ['cargo', 'clippy', '--workspace', '--all-targets', '--', '-D', 'warnings']), ('review2-protocol', ['cargo', 'test', '-p', 'squad-protocol']), ('review2-store', ['cargo', 'test', '-p', 'squad-store']), ('review2-agents', ['cargo', 'test', '-p', 'squad-agents']), ('review2-core-full', ['cargo', 'test', '-p', 'squad-core']), ('review2-proof-pending', ['cargo', 'test', '-p', 'squad-core', '--test', 'retirement_receipts', 'unapproved_keep_above_confirmation_threshold_forms_no_request']), ('review2-core-other', ['cargo', 'test', '-p', 'squad-core', '--', '--skip', 'automatic_alias_repair_without_a_price_bound_forms_no_request', '--skip', 'unapproved_keep_above_confirmation_threshold_forms_no_request']), ('review2-cli', ['cargo', 'test', '-p', 'squad-cli']), ('review2-tui', ['cargo', 'test', '-p', 'squad-tui']), ('review2-test-support', ['cargo', 'test', '-p', 'squad-test-support'])]

results = json.loads(Path('/tmp/squad-review2-check-results.json').read_text())
for label, command in commands:
    if label in results: continue
    while True:
        if ci_active() or slots() > 1:
            print("Waiting for CI/build slot before " + label, flush=True)
            time.sleep(15)
            continue
        evidence = subprocess.run(["pgrep", "-fl", "cargo|rustc"], capture_output=True, text=True)
        if ci_active() or slots() > 1:
            continue
        print("Preflight " + label + ": CI idle; nice 15; " + str(slots()) + " other Cargo/nextest processes", flush=True)
        print("\n".join(" ".join(line.split()[:2]) for line in evidence.stdout.splitlines() if line.split() and line.split()[0].isdigit()), flush=True)
        break
    with open("/tmp/squad-retirement-" + label + ".log", "w") as log:
        result = subprocess.run(prefix + command, stdout=log, stderr=subprocess.STDOUT)
    results[label] = result.returncode
    Path("/tmp/squad-review2-check-results.json").write_text(json.dumps(results))
    print(label + " finished: " + str(result.returncode), flush=True)

