#!/usr/bin/env python3
"""Binary-only MCP/data gate. No inherited credentials, packages or provider access.

SQUAD_E2E_FIXTURE selects the repository's mock_openrouter executable.
SQUAD_E2E_V080 selects the checksum-verified release executable (see fetch-v080.py).
SQUAD_E2E_RESULT selects the JSON report destination. Missing prerequisites fail.
"""
import asyncio
import contextlib
import hashlib
import fcntl
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import random
import re
import sqlite3
import struct
import sys
import tempfile
import termios
import threading
import time
import urllib.error
import urllib.request
import uuid

ROOT = Path(__file__).resolve().parents[2]
PROTOCOL = "2025-11-25"
DIRECT = ["squad_negative_nancy", "squad_blow_it_up", "squad_tournament",
          "squad_grill", "squad_forge"]
LEGACY = ["squad_roster", "squad_ask", "squad_tournament_start",
          "squad_contest_confirm", "squad_contest_cancel", "squad_contest_status",
          "squad_contest_result", "squad_contests_list"]
BINARY = None
FIXTURE = None
RESULTS = {}
EXPECTED_FAILURES = {}
RELEASE_EVIDENCE = {}


def check(condition, message):
    if not condition:
        raise AssertionError(message)


def http(url, value=None, headers=None, wanted=None):
    """Read one RPC response from JSON or SSE without waiting for SSE EOF."""
    data = None if value is None else json.dumps(value).encode()
    request = urllib.request.Request(url, data=data, headers=headers or {})
    # Explicitly bypass user proxy configuration for fixture traffic.
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
    try:
        response = opener.open(request, timeout=90)
    except urllib.error.HTTPError as error:
        return error.code, dict(error.headers), error.read().decode()
    with response:
        if "text/event-stream" in response.headers.get("Content-Type", ""):
            for line in response:
                if line.startswith(b"data:"):
                    if not line[5:].strip():
                        continue
                    message = json.loads(line[5:])
                    if message.get("id") == wanted:
                        return response.status, dict(response.headers), message
            raise AssertionError("SSE closed before RPC response")
        body = response.read()
        return response.status, dict(response.headers), json.loads(body) if body else None


class Provider:
    def __init__(self, scenario="happy", delay=0, members=3):
        self.scenario, self.delay, self.members = scenario, delay, members

    async def __aenter__(self):
        self.process = await asyncio.create_subprocess_exec(
            str(FIXTURE), "--scenario", self.scenario, "--delay-ms", str(self.delay),
            "--members", str(self.members), env={"PATH": "/usr/bin:/bin"},
            stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE)
        line = await asyncio.wait_for(self.process.stdout.readline(), 15)
        match = re.fullmatch(rb"export OPENROUTER_BASE_URL='(http://127\.0\.0\.1:\d+/api/v1/)'\n", line)
        check(match, "fixture did not announce a loopback URL")
        self.base = match[1].decode()
        self.control = self.base.removesuffix("api/v1/") + "fixture/"
        return self

    def env(self, home, **extra):
        return {"HOME": str(home), "PATH": "/usr/bin:/bin", "SQUAD_PING": "off",
                "SQUAD_CATALOG": "off", "OPENROUTER_BASE_URL": self.base,
                "OPENROUTER_API_KEY": "fixture-key",
                **{f"SQUAD_MODEL_MEMBER{i}": f"fixture/member{i}" for i in range(self.members)},
                "SQUAD_JUDGE_MODEL": "fixture/judge", "SQUAD_ROUNDS": "1",
                "SQUAD_DEBATE_CONFIRM_USD": "100000", "SQUAD_DAILY_MAX_USD": "200",
                **extra}

    async def traffic(self):
        status, _, body = await asyncio.to_thread(http, self.control + "traffic")
        check(status == 200 and isinstance(body.get("chat"), list), "fixture traffic unavailable")
        return body["chat"]

    async def __aexit__(self, *_):
        self.process.terminate()
        await asyncio.wait_for(self.process.wait(), 10)


class BillingProxy:
    """Loopback fixture adapter with deterministic charges near the daily cap."""
    def __init__(self, provider):
        self.provider = provider

    def __enter__(self):
        self.original = self.provider.base
        upstream = self.original.removesuffix("api/v1/")

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *_):
                pass

            def do_GET(self):
                self.forward()

            def do_POST(self):
                self.forward()

            def forward(self):
                if not self.path.startswith("/api/v1/"):
                    self.send_error(404)
                    return
                body = self.rfile.read(int(self.headers.get("Content-Length", "0")))
                request = urllib.request.Request(upstream + self.path.lstrip("/"),
                    data=body if self.command == "POST" else None, method=self.command,
                    headers={"Content-Type": "application/json", "Authorization": "Bearer fixture-key"})
                opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
                with opener.open(request, timeout=10) as response:
                    data = response.read()
                    # Both streamed usage and the accounting lookup agree.
                    data = re.sub(rb'("(?:cost|total_cost)"\s*:\s*)(?:0\.000045|4\.5e-5)', rb'\g<1>0.02', data)
                    self.send_response(response.status)
                    self.send_header("Content-Type", response.headers.get("Content-Type", "application/json"))
                    self.send_header("Content-Length", str(len(data)))
                    self.end_headers()
                    self.wfile.write(data)

        self.server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()
        self.provider.base = f"http://127.0.0.1:{self.server.server_port}/api/v1/"
        return self

    def __exit__(self, *_):
        self.server.shutdown()
        self.server.server_close()
        self.thread.join(timeout=5)
        self.provider.base = self.original


