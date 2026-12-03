#!/usr/bin/env python3
"""Run CLI examples against the review-kit loopback provider, without inherited config."""
import argparse
import json
import os
from pathlib import Path
import shlex
import sqlite3
import subprocess
import tempfile

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--binary", type=Path, required=True)
parser.add_argument("--provider", type=Path, required=True)
parser.add_argument("--scope", action="append", help="Run selected export scopes (default: all)")
args = parser.parse_args()
binary = str(args.binary.resolve())
provider = str(args.provider.resolve())
with tempfile.TemporaryDirectory(prefix="squad-cli-examples-") as temporary:
    root = Path(temporary)
    env = {"PATH": os.environ["PATH"], "HOME": str(root), "TERM": "dumb", "SQUAD_PING": "off", "SQUAD_CATALOG": "off"}
    fixture = subprocess.Popen([provider, "--scenario", "happy", "--delay-ms", "0"], stdout=subprocess.PIPE, text=True, env=env, cwd=root)
    try:
        for line in fixture.stdout:
            key, value = shlex.split(line.removeprefix("export ").strip())[0].split("=", 1)
            env[key] = value
            if key == "SQUAD_DEBATE_CONFIRM_USD":
                break
        if "OPENROUTER_BASE_URL" not in env or not env["OPENROUTER_BASE_URL"].startswith("http://127.0.0.1:"):
            raise SystemExit("fixture did not provide a loopback URL")
        data = root / "data"
        common = [binary, "--env-file", "/dev/null", "--data-dir", str(data), "--no-ping", "--no-catalog-update"]

        def run(command, expected=0, input=""):
            output = subprocess.run([*common, *command], env=env, cwd=root, input=input, capture_output=True, text=True, timeout=180)
            if output.returncode != expected:
                raise AssertionError(f"{command}: expected {expected}, got {output.returncode}\n{output.stdout[-2500:]}\n{output.stderr[-2500:]}")
            print("PASS", shlex.join(["squad", *command]), flush=True)
            return output

        for command in [["--version"], ["--help"], ["modes"], ["sessions"], ["theme", "list"], ["theme", "new", "cli-example", "--from", "dracula"], ["catalog"], ["doctor"], ["doctor", "--env"], ["doctor", "--online"], ["doctor", "--setup-status"], ["models"]]:
            run(command)
        initialize = {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "cli-offline-example", "version": "1"}}}
        run(["mcp"], input=json.dumps(initialize) + "\n" + json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n")
        # Setup correctly refuses a noninteractive terminal before any UI starts.
        run(["setup"], expected=2)
        for shell in ["bash", "zsh", "fish"]:
            run(["completions", shell])
        run(["man"])
        run(["catalog", "prove", "fixture/member0", "--max-usd", "0.05"])
        run(["send", "@all hello", "--json"])
        run(["export", "room", "--output", str(root / "transcript.md")])
        messages = {
            "debate": "@member0 @member1 $debate Compare designs @judge",
            "negative_nancy": "@all $negative_nancy Deploy without a rollback plan",
            "tournament": "@all $tournament Propose a service",
            "grill": "@member0 $grill",
            "census": "@all $census Build a database service",
            "crosscheck": "@all $crosscheck Maintain service.\n--\nKeep the service available; no extra staff.",
            "survey": "@all $survey Why test software?",
            "probe": "@all $probe Intermittent noise, fan ruled out, inspect indicator only",
            "forge": "@all $forge Write a concise announcement -- Keep it direct",
            "forecast": "@all $forecast Will the project launch by 2027-12-31?",
            "decide": "@all $decide Choose a database",
            "negotiate": "@all $negotiate Reliable delivery -- Supplier needs cash",
            "blow_it_up": "@all $blow_it_up ```All requests are accepted without authentication.``` -- access abuse",
            "trace": "@all $trace Retention\n--\nRecords are retained for thirty days.",
            "tune": "$TUNE_GENERATIONS=1 @all $tune PROMPT answer clearly\n--\nprovide helpful concise answers",
            "bass_ackwards_prd": "@all $bass_ackwards_prd a self-hosted status page for a small SaaS, live with alerts",
            "readback": "@all $readback The service retains records for thirty days.",
            "debug": "@all $debug DNS resolution fails",
            "rank": "@all $rank prioritize by user impact\n--\nRepair data loss\nImprove search\nRefresh icons",
        }
        for scope, message in messages.items():
            if args.scope and scope not in args.scope:
                continue
            data = root / scope
            common[4] = str(data)
            if scope == "grill":
                run(["send", "@member0 Build a database service", "--json"])
            result = run(["send", message, "--yes", "--json"], expected=1 if scope == "debug" else 0)
            if scope == "debug" and '"type":"contest.awaiting_human"' not in result.stdout:
                raise AssertionError("debug must pause for the human's observation")
            rows = []
            for database in data.glob("sessions/*/squad.db"):
                with sqlite3.connect(f"file:{database}?mode=ro", uri=True) as db:
                    if not db.execute("SELECT 1 FROM sqlite_schema WHERE name='events'").fetchall():
                        continue
                    rows = db.execute("SELECT payload FROM events WHERE kind=? ORDER BY seq DESC", (scope + ".state",)).fetchall()
                if rows:
                    break
            if not rows:
                raise AssertionError(f"no {scope} state: {result.stdout[-4000:]}")
            payload = json.loads(rows[0][0])
            contest = payload.get("contestId") or payload.get("debateId")
            run(["-r", database.parent.name, "export", scope, contest])

        common[4] = str(root / "planning")
        run(["run", "plan", "Build a task service", "--output", str(root / "service-prd.md"), "--json"])
    finally:
        fixture.terminate()
        fixture.wait(timeout=10)
