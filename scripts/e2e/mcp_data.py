#!/usr/bin/env python3
"""Binary-only MCP/data gate. No inherited credentials, packages or provider access.

SQUAD_E2E_FIXTURE selects the repository's mock_openrouter executable.
SQUAD_E2E_V080 selects the checksum-verified release executable (see fetch-v080.py).
SQUAD_E2E_RESULT selects the JSON report destination. Missing prerequisites fail.
"""
import asyncio
import contextlib
import hashlib
import json
import os
from pathlib import Path
import random
import re
import sqlite3
import sys
import tempfile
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
    def __init__(self, scenario="happy", delay=0):
        self.scenario, self.delay = scenario, delay

    async def __aenter__(self):
        self.process = await asyncio.create_subprocess_exec(
            str(FIXTURE), "--scenario", self.scenario, "--delay-ms", str(self.delay),
            "--members", "3", env={"PATH": "/usr/bin:/bin"},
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
                **{f"SQUAD_MODEL_MEMBER{i}": f"fixture/member{i}" for i in range(3)},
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
        check((result.get("isError") is True) == error, f"{name}: {str(result)[:1200]}")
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


async def cli(home, provider, *args, binary=None, **env):
    process = await asyncio.create_subprocess_exec(
        str(binary or BINARY), "--env-file", "/dev/null", "--data-dir", "room", *args,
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
            for field, prop in schema.get("properties", {}).items():
                bad = [] if prop.get("type") != "array" else {}
                await server.tool(name, {field: bad}, error=True)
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
                    await pending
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


async def money_property_case():
    """Seeded stateful property against the actual process and SQLite ledger."""
    for seed in range(4):
        rng = random.Random(seed)
        with tempfile.TemporaryDirectory(prefix="squad-ledger-") as directory:
            async with Provider("fail-once-500" if seed % 2 else "happy", delay=0) as provider:
                for epoch in range(3):
                    async with Server(directory, provider, SQUAD_DEBATE_CONFIRM_USD="0") as server:
                        for _ in range(6):
                            action = rng.choice(["complete", "decline", "cancel", "retry"])
                            args = {"prompt": f"seed {seed}, epoch {epoch}", "request_id": str(uuid.UUID(int=rng.getrandbits(128))),
                                    "participants": [f"member{rng.randrange(3)}"]}
                            start = await server.tool("squad_ask", args)
                            ledger(directory, idle=False)
                            if action == "retry":
                                attempts_before = ledger(directory, idle=False)
                                again = await server.tool("squad_ask", args)
                                check(start["runId"] == again["runId"], "retry created a second run")
                                check(ledger(directory, idle=False) == attempts_before, "retry dispatched a provider attempt before confirmation")
                            run = {"run_id": start["runId"]}
                            if action == "cancel":
                                await server.tool("squad_contest_cancel", run)
                            else:
                                await server.tool("squad_contest_confirm", {**run, "confirm": action != "decline"})
                            await terminal(server, start["runId"])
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
                check(db.execute("PRAGMA user_version").fetchone()[0] >= version, "schema went backwards")
                check(db.execute("SELECT * FROM events WHERE seq<=? ORDER BY seq", (events[-1][0],)).fetchall() == events, "upgrade lost events")
                check(db.execute("SELECT * FROM history WHERE pos<=? ORDER BY pos", (history[-1][0],)).fetchall() == history, "upgrade lost history")
                for row in attempts:
                    check(db.execute("SELECT * FROM attempts WHERE work_id=? AND attempt=?", row[:2]).fetchone() == row, "upgrade lost money")
            ledger(directory)


async def case(feature, function, *args):
    start = time.monotonic()
    try:
        await function(*args)
        result = {"status": "PASS"}
    except Exception as error:
        result = {"status": "FAIL", "detail": f"{type(error).__name__}: {error}"}
    result["seconds"] = round(time.monotonic() - start, 3)
    RESULTS[feature] = result
    print(f"{feature:65} {result['status']} {result.get('detail', '')}", flush=True)


async def main():
    global BINARY, FIXTURE
    check(len(sys.argv) == 2, "usage: mcp_data.py BINARY")
    BINARY = Path(sys.argv[1]).resolve()
    FIXTURE = Path(os.environ.get("SQUAD_E2E_FIXTURE", BINARY.parent / "examples/mock_openrouter")).resolve()
    check(BINARY.is_file() and FIXTURE.is_file(), "build squad and the mock_openrouter example first")
    for transport in ("stdio", "http"):
        for name in DIRECT + LEGACY:
            await case(f"mcp-{transport}-{name.removeprefix('squad_').replace('_', '-')}", protocol_case, transport, name)
        await case(f"mcp-{transport}-daily-limit", daily_case, transport)
        await case(f"mcp-{transport}-concurrent", concurrency_case, transport)
        await case(f"mcp-{transport}-cancel-spend", cancellation_case, transport)
    await case("data-export-room-roundtrip", export_case)
    await case("data-money-stateful-property", money_property_case)
    await case("data-released-v080-upgrade", released_case)
    destination = Path(os.environ.get("SQUAD_E2E_RESULT", ROOT / "mcp-data-results.json"))
    destination.write_text(json.dumps({"schemaVersion": 1, "binary": str(BINARY),
                                      "binarySha256": hashlib.sha256(BINARY.read_bytes()).hexdigest(),
                                      "features": RESULTS}, indent=2) + "\n")
    print(f"JSON: {destination}")
    return int(any(r["status"] != "PASS" for r in RESULTS.values()))


if __name__ == "__main__":
    sys.exit(asyncio.run(main()))