class Server:
    def __init__(self, home, provider, transport="stdio", binary=None, **env):
        self.home, self.provider, self.transport = Path(home), provider, transport
        self.binary, self.env = binary or BINARY, provider.env(home, **env)
        self.seq, self.pending, self.progress = 0, {}, []
        self.notifications = []

    async def __aenter__(self):
        args = [str(self.binary), "--env-file", "/dev/null", "--data-dir", "room", "mcp",
                "--allow-self-confirm", "--allow-path", "."]
        if self.transport == "http":
            token = self.home / "http-token"
            token.write_text("e2e-synthetic-token-0123456789abcdef")
            token.chmod(0o600)
            args += ["--http", "127.0.0.1:0", "--token-file", str(token)]
        self.error_log = open(self.home / f"{self.transport}-stderr.log", "ab")
        self.process = await asyncio.create_subprocess_exec(
            *args, cwd=self.home, env=self.env, stdin=asyncio.subprocess.PIPE,
            stdout=asyncio.subprocess.PIPE,
            stderr=asyncio.subprocess.PIPE if self.transport == "http" else self.error_log)
        if self.transport == "http":
            while True:
                line = await asyncio.wait_for(self.process.stderr.readline(), 20)
                check(line, "HTTP server exited before binding")
                self.error_log.write(line)
                if line.startswith(b"Squad MCP HTTP listening on "):
                    self.url = "http://" + line.decode().strip().split(" on ", 1)[1]
                    break
            self.drain = asyncio.create_task(self.drain_stderr())
            self.headers = {"Accept": "application/json, text/event-stream",
                            "Content-Type": "application/json",
                            "Authorization": "Bearer e2e-synthetic-token-0123456789abcdef"}
        else:
            self.reader = asyncio.create_task(self.read())
        result = await self.call("initialize", {"protocolVersion": PROTOCOL, "capabilities": {},
                                 "clientInfo": {"name": "mcp-data-e2e", "version": "1"}})
        check(result["serverInfo"]["name"] == "squad", "wrong server")
        await self.notify("notifications/initialized", {})
        return self

    async def drain_stderr(self):
        while line := await self.process.stderr.readline():
            self.error_log.write(line)

    async def read(self):
        try:
            while line := await self.process.stdout.readline():
                message = json.loads(line)
                if "id" in message:
                    self.pending.pop(message["id"]).set_result(message)
                else:
                    self.notifications.append(message)
                    if message.get("method") == "notifications/progress":
                        self.progress.append(message)
            raise RuntimeError("MCP stdout closed before reply")
        except Exception as error:
            for future in self.pending.values():
                if not future.done():
                    future.set_exception(error)

    async def send(self, message):
        if self.transport == "stdio":
            self.process.stdin.write(json.dumps(message).encode() + b"\n")
            await self.process.stdin.drain()
        else:
            status, headers, body = await asyncio.to_thread(
                http, self.url, message, self.headers, message.get("id"))
            check(status in (200, 202), f"HTTP {status}: {str(body)[:600]}")
            session = next((v for k, v in headers.items() if k.lower() == "mcp-session-id"), None)
            if session:
                self.headers["Mcp-Session-Id"] = session
                self.headers["MCP-Protocol-Version"] = PROTOCOL
            return body

    async def notify(self, method, params):
        await self.send({"jsonrpc": "2.0", "method": method, "params": params})

    async def call(self, method, params):
        self.seq += 1
        number = self.seq
        message = {"jsonrpc": "2.0", "id": number, "method": method, "params": params}
        if self.transport == "stdio":
            future = asyncio.get_running_loop().create_future()
            self.pending[number] = future
            await self.send(message)
            response = await asyncio.wait_for(future, 90)
        else:
            response = await self.send(message)
        check(response["id"] == number, "response id mismatch")
        check("error" not in response, f"RPC error: {response}")
        return response["result"]

    async def tool(self, name, args, error=False):
        result = await self.call("tools/call", {"name": name, "arguments": args,
                                                "_meta": {"progressToken": "e2e"}})
        diagnostic = result.get("structuredContent", result)
        if isinstance(diagnostic, dict):
            important = {k: v for k, v in diagnostic.items() if k in (
                "code", "message", "status", "summary", "terminal_reason", "errors", "replies")}
            diagnostic = important or diagnostic
        check((result.get("isError") is True) == error, f"{name}: {str(diagnostic)[:1600]}")
        content = result.get("structuredContent")
        if error and content is None:
            check(result.get("content"), "error has no explanation")
            return {"message": result["content"][0].get("text", "")}
        check(isinstance(content, dict), f"missing structured content: {result}")
        return content

    async def __aexit__(self, *_):
        if self.transport == "stdio":
            self.process.stdin.close()
        else:
            self.process.terminate()
        try:
            await asyncio.wait_for(self.process.wait(), 12)
        except asyncio.TimeoutError:
            self.process.kill()
            await self.process.wait()
            raise AssertionError("server did not stop within 12 seconds")
        if self.transport == "stdio":
            await self.reader
        else:
            await self.drain
        self.error_log.close()


async def cli(home, provider, *args, binary=None, config_file=None, **env):
    process = await asyncio.create_subprocess_exec(
        str(binary or BINARY), "--env-file", str(config_file or "/dev/null"), "--data-dir", "room", *args,
        cwd=home, env=provider.env(home, **env), stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE)
    try:
        out, err = await asyncio.wait_for(process.communicate(), 120)
    except BaseException:
        process.kill()
        await process.wait()
        raise
    return process.returncode, out.decode(), err.decode()


def database(home):
    paths = list((Path(home) / "room").glob("sessions/*/squad.db"))
    if not paths and (Path(home) / "room/squad.db").exists():
        paths = [Path(home) / "room/squad.db"]
    check(len(paths) == 1, f"expected one session, found {len(paths)}")
    return sqlite3.connect(f"file:{paths[0]}?mode=ro", uri=True)


def ledger(home, idle=True, cap=200_000_000):
    with database(home) as db:
        check(db.execute("PRAGMA integrity_check").fetchone() == ("ok",), "database corruption")
        check(not db.execute("PRAGMA foreign_key_check").fetchall(), "foreign key loss")
        for day, spent, reserved, unknown in db.execute("SELECT * FROM spend_daily"):
            check(min(spent, reserved, unknown) >= 0, "negative ledger")
            check(spent + reserved <= cap, f"daily cap exceeded: {spent}+{reserved}>{cap}")
            held = db.execute("SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE day=?", (day,)).fetchone()[0]
            check(reserved == held, f"reservation mismatch: {reserved} != {held}")
            actual = db.execute("SELECT COALESCE(SUM(reported_cost_micros),0) FROM attempts WHERE day=?", (day,)).fetchone()[0]
            check(spent == actual, f"spend mismatch / double count: {spent} != {actual}")
            if idle:
                check(reserved == 0, f"leaked reservation: {reserved}")
        return db.execute("SELECT COUNT(*) FROM attempts").fetchone()[0]


def direct_args(name):
    args = {"subject": "Build a database with authentication and rollback.",
            "members": ["member0", "member1", "member2"], "max_usd": 100}
    if name in ("squad_negative_nancy", "squad_grill"):
        args["rounds"] = 1
    return args


async def terminal(server, run):
    for _ in range(600):
        state = await server.tool("squad_contest_status", {"run_id": run})
        if state["status"] not in ("running", "pending_confirmation"):
            return state
        await asyncio.sleep(.05)
    raise AssertionError("run never became terminal")


async def protocol_case(transport, name):
    with tempfile.TemporaryDirectory(prefix="squad-e2e-") as directory:
        home = Path(directory).resolve()
        async with Provider() as provider, Server(
                home, provider, transport,
                SQUAD_DEBATE_CONFIRM_USD="0" if name in (
                    "squad_contest_confirm", "squad_contest_cancel") else "100000") as server:
            tools = (await server.call("tools/list", {}))["tools"]
            schema = next(t["inputSchema"] for t in tools if t["name"] == name)
            count = len(await provider.traffic())
            # Every field gets a wrong JSON type, including optional fields.
            baseline = (direct_args(name) if name in DIRECT else
                        {"prompt": "Plan a database.", "participants": ["member0", "member1", "member2"]}
                        if name in ("squad_ask", "squad_tournament_start") else
                        {"run_id": "019a0000-0000-7000-8000-000000000001", "confirm": True}
                        if name == "squad_contest_confirm" else
                        {"run_id": "019a0000-0000-7000-8000-000000000001"}
                        if name in ("squad_contest_cancel", "squad_contest_status", "squad_contest_result") else {})
            for field, prop in schema.get("properties", {}).items():
                result = await server.tool(name, {**baseline, field: {"wrong": "type"}}, error=True)
                check("not found" not in result.get("message", "").lower(), f"{name}.{field} bypassed type validation")
            for hostile in ({"unexpected": "../outside"}, {"run_id": "../outside"},
                            {"subject": "x", "path": "/etc/passwd"}):
                await server.tool(name, hostile, error=True)
            check(len(await provider.traffic()) == count, "invalid/hostile input spent money")
            if name in DIRECT:
                result = await server.tool(name, direct_args(name))
                check(result["status"] == "COMPLETE", f"incomplete direct result: {result}")
                for field in ("summary", "status", "report_path", "findings", "cost"):
                    check(field in result, f"missing {field}")
                check(result["cost"]["calls"] > 0, "missing call count")
                check(result["cost"]["costUsd"] > 0, "synthetic paid call not counted")
                check(result["cost"]["costUsd"] <= 100, "per-run ceiling exceeded")
                report = Path(result["report_path"])
                check(report.is_relative_to(home), "report escaped isolated home")
                check(report.is_file() and report.read_text(), "report file missing")
                check("fixture-key" not in report.read_text(), "credential leaked into report")
                if transport == "stdio":
                    check(server.progress, "no progress messages")
            elif name == "squad_roster":
                result = await server.tool(name, {})
                check(len(result["participants"]) >= 3, "missing roster")
                check("dailySpend" in result and "models" in result, "missing prices/ledger")
                check(result["dailySpend"]["spentUsd"] == 0 and result["dailySpend"]["reservedUsd"] == 0,
                      "new read-only roster changed spending")
                check(result["dailySpend"]["limitUsd"] == 200, "daily limit display incorrect")
                for model in result["models"]:
                    check(model["pricing"]["prompt"] == "0.000001" and model["pricing"]["completion"] == "0.000002",
                          "displayed model price differs from fixture catalog")
            elif name == "squad_contests_list":
                check((await server.tool(name, {}))["runs"] == [], "new session has runs")
            else:
                start_name = "squad_tournament_start" if name == "squad_tournament_start" else "squad_ask"
                start = await server.tool(start_name, {"prompt": "Plan a database with rollback.",
                                                      "participants": ["member0", "member1", "member2"]})
                run = {"run_id": start["runId"]}
                if name == "squad_contest_cancel":
                    check((await server.tool(name, run))["status"] == "cancelled", "cancel failed")
                elif name == "squad_contest_confirm":
                    await server.tool(name, {**run, "confirm": True})
                    check((await terminal(server, start["runId"]))["status"] in ("complete", "completed"), "confirm failed")
                else:
                    state = await terminal(server, start["runId"])
                    check(state["status"] in ("complete", "completed"), f"run failed: {state}")
                    result = await server.tool("squad_contest_result", run)
                    check(result, "result empty")
            await asyncio.sleep(.1)
        ledger(home)


async def daily_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-daily-") as directory:
        async with Provider() as provider, Server(directory, provider, transport,
                                                 SQUAD_DAILY_MAX_USD="0.000001") as server:
            for name in DIRECT:
                result = await server.tool(name, direct_args(name), error=True)
                check(result["code"] == "DAILY_MAX_REACHED", f"wrong daily refusal: {result}")
            for name in ("squad_ask", "squad_tournament_start"):
                result = await server.tool(name, {"prompt": "Plan.", "confirm": True}, error=True)
                check(result["code"] == "DAILY_MAX_REACHED", f"wrong daily refusal: {result}")
            check(not await provider.traffic(), "daily refusal sent completion")
        ledger(directory, cap=1)


async def cumulative_daily_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-cumulative-daily-") as directory:
        async with Provider() as provider:
            with BillingProxy(provider):
                async with Server(directory, provider, transport, SQUAD_DAILY_MAX_USD="0.06") as server:
                    for i in range(2):
                        run = await server.tool("squad_ask", {"prompt": f"Bounded paid question {i}",
                            "participants": ["member0"], "confirm": True})
                        state = await terminal(server, run["runId"])
                        check(state["status"] == "complete" and state["usage"]["costUsd"] == .02,
                              f"billing fixture charge not exercised: {state}")
                        ledger(directory, cap=60_000)
                    before = len(await provider.traffic())
                    error = await server.tool("squad_ask", {"prompt": "Refuse before oversubscribing", "participants": ["member0"],
                                                            "confirm": True}, error=True)
                    check(error["code"] == "DAILY_MAX_REACHED", "cumulative daily cap ignored")
                    check(len(await provider.traffic()) == before, "cumulative refusal dispatched provider work")
                    ledger(directory, cap=60_000)


async def concurrency_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-concurrent-") as directory:
        async with Provider(delay=100) as provider, Server(directory, provider, transport) as server:
            runs = await asyncio.gather(*(server.tool("squad_ask", {"prompt": f"Question {i}",
                                          "participants": [f"member{i}"]}) for i in range(2)))
            check(runs[0]["runId"] != runs[1]["runId"], "concurrent calls conflated")
            states = await asyncio.gather(*(terminal(server, r["runId"]) for r in runs))
            check(all(s["status"] in ("complete", "completed") for s in states), f"concurrent failure: {states}")
        ledger(directory)


async def cancellation_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-cancel-") as directory:
        async with Provider(delay=1500) as provider:
            async with Server(directory, provider, transport) as server:
                pending = asyncio.create_task(server.tool(DIRECT[0], direct_args(DIRECT[0])))
                for _ in range(400):
                    if await provider.traffic():
                        break
                    await asyncio.sleep(.02)
                check(await provider.traffic(), "no in-flight provider call to cancel")
                request_id = server.seq
                await server.notify("notifications/cancelled", {"requestId": request_id, "reason": "e2e"})
                # A cancelled RPC may legitimately produce no response.
                await asyncio.sleep(2)
                count = len(await provider.traffic())
                ledger(directory)
                await asyncio.sleep(2)
                check(len(await provider.traffic()) == count, "provider calls continued after cancellation")
                pending.cancel()
                with contextlib.suppress(asyncio.CancelledError):
                    try:
                        await pending
                    except AssertionError as error:
                        check(str(error) == "SSE closed before RPC response", str(error))
            ledger(directory)


async def export_case():
    with tempfile.TemporaryDirectory(prefix="squad-export-") as directory:
        home = Path(directory)
        async with Provider() as provider:
            async with Server(home, provider) as server:
                run = await server.tool("squad_ask", {"prompt": "E2E_TRANSCRIPT_SENTINEL", "participants": ["member0"]})
                await terminal(server, run["runId"])
            count = len(await provider.traffic())
            before = database(home).execute("SELECT * FROM events ORDER BY seq").fetchall()
            code, stdout, stderr = await cli(home, provider, "export", "room")
            check(code == 0 and "E2E_TRANSCRIPT_SENTINEL" in stdout, f"stdout export failed: {stderr}")
            output = home / "transcript.md"
            code, out, err = await cli(home, provider, "export", "room", "-o", str(output))
            check(code == 0 and output.read_text() == stdout, f"file roundtrip failed: {err}")
            check(out.strip() == str(output), "export stdout did not contain destination")
            check(output.stat().st_mode & 0o077 == 0, "export permissions not private")
            link = home / "link.md"
            link.symlink_to(output)
            code, _, _ = await cli(home, provider, "export", "room", "-o", str(link))
            check(code != 0 and output.read_text() == stdout, "symlink export clobbered data")
            async with Server(home, provider) as server:
                result = await server.tool("squad_contest_result", {"run_id": run["runId"]})
                check(result["status"] == "complete", "resumed run lost")
            check(database(home).execute("SELECT * FROM events WHERE seq<=? ORDER BY seq", (before[-1][0],)).fetchall() == before,
                  "event replay changed committed events")
            check(len(await provider.traffic()) == count, "export/resume spent money")
            await save_binary_result(home, provider, "message")
            check(len(await provider.traffic()) == count, "saving ordinary reply generated provider calls")


async def money_property_case():
    """Seeded stateful property against actual processes and one durable ledger.

    Each operation reopens the same session. Provider choice injects real failures
    and fail-over without editing application rows or calling the library.
    """
    for seed in range(4):
        rng = random.Random(seed)
        with tempfile.TemporaryDirectory(prefix="squad-ledger-") as directory:
            async with Provider() as happy, Provider("server-500") as failed, Provider("nancy-all-format") as exhausted:
                previous = []
                actions = ["complete", "decline", "cancel", "retry", "fail", "failover", "resume"]
                # Every operation occurs at least once; its order and subsequent
                # choices vary reproducibly. Failed/replaced work survives resume.
                sequence = actions + [rng.choice(actions) for _ in range(14)]
                rng.shuffle(sequence)
                for index, action in enumerate(sequence):
                    provider = exhausted if action == "failover" else failed if action == "fail" else happy
                    async with Server(directory, provider, SQUAD_DEBATE_CONFIRM_USD="0") as server:
                        if action == "resume":
                            count = len(await provider.traffic())
                            await server.tool("squad_roster", {})
                            for run in previous:
                                await server.tool("squad_contest_result", {"run_id": run})
                            check(len(await provider.traffic()) == count, "resume repeated provider work")
                        elif action == "failover":
                            result = await server.tool(DIRECT[0], direct_args(DIRECT[0]))
                            check(result["status"] in ("PARTIAL", "FAILED"), "exhausted author reported success")
                            with database(directory) as db:
                                count = db.execute("SELECT COUNT(*) FROM work WHERE json_type(scheduling_meta,'$.replacedBy')='text'").fetchone()[0]
                                check(count > 0, "property fail-over did not exercise replacement")
                        else:
                            args = {"prompt": f"seed {seed}, step {index}",
                                    "request_id": str(uuid.UUID(int=rng.getrandbits(128))),
                                    "participants": [f"member{rng.randrange(3)}"]}
                            start = await server.tool("squad_ask", args)
                            ledger(directory, idle=False)
                            if action == "retry":
                                attempts_before = ledger(directory, idle=False)
                                again = await server.tool("squad_ask", args)
                                check(start["runId"] == again["runId"], "retry created a second run")
                                check(ledger(directory, idle=False) == attempts_before,
                                      "retry dispatched a provider attempt before confirmation")
                            run = {"run_id": start["runId"]}
                            if action == "cancel":
                                await server.tool("squad_contest_cancel", run)
                            else:
                                await server.tool("squad_contest_confirm", {**run, "confirm": action != "decline"})
                            state = await terminal(server, start["runId"])
                            if action == "fail":
                                check(state["status"] == "failed", "failure injection did not fail the run")
                            previous.append(start["runId"])
                        ledger(directory)
                    ledger(directory)


async def released_case():
    old = os.environ.get("SQUAD_E2E_V080")
    check(old and Path(old).is_file(), "v0.8.0 release prerequisite missing: run scripts/e2e/fetch-v080.py CACHE")
    old = Path(old).resolve()
    receipt = json.loads((old.parent / "verified-release.json").read_text())
    check(receipt["version"] == "v0.8.0" and receipt["binary_sha256"] == hashlib.sha256(old.read_bytes()).hexdigest(),
          "release verification receipt does not match executable")
    with tempfile.TemporaryDirectory(prefix="squad-upgrade-") as directory:
        async with Provider() as provider:
            # Real sessions and replies are created exclusively by the release process.
            async with Server(directory, provider, binary=old) as server:
                run = await server.tool("squad_ask", {"prompt": "RELEASED_V080_KEEP_ME", "participants": ["member0"]})
                await terminal(server, run["runId"])
            with database(directory) as db:
                version = db.execute("PRAGMA user_version").fetchone()[0]
                events = db.execute("SELECT * FROM events ORDER BY seq").fetchall()
                history = db.execute("SELECT * FROM history ORDER BY pos").fetchall()
                attempts = db.execute("SELECT * FROM attempts ORDER BY work_id,attempt").fetchall()
            check(events and history and attempts, "release did not create real durable content")
            async with Server(directory, provider) as server:
                result = await server.tool("squad_contest_result", {"run_id": run["runId"]})
                check(result["status"] == "complete", "upgrade lost completed run")
                new = await server.tool("squad_ask", {"prompt": "Continue after upgrade", "participants": ["member1"]})
                await terminal(server, new["runId"])
            with database(directory) as db:
                current_version = db.execute("PRAGMA user_version").fetchone()[0]
                RELEASE_EVIDENCE.update({"releasedVersion": "v0.8.0", "releasedSchema": version,
                                         "currentSchema": current_version, "schemaVersionChanged": current_version != version,
                                         "releaseReceipt": receipt})
                check(current_version >= version, "schema went backwards")
                check(db.execute("SELECT * FROM events WHERE seq<=? ORDER BY seq", (events[-1][0],)).fetchall() == events, "upgrade lost events")
                check(db.execute("SELECT * FROM history WHERE pos<=? ORDER BY pos", (history[-1][0],)).fetchall() == history, "upgrade lost history")
                for row in attempts:
                    check(db.execute("SELECT * FROM attempts WHERE work_id=? AND attempt=?", row[:2]).fetchone() == row, "upgrade lost money")
            ledger(directory)


def followup_schema(db):
    """Historical v24 layout, independently assembled before binary migration."""
    definition = db.execute("SELECT sql FROM sqlite_schema WHERE name='work'").fetchone()[0]
    definition = definition[definition.index('('):].replace(
        "context_id = target", """context_id = target
        OR (kind='reply' AND contest_id IS NULL AND step_id IS NULL
            AND context_id='followup:' || trigger_event_id || ':' || target)
        OR (kind IN ('reply','debate.turn') AND contest_id IS NOT NULL AND step_id IS NULL
            AND context_id='contest:' || contest_id || ':followup:' || target)""")
    dependents = db.execute("SELECT sql FROM sqlite_schema WHERE tbl_name='work' AND type IN ('index','trigger') AND sql IS NOT NULL").fetchall()
    db.executescript("PRAGMA legacy_alter_table=ON; CREATE TABLE work_followup " + definition +
                     "; INSERT INTO work_followup SELECT * FROM work; DROP TABLE work; ALTER TABLE work_followup RENAME TO work;" +
                     "\n".join(row[0] + ";" for row in dependents) + "PRAGMA legacy_alter_table=OFF;")


SCHEMA_SHAPES = {}


async def migration_case(version, nancy_branch=False):
    with tempfile.TemporaryDirectory(prefix="squad-schema-") as directory:
        home = Path(directory)
        (home / "room").mkdir()
        with sqlite3.connect(home / "room/squad.db") as db:
            for migration in sorted((ROOT / "crates/squad-store/migrations").glob("*.sql")):
                number = int(migration.name[:4])
                if number > version:
                    break
                if number == 25:
                    followup_schema(db)
                db.executescript(migration.read_text())
            if version == 24:
                if nancy_branch:
                    db.executescript((ROOT / "crates/squad-store/migrations/0025_negative_nancy.sql").read_text())
                else:
                    followup_schema(db)
            db.execute(f"PRAGMA user_version={version}")
            # Retain real historical schema objects and application-independent
            # sentinel data. The release test separately proves real old events.
            db.executescript("CREATE TABLE e2e_preserve(value TEXT); INSERT INTO e2e_preserve VALUES ('KEEP'); CREATE INDEX e2e_work_custom ON work(target);")
            objects = db.execute("SELECT type,name,sql FROM sqlite_schema WHERE sql IS NOT NULL ORDER BY type,name").fetchall()
            SCHEMA_SHAPES[f"v{version}" + ("-nancy" if nancy_branch else "")] = objects
        async with Provider() as provider, Server(home, provider) as server:
            await server.tool("squad_roster", {})
            run = await server.tool("squad_ask", {"prompt": f"After migration v{version}", "participants": ["member0"]})
            state = await terminal(server, run["runId"])
            check(state["status"] == "complete", f"v{version} cannot run after migration")
        with database(home) as db:
            check(db.execute("PRAGMA user_version").fetchone() == (26,), "migration did not reach latest schema")
            check(db.execute("SELECT value FROM e2e_preserve").fetchall() == [("KEEP",)], "migration lost sentinel")
            check(db.execute("SELECT COUNT(*) FROM sqlite_schema WHERE name='e2e_work_custom'").fetchone() == (1,), "migration lost custom work index")
        ledger(home)


async def auth_case():
    with tempfile.TemporaryDirectory(prefix="squad-auth-") as directory:
        async with Provider() as provider, Server(directory, provider, "http") as server:
            message = {"jsonrpc": "2.0", "id": 40, "method": "initialize", "params": {
                "protocolVersion": PROTOCOL, "capabilities": {}, "clientInfo": {"name": "hostile", "version": "1"}}}
            for auth in (None, "Bearer wrong", "Basic invalid"):
                headers = {"Accept": "application/json, text/event-stream", "Content-Type": "application/json"}
                if auth:
                    headers["Authorization"] = auth
                status, _, _ = await asyncio.to_thread(http, server.url, message, headers, 40)
                check(status == 401, f"unauthorized client received {status}")
            headers = {**server.headers, "Origin": "https://hostile.example"}
            status, _, _ = await asyncio.to_thread(http, server.url, message, headers, 40)
            check(status == 403, f"untrusted origin received {status}")
            check(not await provider.traffic(), "auth refusal made provider calls")


async def newer_schema_case(released=False):
    with tempfile.TemporaryDirectory(prefix="squad-future-schema-") as directory:
        async with Provider() as provider:
            async with Server(directory, provider) as server:
                await server.tool("squad_roster", {})
            db_path = next((Path(directory) / "room").glob("sessions/*/squad.db"))
            # The release and current build may share a schema version. Model
            # a strictly newer schema header to exercise both version guards.
            with sqlite3.connect(db_path) as db:
                db.execute("PRAGMA user_version=999")
            old = Path(os.environ["SQUAD_E2E_V080"]) if released else BINARY
            before = hashlib.sha256(db_path.read_bytes()).hexdigest()
            async with Server(directory, provider, binary=old) as server:
                error = await server.tool("squad_roster", {}, error=True)
            check(hashlib.sha256(db_path.read_bytes()).hexdigest() == before, "newer database changed after refusal")
            message = error.get("message", "").lower()
            check("newer" in message and "upgrade" in message,
                  "E2E-DATA-002: newer schema has no clear upgrade diagnostic: " + message)


async def paths_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-paths-") as directory:
        home = Path(directory).resolve()
        (home / "plan.md").write_text("Build a database with authentication and rollback.")
        (home / "empty.md").write_text("")
        (home / "binary.md").write_bytes(b"\xff\xfe")
        (home / "oversized.md").write_text("x" * 1048577)
        (home / "folder").mkdir()
        (home / "link.md").symlink_to("/etc/passwd")
        os.mkfifo(home / "pipe.md")
        async with Provider() as provider, Server(home, provider, transport) as server:
            before = len(await provider.traffic())
            for path in ("../outside.md", "/etc/passwd", "link.md", "pipe.md", "folder", "empty.md",
                         "binary.md", "oversized.md", "missing.md", "folder/../plan.md", ".env"):
                try:
                    result = await server.tool(DIRECT[0], {"path": path, "max_usd": 100}, error=True)
                except AssertionError as error:
                    raise AssertionError(f"path {path}: {error}") from error
                check(len(json.dumps(result)) < 16384, "refusal echoed hostile input")
            check(len(await provider.traffic()) == before, "path refusal sent provider traffic")
            result = await server.tool(DIRECT[0], {"path": "plan.md", "focus": "rollback",
                "members": ["member0", "member1", "member2"], "rounds": 1, "max_usd": 100})
            check(result["status"] == "COMPLETE", "allowed UTF-8 file rejected")
            # Returned report_path is a supported chaining input.
            chained = await server.tool("squad_grill", {"path": result["report_path"], "rounds": 1,
                "members": ["member0", "member1"], "max_usd": 100})
            check(chained["status"] == "COMPLETE", "saved report could not be re-read")
        ledger(home)


async def removed_model_case():
    with tempfile.TemporaryDirectory(prefix="squad-delisted-") as directory:
        async with Provider() as provider:
            async with Server(directory, provider) as server:
                roster = await server.tool("squad_roster", {})
                check(any(m.get("model", m.get("resolvedSlug")) == "fixture/member0" for m in roster["models"]),
                      f"initial model missing: {roster['models']}")
            status, _, _ = await asyncio.to_thread(http, provider.control + "remove-model", "fixture/member0")
            check(status == 200, "fixture removal failed")
            async with Server(directory, provider) as server:
                error = await server.tool("squad_roster", {}, error=True)
                check("fixture/member0" in error.get("message", ""), "missing model error has no model ID")
            check(not await provider.traffic(), "delisted model sent a completion")
            ledger(directory)


async def catalog_case():
    with tempfile.TemporaryDirectory(prefix="squad-catalog-") as directory:
        async with Provider("mcp-free") as provider:
            env = {"SQUAD_CATALOG": "on", "SQUAD_TEST_CATALOG_MODELS_URL": provider.base + "models",
                   "SQUAD_TEST_CATALOG_HINTS_URL": provider.control + "catalog-hints"}
            code, builtin, err = await cli(directory, provider, "catalog", SQUAD_CATALOG="off")
            check(code == 0 and "proven" in builtin.lower(), f"builtin catalog failed: {err}")
            check(not (Path(directory) / "room/sessions.db").exists(), "catalog created session")
            code, refreshed, err = await cli(directory, provider, "catalog", "--refresh", **env)
            check(code == 0 and "Downloaded the latest model list" in refreshed, f"catalog refresh failed: {err} {refreshed[:600]}")
            code, cached, err = await cli(directory, provider, "catalog", **env)
            check(code == 0 and "Model list is up to date." in cached, f"cache not used: {err} {cached[:600]}")
            check(not await provider.traffic(), "catalog generated completions")


async def free_paid_case(transport):
    for scenario, free in (("mcp-free", True), ("happy", False)):
        with tempfile.TemporaryDirectory(prefix="squad-pricing-") as directory:
            async with Provider(scenario) as provider, Server(directory, provider, transport) as server:
                args = direct_args("squad_grill")
                del args["max_usd"]
                result = await server.tool("squad_grill", args, error=not free)
                if free:
                    check(result["status"] == "COMPLETE" and result["cost"]["costUsd"] == 0, "free run charged")
                else:
                    check(not await provider.traffic(), "paid run bypassed authorization")
                if free:
                    ledger(directory, cap=0)


async def ceiling_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-ceiling-") as directory:
        async with Provider() as provider, Server(directory, provider, transport) as server:
            for name in DIRECT:
                for value in (0, .000001, -1):
                    args = direct_args(name)
                    args["max_usd"] = value
                    await server.tool(name, args, error=True)
            check(not await provider.traffic(), "run ceiling refusal dispatched work")
        ledger(directory)


async def failover_case():
    for seed in range(3):
        with tempfile.TemporaryDirectory(prefix="squad-exhaustion-") as directory:
            async with Provider("nancy-all-format") as provider:
                members = ["member0", "member1", "member2"]
                random.Random(seed).shuffle(members)
                async with Server(directory, provider) as server:
                    args = direct_args(DIRECT[0])
                    args["members"] = members
                    result = await server.tool(DIRECT[0], args)
                    check(result["status"] in ("FAILED", "PARTIAL"), "exhausted authors reported success")
                    check(result.get("terminal_reason"), "exhaustion has no terminal reason")
                    check(result["terminal_reason"] in result["summary"], "summary omitted final reason")
                with database(directory) as db:
                    rows = db.execute("SELECT json_extract(scheduling_meta,'$.binding.model'), json_extract(scheduling_meta,'$.failedModels'), status FROM work WHERE kind='negative_nancy.revision' ORDER BY rowid").fetchall()
                    expected = [members[0]] + [m for m in ("member0", "member1", "member2") if m != members[0]]
                    check([r[0] for r in rows] == [f"fixture/{m}" for m in expected], f"wrong fail-over order/exhaustion: {rows}")
                    check(all(r[2] == "failed" for r in rows), "exhausted author not marked failed")
                ledger(directory)
                count = len(await provider.traffic())
                async with Server(directory, provider) as server:
                    await server.tool("squad_contests_list", {})
                check(len(await provider.traffic()) == count, "resume retried exhausted author")
                ledger(directory)


async def judge_fallback_case():
    with tempfile.TemporaryDirectory(prefix="squad-judge-fallback-") as directory:
        async with Provider("judge-429") as provider:
            async with Server(directory, provider) as server:
                run = await server.tool("squad_tournament_start", {"prompt": "Plan a service with rollback.",
                    "participants": ["member0", "member1", "member2"]})
                state = await terminal(server, run["runId"])
                check(state["status"] in ("complete", "completed"), f"judge fallback run failed: {state}")
            with database(directory) as db:
                replacements = db.execute("SELECT COUNT(*) FROM work WHERE target='judge' AND json_type(scheduling_meta,'$.replacedBy')='text'").fetchone()[0]
                check(replacements > 0, "judge did not fail over")
                models = db.execute("SELECT DISTINCT model FROM attempts WHERE target='judge' AND outcome='completed'").fetchall()
                check(models and all(m[0] != "fixture/judge" for m in models), "fallback did not change judge")
            ledger(directory)


async def existing_mcp_case():
    """Reuse the retained wire-level regression matrix against the supplied binary."""
    explicit = os.environ.get("SQUAD_E2E_MCP_TESTS")
    target = FIXTURE.parent.parent
    candidates = [Path(explicit)] if explicit else sorted(
        list((target / "deps").glob("mcp-*")) + list(target.glob("build/squad-cli/*/out/mcp-*")),
        key=lambda p: p.stat().st_mtime, reverse=True)
    executable = next((p for p in candidates if p.is_file() and os.access(p, os.X_OK) and p.suffix != ".d"), None)
    check(executable, "build companion tests: cargo test -p squad-cli --test mcp --no-run; or set SQUAD_E2E_MCP_TESTS")
    with tempfile.TemporaryDirectory(prefix="squad-existing-mcp-") as directory:
        process = await asyncio.create_subprocess_exec(
            str(executable), "--test-threads=1", env={"HOME": directory, "PATH": "/usr/bin:/bin",
                                                     "SQUAD_E2E_BINARY": str(BINARY)},
            stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.STDOUT)
        try:
            output, _ = await asyncio.wait_for(process.communicate(), 600)
        except BaseException:
            process.kill()
            await process.wait()
            raise
        text = output.decode()
        log = Path(os.environ.get("SQUAD_E2E_RESULT", ROOT / "mcp-data-results.json")).with_suffix(".mcp-tests.log")
        log.write_text(text)
        check(process.returncode == 0, f"existing binary MCP suite failed; log {log}: {text[-2000:]}")


async def fields_case(transport):
    with tempfile.TemporaryDirectory(prefix="squad-fields-") as directory:
        async with Provider() as provider, Server(directory, provider, transport,
                                                 SQUAD_DEBATE_CONFIRM_USD="0") as server:
            for tokens, jury in ((256, "judge"), (8192, "peers")):
                args = {"prompt": "Plan a database with rollback.", "participants": ["member0", "member1", "member2"],
                        "entry_tokens": tokens, "jury": jury, "request_id": str(uuid.uuid4()), "confirm": False}
                start = await server.tool("squad_tournament_start", args)
                check(start["status"] == "pending_confirmation", "unconfirmed field variant dispatched")
                check(start.get("jury", "judge") == jury, "jury field ignored")
                repeated = await server.tool("squad_tournament_start", args)
                check(repeated["runId"] == start["runId"], "request_id field ignored")
                await server.tool("squad_contest_cancel", {"run_id": start["runId"]})
            for tool in ("squad_ask", "squad_tournament_start"):
                baseline = {"prompt": "Plan a database.", "participants": ["member0", "member1", "member2"]}
                invalid = [{"prompt": ""}, {"participants": ["member0", "member0"]},
                           {"participants": ["missing"]}, {"request_id": "../not-a-uuid"}]
                if tool == "squad_tournament_start":
                    invalid += [{"entry_tokens": n} for n in (0, 255, 8193)] + [{"jury": "unknown"}]
                for replacement in invalid:
                    await server.tool(tool, {**baseline, **replacement}, error=True)
            check(not await provider.traffic(), "invalid fields or pending previews sent completions")
            args = {"prompt": "Each member answers this literal question.", "request_id": str(uuid.uuid4()), "confirm": True}
            run = await server.tool("squad_ask", args)
            state = await terminal(server, run["runId"])
            check(state["status"] == "complete" and len(state["replies"]) == 3, "default participant field behavior wrong")
            before = len(await provider.traffic())
            repeated = await server.tool("squad_ask", args)
            check(repeated["runId"] == run["runId"] and len(await provider.traffic()) == before,
                  "completed request_id retry spent twice")
            args = direct_args("squad_grill")
            args["entrants"] = args.pop("members")
            args["focus"] = "authentication and rollback"
            result = await server.tool("squad_grill", args)
            check(result["status"] == "COMPLETE", "members alias/focus fields rejected")
            suggestion = result["options"][0]["call"]["arguments"]
            check(suggestion["focus"] == args["focus"], "focus field not preserved")
        ledger(directory)


async def logs_case():
    for bodies in (False, True):
        with tempfile.TemporaryDirectory(prefix="squad-logs-") as directory:
            home = Path(directory)
            path = home / "bus.jsonl"
            async with Provider() as provider:
                args = ["--bus-log", str(path)]
                if bodies:
                    args += ["--bus-log-bodies"]
                args += ["send", "@member0 E2E_LOG_BODY_SENTINEL", "--json"]
                code, out, err = await cli(home, provider, *args, SQUAD_LOG="debug")
                check(code == 0, f"logged run failed: {err} {out[-500:]}")
                text = path.read_text()
                rows = [json.loads(line) for line in text.splitlines()]
                kinds = {r.get("kind") for r in rows}
                check({"request", "commit", "mailbox"}.issubset(kinds), f"diagnostic events missing: {kinds}")
                check(("E2E_LOG_BODY_SENTINEL" in text) == bodies, "bus-log body policy violated")
                check("fixture-key" not in text, "synthetic credential leaked in bus log")
                check(path.stat().st_mode & 0o077 == 0, "bus log permissions not private")
                logs = list((home / "room").rglob("logs/squad.jsonl"))
                check(logs, "ordinary JSON log missing")
                for log in logs:
                    log_text = log.read_text()
                    check("fixture-key" not in log_text and "E2E_LOG_BODY_SENTINEL" not in log_text,
                          "ordinary log leaked credential or prompt")
                    check(log.stat().st_mode & 0o077 == 0, "ordinary log permissions not private")
                    for line in log_text.splitlines():
                        check("level" in json.loads(line), "invalid structured log record")
            ledger(home)


async def sessions_case():
    with tempfile.TemporaryDirectory(prefix="squad-sessions-") as directory:
        home = Path(directory)
        async with Provider() as provider:
            async with Server(home, provider) as server:
                run = await server.tool("squad_ask", {"prompt": "KEEP_SESSION_HISTORY", "participants": ["member0"]})
                await terminal(server, run["runId"])
            code, out, err = await cli(home, provider, "sessions", "--json")
            check(code == 0, f"session list failed: {err}")
            rows = json.loads(out)["sessions"]
            check(len(rows) == 1, "created session missing from list")
            identifier = rows[0]["id"]
            with database(home) as db:
                old_events = db.execute("SELECT * FROM events ORDER BY seq").fetchall()
            # The index is a cache; destroying only the generated cache must not
            # erase the authoritative session store or hide it from discovery.
            for suffix in ("", "-wal", "-shm"):
                (home / ("room/sessions.db" + suffix)).unlink(missing_ok=True)
            code, out, err = await cli(home, provider, "sessions", "--json")
            check(code == 0 and [r["id"] for r in json.loads(out)["sessions"]] == [identifier],
                  f"index rebuild lost session: {err}")
            code, out, err = await cli(home, provider, "-r", identifier[:8], "send", "@member1 Continue saved session", "--json")
            check(code == 0, f"unique-prefix resume failed: {err} {out[-500:]}")
            with database(home) as db:
                check(db.execute("SELECT * FROM events WHERE seq<=? ORDER BY seq", (old_events[-1][0],)).fetchall() == old_events,
                      "index rebuild/resume lost committed events")
            ledger(home)


async def configuration_case():
    with tempfile.TemporaryDirectory(prefix="squad-config-") as directory:
        home = Path(directory)
        file = home / "settings.cfg"
        file.write_text("SQUAD_DAILY_MAX_USD=7\nSQUAD_ROUNDS=2\n")
        async with Provider() as provider:
            code, out, err = await cli(home, provider, "doctor", "--env", config_file=file,
                                       SQUAD_DAILY_MAX_USD="5", SQUAD_ROUNDS="3")
            check(code == 0, f"configuration doctor failed: {err} {out[-500:]}")
            check(str(file) in out and "effective 5; source process environment" in out,
                  "explicit config path/process precedence not disclosed")
            check("fixture-key" not in out + err, "doctor leaked synthetic credential")
            check(not (home / "room/sessions.db").exists(), "doctor created session")
            code, out, err = await cli(home, provider, "doctor", SQUAD_DAILY_MAX_USD="-1")
            check(code != 0 and "nonnegative finite" in out + err, "invalid budget accepted")
            check(not await provider.traffic(), "offline configuration check generated completions")


async def save_binary_result(home, provider, scope):
    """Exercise only the real /save entry point; assertions concern saved data."""
    master, slave = os.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 36, 120, 0, 0))
    transcript = bytearray()
    loop = asyncio.get_running_loop()
    os.set_blocking(master, False)

    def read_terminal():
        try:
            data = os.read(master, 65536)
            transcript.extend(data)
            if len(transcript) > 500_000:
                del transcript[:-250_000]
        except (BlockingIOError, OSError):
            pass

    def child_terminal():
        os.setsid()
        fcntl.ioctl(0, termios.TIOCSCTTY, 0)

    loop.add_reader(master, read_terminal)
    process = None
    try:
        process = await asyncio.create_subprocess_exec(
            str(BINARY), "--env-file", "/dev/null", "--data-dir", "room", "-r", "--expert",
            cwd=home, env=provider.env(home, TERM="xterm-256color", SQUAD_FX="off"),
            stdin=slave, stdout=slave, stderr=slave, preexec_fn=child_terminal)
        os.close(slave)
        slave = None
        for _ in range(400):
            if b"\x1b[?2004h" in transcript:
                break
            check(process.returncode is None, f"TUI exited during /save startup: {transcript[-1000:]!r}")
            await asyncio.sleep(.025)
        check(b"\x1b[?2004h" in transcript, "TUI did not enable its input reader")
        # Input initialization precedes the initial render by a short event-loop
        # turn; wait for actual screen output before entering a command.
        for _ in range(200):
            if len(transcript) > 500:
                break
            await asyncio.sleep(.025)
        os.write(master, b"\x1b")
        await asyncio.sleep(.2)
        destination = Path(home) / ("saved-" + scope + ".md")
        command = ("/save " + destination.name).encode()
        os.write(master, b"\x1b[200~" + command + b"\x1b[201~\r")
        for _ in range(400):
            if destination.is_file() and destination.stat().st_size:
                break
            await asyncio.sleep(.025)
        check(destination.is_file(), f"{scope} /save did not create artifact: {transcript[-1500:]!r}")
        text = destination.read_text()
        check(len(text) > (0 if scope == "message" else 100), f"{scope} /save produced empty result")
        check("fixture-key" not in text and "/sessions/" not in text, "saved result leaked private material")
        check(destination.stat().st_mode & 0o077 == 0, "saved result file not private")
        before = destination.read_bytes()
        os.write(master, b"\x1b[200~" + command + b"\x1b[201~\r")
        await asyncio.sleep(.2)
        check(destination.read_bytes() == before, "explicit /save overwrote an existing file")
        process.terminate()
        try:
            await asyncio.wait_for(process.wait(), 12)
        except asyncio.TimeoutError as error:
            raise AssertionError("owned TUI process did not stop after /save") from error
    finally:
        if process is not None and process.returncode is None:
            process.kill()
            await process.wait()
        loop.remove_reader(master)
        os.close(master)
        if slave is not None:
            os.close(slave)


ALIASES = {
    "data-session-create": ["mcp-stdio-ask"],
    "data-session-resume": ["data-export-room-roundtrip"],
    "data-event-replay": ["data-export-room-roundtrip"],
    "data-export-room": ["data-export-room-roundtrip"],
    "data-money-admission": ["mcp-stdio-daily-limit", "mcp-http-daily-limit", "data-money-stateful-property"],
    "data-money-reconcile": ["data-money-stateful-property"],
    "data-money-failure-refund": ["data-money-stateful-property"],
    "data-money-cancel-refund": ["mcp-stdio-cancel-spend", "mcp-http-cancel-spend"],
    "data-money-per-run-ceiling": ["mcp-stdio-ceiling", "mcp-http-ceiling", "mcp-existing-binary-suite"],
    "data-money-free-paid": ["mcp-stdio-free-paid", "mcp-http-free-paid"],
    "data-budget-daily-max-usd": ["mcp-stdio-daily-limit", "mcp-http-daily-limit"],
    "data-budget-debate-confirm-usd": ["mcp-existing-binary-suite"],
    "mcp-path-rules": ["mcp-stdio-path-rules", "mcp-http-path-rules"],
    "mcp-progress": ["mcp-existing-binary-suite"],
    "mcp-tasks": ["mcp-existing-binary-suite"],
    "mcp-limits": ["mcp-existing-binary-suite"],
    "mcp-http-bind-defaults": ["mcp-existing-binary-suite"],
    "data-money-price-display": ["mcp-stdio-roster", "mcp-http-roster"],
    "data-money-failover-property": ["data-money-stateful-property"],
    "data-save-room": ["data-export-room-roundtrip"],
}


def inventory_results():
    """Include uncovered feature rows in the machine-readable release result."""
    for line in (ROOT / "docs/e2e/features-mcp-data.md").read_text().splitlines():
        match = re.match(r"\| `((?:mcp|data)-[^`]+)` \|.*? \| ([^|]+) \|$", line)
        if not match:
            continue
        identifier, proof = match.groups()
        if identifier in RESULTS:
            continue
        dependencies = ALIASES.get(identifier)
        if identifier.startswith("mcp-input-"):
            dependencies = ["mcp-stdio-fields", "mcp-http-fields", "mcp-existing-binary-suite"]
        if identifier.startswith("data-save-") and identifier != "data-save-room":
            dependencies = [identifier.replace("data-save-", "data-export-", 1)]
        if dependencies and all(d in RESULTS for d in dependencies):
            statuses = [RESULTS[d]["status"] for d in dependencies]
            status = "PASS" if all(s == "PASS" for s in statuses) else "FAIL"
            RESULTS[identifier] = {"status": status, "evidence": dependencies}
        else:
            RESULTS[identifier] = {"status": "GAP", "detail": proof.strip()}
        print(f"{identifier:65} {RESULTS[identifier]['status']}", flush=True)


EXPORT_COMMANDS = {
    "debate": "@member0 @member1 $debate Compare designs @judge",
    "tournament": "@all $tournament Propose a service",
    "grill": "@all $grill Build a database service",
    "census": "@all $census Build a database service",
    "crosscheck": "@all $crosscheck Maintain service.\n--\nKeep the service available; no extra staff.",
    "survey": "@all $survey Why test software?",
    "probe": "@all $probe Intermittent noise, fan ruled out, inspect indicator only",
    "forge": "@all $forge Write a concise announcement -- Keep it direct",
    "forecast": "@all $forecast Will the project launch by 2027-12-31?",
    "decide": "@all $decide Choose a database",
    "negotiate": "@all $negotiate Reliable delivery -- Supplier needs cash",
    "blow_it_up": "@all $blow_it_up ```All requests are accepted without authentication.``` -- access abuse",
    "negative_nancy": "@all $negative_nancy --rounds 1 All requests are accepted without authentication.",
    "readback": "@all $readback The service retains records. The operator deletes backups. The client retries requests.",
    "debug": "@all $debug DNS resolution fails",
    "bass_ackwards_prd": "@all $bass_ackwards_prd a self-hosted status page for a small SaaS, live with alerts",
    "trace": "@all $trace Retention\n--\nRecords are retained for thirty days.",
    "rank": "@all $rank prioritize by user impact\n--\nRepair data loss\nImprove search\nRefresh icons",
    "tune": "$TUNE_GENERATIONS=1 @all $tune PROMPT answer clearly\n--\nprovide helpful concise answers",
}


async def export_scope_case(scope):
    with tempfile.TemporaryDirectory(prefix="squad-export-scope-") as directory:
        home = Path(directory)
        async with Provider(members=6) as provider:
            if scope in ("negative_nancy", "blow_it_up", "forge", "grill", "tournament"):
                async with Server(home, provider) as server:
                    result = await server.tool("squad_" + scope, direct_args("squad_" + scope))
                    check(result["status"] == "COMPLETE", f"{scope} direct contest failed")
                code, out, err = 0, "", ""
            else:
                code, out, err = await cli(home, provider, "send", EXPORT_COMMANDS[scope], "--yes", "--json")
            records = [json.loads(line) for line in out.splitlines() if line.strip()]
            paused = code == 1 and any(r.get("type") == "contest.awaiting_human" for r in records)
            check(code == 0 or paused, f"{scope} run failed (exit {code}): {err[-800:]} {out[-1200:]}")
            with database(home) as db:
                row = db.execute("SELECT contest_id,active,state_json FROM contests ORDER BY rowid DESC LIMIT 1").fetchone()
            check(row, "no saved contest")
            # Real human gates are answered through the binary; never patch rows.
            for _ in range(12):
                if not row[1]:
                    break
                state = json.loads(row[2])
                phase = state.get("state", state.get("status", ""))
                if scope == "census" and phase == "WAITING_FOR_PLAN":
                    with database(home) as db:
                        check(db.execute("SELECT COUNT(*) FROM events WHERE kind='census.report'").fetchone()[0] > 0,
                              "Census paused without a completed report")
                    answer = "/stop"
                elif "PICK" in phase or "COLLECT" in phase or phase == "WAITING_FOR_PARTICIPANTS":
                    answer = "@member0 @member1" if scope == "debate" else "@member0"
                elif scope == "debug":
                    answer = "/answer O1 resolver returned no address"
                elif scope == "readback":
                    answer = "/continue"
                else:
                    answer = "/answer Keep authentication and a rollback drill."
                code, out, err = await cli(home, provider, "send", answer, "--yes", "--json")
                records = [json.loads(line) for line in out.splitlines() if line.strip()]
                paused = code == 1 and any(r.get("type") == "contest.awaiting_human" for r in records)
                stopped = scope == "census" and answer == "/stop" and any(
                    r.get("event", {}).get("payload", {}).get("status") == "STOPPED" for r in records)
                check(code == 0 or paused or stopped, f"{scope} continuation failed; state={row[2]}: {err[-500:]} {out[-1000:]}")
                with database(home) as db:
                    row = db.execute("SELECT contest_id,active,state_json FROM contests ORDER BY rowid DESC LIMIT 1").fetchone()
            check(not row[1], f"{scope} never completed: {row[2]}")
            count = len(await provider.traffic())
            code, stdout, err = await cli(home, provider, "export", scope, row[0])
            check(code == 0 and len(stdout) > 100, f"{scope} stdout export failed: {err}")
            output = home / (scope + ".md")
            code, out, err = await cli(home, provider, "export", scope, row[0], "-o", str(output))
            check(code == 0 and output.read_text() == stdout, f"{scope} file export mismatch: {err}")
            check(len(await provider.traffic()) == count, "export made provider calls")
            await save_binary_result(home, provider, scope)
            check(len(await provider.traffic()) == count, "saving resumed result generated provider calls")
        ledger(home)


async def case(feature, function, *args):
    if os.environ.get("SQUAD_E2E_FILTER") and not re.search(os.environ["SQUAD_E2E_FILTER"], feature):
        return
    start = time.monotonic()
    try:
        await function(*args)
        result = {"status": "PASS"}
    except Exception as error:
        result = {"status": "FAIL", "detail": f"{type(error).__name__}: {error}"}
        expected = EXPECTED_FAILURES.get(feature)
        if expected and expected in str(error):
            result["status"] = "XFAIL"
    result["seconds"] = round(time.monotonic() - start, 3)
    RESULTS[feature] = result
    print(f"{feature:65} {result['status']} {result.get('detail', '')}", flush=True)


async def prerequisites_case():
    check(BINARY.is_file() and os.access(BINARY, os.X_OK), "squad binary missing or not executable")
    check(FIXTURE.is_file() and os.access(FIXTURE, os.X_OK),
          "offline fixture missing: build squad-cli --example mock_openrouter or set SQUAD_E2E_FIXTURE")


def write_report():
    destination = Path(os.environ.get("SQUAD_E2E_RESULT", ROOT / "mcp-data-results.json"))
    destination.write_text(json.dumps({"schemaVersion": 1, "binary": str(BINARY),
                                      "binarySha256": hashlib.sha256(BINARY.read_bytes()).hexdigest() if BINARY.is_file() else None,
                                      "features": RESULTS, "historicalSchemaShapes": SCHEMA_SHAPES,
                                      "releasedUpgrade": RELEASE_EVIDENCE}, indent=2) + "\n")
    print(f"JSON: {destination}")
    counts = {status: sum(r["status"] == status for r in RESULTS.values()) for status in ("PASS", "FAIL", "XFAIL", "GAP")}
    print("Feature counts: " + json.dumps(counts, sort_keys=True))
    return int(any(r["status"] != "PASS" for r in RESULTS.values()))


async def main():
    global BINARY, FIXTURE
    check(len(sys.argv) == 2, "usage: mcp_data.py BINARY")
    BINARY = Path(sys.argv[1]).resolve()
    FIXTURE = Path(os.environ.get("SQUAD_E2E_FIXTURE", BINARY.parent / "examples/mock_openrouter")).resolve()
    await case("data-e2e-prerequisites", prerequisites_case)
    if RESULTS.get("data-e2e-prerequisites", {}).get("status") == "FAIL":
        return write_report()
    for transport in ("stdio", "http"):
        for name in DIRECT + LEGACY:
            await case(f"mcp-{transport}-{name.removeprefix('squad_').replace('_', '-')}", protocol_case, transport, name)
        await case(f"mcp-{transport}-daily-limit", daily_case, transport)
        await case(f"mcp-{transport}-cumulative-daily", cumulative_daily_case, transport)
        await case(f"mcp-{transport}-concurrent", concurrency_case, transport)
        await case(f"mcp-{transport}-cancel-spend", cancellation_case, transport)
    await case("data-export-room-roundtrip", export_case)
    await case("data-money-stateful-property", money_property_case)
    await case("data-released-v080-upgrade", released_case)
    await case("data-newer-schema-diagnostic", newer_schema_case)
    EXPECTED_FAILURES["data-older-binary-newer-schema"] = "E2E-DATA-002"
    await case("data-older-binary-newer-schema", newer_schema_case, True)
    for version in range(1, 27):
        if version < 20:
            EXPECTED_FAILURES[f"data-migration-{version:02}"] = "migration lost custom work index"
        await case(f"data-migration-{version:02}", migration_case, version)
    await case("data-migration-24-nancy-branch", migration_case, 24, True)
    await case("mcp-http-auth", auth_case)
    await case("data-model-catalog-removed", removed_model_case)
    await case("data-model-catalog-load", catalog_case)
    await case("data-model-failover-exhaustion", failover_case)
    await case("data-model-judge-fallback", judge_fallback_case)
    for transport in ("stdio", "http"):
        await case(f"mcp-{transport}-path-rules", paths_case, transport)
        await case(f"mcp-{transport}-free-paid", free_paid_case, transport)
        await case(f"mcp-{transport}-ceiling", ceiling_case, transport)
        await case(f"mcp-{transport}-fields", fields_case, transport)
    await case("data-logs", logs_case)
    await case("data-session-list", sessions_case)
    await case("data-config-storage", configuration_case)
    for scope in EXPORT_COMMANDS:
        await case("data-export-" + scope.replace("_", "-"), export_scope_case, scope)
    await case("mcp-existing-binary-suite", existing_mcp_case)
    if not os.environ.get("SQUAD_E2E_FILTER"):
        inventory_results()
    return write_report()


if __name__ == "__main__":
    sys.exit(asyncio.run(main()))
