#!/usr/bin/env python3
"""Offline, opt-in client matrix. Never installed or required by cargo test/CI.

See README.md here for pinned dependencies and invocation. All server processes
have a fresh HOME, no inherited provider configuration, and --env-file /dev/null.
"""
import argparse
import asyncio
import json
import os
from pathlib import Path
import shutil
import sqlite3
import tempfile
import time

HERE = Path(__file__).resolve().parent
DIRECT = ["squad_negative_nancy", "squad_blow_it_up", "squad_tournament", "squad_grill", "squad_forge"]
SUBJECT = "Build a database service with authenticated requests, staged rollout and rollback."


def arguments(name):
    args = {"subject": SUBJECT, "members": ["member0", "member1", "member2"], "max_usd": 100}
    if name in ("squad_negative_nancy", "squad_grill"):
        args["rounds"] = 1
    return args


class Rig:
    def __init__(self, options, stack, transport, budget="200", delay=0):
        self.options, self.stack, self.transport = options, stack, transport
        self.budget, self.delay = budget, delay
        self.children = []
        self.pending, self.progress = {}, {}
        self.ident = 0
        self.inspector_timeout = 30000
        self.connections = set()
        self.http_trace = bytearray()

    async def spawn(self, *args, **kwargs):
        kwargs.setdefault("env", {
            "PATH": os.environ.get("PATH", os.defpath), "HOME": str(self.root),
            "NO_PROXY": "127.0.0.1,localhost", "npm_config_cache": str(self.root / "npm-cache"),
            "npm_config_update_notifier": "false", "npm_config_audit": "false",
        })
        child = await asyncio.create_subprocess_exec(*map(str, args), limit=16 * 1024 * 1024, **kwargs)
        self.children.append(child)
        return child

    async def __aenter__(self):
        try:
            return await self.start()
        except BaseException:
            import sys
            await self.__aexit__(*sys.exc_info())
            raise

    async def start(self):
        self.temp = tempfile.TemporaryDirectory(prefix="mcp-conformance-")
        self.root = Path(self.temp.name).resolve()
        self.log = open(self.root / "stderr.log", "w")
        fixture = await self.spawn(self.options.target / "debug/examples/mock_openrouter", "--delay-ms", self.delay,
                                   stdout=asyncio.subprocess.PIPE, stderr=self.log)
        line = (await asyncio.wait_for(fixture.stdout.readline(), 10)).decode()
        base = line.strip().split("=", 1)[1].strip("'")
        env = {"HOME": str(self.root), "SQUAD_PING": "off", "OPENROUTER_API_KEY": "fixture-key",
               "OPENROUTER_BASE_URL": base, "SQUAD_JUDGE_MODEL": "fixture/judge",
               "SQUAD_DAILY_MAX_USD": self.budget, "SQUAD_DEBATE_CONFIRM_USD": "0",
               **{f"SQUAD_MODEL_MEMBER{i}": f"fixture/member{i}" for i in range(3)}}
        # /usr/bin/env -i prevents all clients from forwarding the developer's
        # provider settings. Values below are fixture-only, not real credentials.
        server_args = ["--env-file", "/dev/null", "--data-dir", "room", "mcp", "--allow-self-confirm", "--allow-path", "."]
        stdio = {"command": "/usr/bin/env", "args": ["-i", *[f"{k}={v}" for k, v in env.items()],
                  str(self.options.target / "debug/squad"), *server_args],
                 "env": {}, "cwd": str(self.root)}
        self.config = {"transport": self.transport, "stdio": stdio}
        if self.transport == "http":
            token = "offline-conformance-token-0123456789abcdef"
            token_file = self.root / "http-token"
            token_file.write_text(token)
            token_file.chmod(0o600)
            http = await self.spawn(self.options.target / "debug/squad", *server_args,
                                   "--http", "127.0.0.1:0", "--token-file", token_file,
                                   env=env, cwd=self.root, stdout=asyncio.subprocess.DEVNULL, stderr=asyncio.subprocess.PIPE)
            while True:
                line = (await asyncio.wait_for(http.stderr.readline(), 15)).decode()
                if line.startswith("Squad MCP HTTP listening on "):
                    url = "http://" + line.strip().split(" on ", 1)[1]
                    break
                if http.returncode is not None or not line:
                    raise AssertionError("HTTP startup failed: " + line)
            self.config.update(url=url, headers={"Authorization": "Bearer " + token})
            if self.stack == "inspector":
                from urllib.parse import urlparse
                upstream = urlparse(url)

                async def proxy(reader, writer):
                    remote_reader, remote_writer = await asyncio.open_connection(upstream.hostname, upstream.port)
                    self.connections.update((writer, remote_writer))
                    async def forward(source, destination, record=False):
                        try:
                            while chunk := await source.read(65536):
                                if record:
                                    self.http_trace.extend(chunk)
                                destination.write(chunk)
                                await destination.drain()
                        except (ConnectionError, asyncio.CancelledError):
                            pass
                        finally:
                            destination.close()
                    async def requests():
                        try:
                            while True:
                                headers = await reader.readuntil(b"\r\n\r\n")
                                lines = headers.split(b"\r\n")
                                size = 0
                                rewritten = []
                                for line in lines:
                                    if line.lower().startswith(b"host:"):
                                        line = b"Host: " + upstream.netloc.encode()
                                    if line.lower().startswith(b"origin:"):
                                        line = b"Origin: http://" + upstream.netloc.encode()
                                    if line.lower().startswith(b"content-length:"):
                                        size = int(line.split(b":", 1)[1])
                                    rewritten.append(line)
                                remote_writer.write(b"\r\n".join(rewritten))
                                if size:
                                    remote_writer.write(await reader.readexactly(size))
                                await remote_writer.drain()
                        except (asyncio.IncompleteReadError, ConnectionError):
                            pass
                        finally:
                            remote_writer.close()
                    await asyncio.gather(requests(), forward(remote_reader, writer, True))
                    self.connections.difference_update((writer, remote_writer))

                self.proxy = await asyncio.start_server(proxy, "127.0.0.1", 0)
                proxy_port = self.proxy.sockets[0].getsockname()[1]
                self.config["url"] = f"http://127.0.0.1:{proxy_port}/mcp"
                self.config["headers"]["Host"] = upstream.netloc
        self.config_path = self.root / "config.json"
        self.config_path.write_text(json.dumps(self.config))
        if self.stack == "inspector":
            self.tools = (await self.inspect("tools/list", extra=("--strict",)))["tools"]
        else:
            if self.stack == "python":
                command = [self.options.clients / "venv/bin/python", HERE / "client.py"]
            else:
                # Node resolves modules relative to the script, so copy into the
                # explicitly installed temporary dependency directory.
                script = self.options.clients / "conformance-client.mjs"
                shutil.copyfile(HERE / "client.mjs", script)
                command = ["node", script]
            self.client = await self.spawn(*command, self.config_path, stdin=asyncio.subprocess.PIPE,
                                          stdout=asyncio.subprocess.PIPE, stderr=self.log)
            ready = json.loads(await asyncio.wait_for(self.client.stdout.readline(), 20))
            assert ready["ready"], ready
            self.tools = ready["tools"]
            self.reader = asyncio.create_task(self.read())
        return self

    async def read(self):
        while line := await self.client.stdout.readline():
            value = json.loads(line)
            if "progress" in value:
                self.progress.setdefault(value["progress"], []).append(value["value"])
            elif "id" in value and value["id"] in self.pending:
                self.pending.pop(value["id"]).set_result(value)

    async def send(self, value):
        self.client.stdin.write((json.dumps(value) + "\n").encode())
        await self.client.stdin.drain()

    def recorded_progress(self):
        if self.stack != "inspector":
            return sum(len(events) for events in self.progress.values())
        if self.transport == "http":
            return self.http_trace.count(b"notifications/progress")
        path = self.root / "wire.jsonl"
        return path.read_text().count("notifications/progress") if path.exists() else 0

    async def inspect(self, method, name=None, args=None, extra=()):
        config = {"mcpServers": {"fixture": self.config["stdio"] if self.transport == "stdio" else {
            "type": "http", "url": self.config["url"], "headers": self.config["headers"]}}}
        config["mcpServers"]["fixture"]["requestTimeout"] = self.inspector_timeout
        if self.transport == "stdio":
            config["mcpServers"]["fixture"] = {"command": shutil.which("python3"),
                "args": [str(HERE / "tap.py"), str(self.config_path), str(self.root / "wire.jsonl"), str(self.root / "disconnect")],
                "requestTimeout": self.inspector_timeout}
        path = self.root / "inspector.json"
        path.write_text(json.dumps(config))
        command = ["npx", "--no-install", "@modelcontextprotocol/inspector", "--cli", "--config", str(path),
                   "--server", "fixture", "--method", method, "--format", "json"]
        if name:
            if len(json.dumps(args)) > 200000:
                # macOS ARG_MAX cannot carry a megabyte in an argv element.
                (self.root / "oversized.md").write_text("x" * 1048577)
                args = {"path": "oversized.md"}
            command += ["--tool-name", name, "--tool-args-json", json.dumps(args)]
            command += ["--tool-metadata", "progressToken=conformance"]
        process = await self.spawn(*command, *extra, cwd=self.options.clients,
                                   stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE,
                                   start_new_session=True)
        self.inspector_process = process
        stdout, stderr = await asyncio.wait_for(process.communicate(), 45)
        self.log.write(stderr.decode())
        if not stdout.strip():
            return {"_inspector_error": stderr.decode(), "exit": process.returncode}
        data = json.loads(stdout)
        return data.get("result", data)

    async def call(self, name, args):
        reply = await self._call(name, args)
        result = reply.get("result", {})
        if result.get("structuredContent") is not None and not result.get("isError"):
            self.options.examples.setdefault(name, {"arguments": args, "result": result["structuredContent"]})
        return reply

    async def _call(self, name, args):
        if self.stack == "inspector":
            result = await self.inspect("tools/call", name, args)
            return {"error": result["_inspector_error"]} if "_inspector_error" in result else {"result": result}
        self.ident += 1
        ident = self.ident
        future = asyncio.get_running_loop().create_future()
        self.pending[ident] = future
        await self.send({"id": ident, "name": name, "arguments": args})
        return await asyncio.wait_for(future, 35)

    async def idle(self):
        deadline = time.monotonic() + 10
        while time.monotonic() < deadline:
            dbs = list(self.root.glob("room/sessions/*/squad.db"))
            if dbs:
                with sqlite3.connect(dbs[0]) as db:
                    active = db.execute("SELECT COUNT(*) FROM contests WHERE active=1").fetchone()[0]
                    pending = db.execute("SELECT COUNT(*) FROM work WHERE contest_id IS NOT NULL AND status IN ('queued','running')").fetchone()[0]
                    plans = db.execute("SELECT COUNT(*) FROM reservations WHERE attempt IS NULL").fetchone()[0]
                    if active == pending == plans == 0:
                        # Ensure no new work/billing appears after cleanup.
                        count = db.execute("SELECT COUNT(*) FROM work").fetchone()[0]
                        attempts = db.execute("SELECT COUNT(*) FROM attempts").fetchone()[0]
                        await asyncio.sleep(1.7)
                        assert count == db.execute("SELECT COUNT(*) FROM work").fetchone()[0]
                        assert attempts == db.execute("SELECT COUNT(*) FROM attempts").fetchone()[0]
                        return
            await asyncio.sleep(0.05)
        raise AssertionError(f"contest/work/reservations still active after client cancellation/disconnect: {active=}, {pending=}, {plans=}")

    async def started(self):
        for _ in range(200):
            dbs = list(self.root.glob("room/sessions/*/squad.db"))
            if dbs:
                with sqlite3.connect(dbs[0]) as db:
                    if db.execute("SELECT COUNT(*) FROM attempts").fetchone()[0] > 0:
                        return
            await asyncio.sleep(0.05)
        raise AssertionError("no provider attempt started before lifecycle test")

    async def __aexit__(self, *exc):
        if hasattr(self, "proxy"):
            self.proxy.close()
            await self.proxy.wait_closed()
            for connection in list(self.connections):
                connection.close()
        if hasattr(self, "client") and self.client.returncode is None:
            await self.send({"close": True})
            try:
                await asyncio.wait_for(self.client.wait(), 5)
            except asyncio.TimeoutError:
                self.client.terminate()
        if hasattr(self, "reader"):
            self.reader.cancel()
        for child in reversed(self.children):
            if child.returncode is None:
                child.terminate()
                try:
                    await asyncio.wait_for(child.wait(), 5)
                except asyncio.TimeoutError:
                    child.kill()
                    await child.wait()
        self.log.close()
        if exc[0]:
            # Preserve synthetic-only diagnostic artifacts on failure.
            self.options.failures.append({"directory": str(self.root), "stderr": (self.root / "stderr.log").read_text()[-3000:],
                "wire": (self.root / "wire.jsonl").read_text()[-6000:] if (self.root / "wire.jsonl").exists() else ""})
        self.temp.cleanup()


def success(reply):
    assert "result" in reply, reply
    result = reply["result"]
    assert not result.get("isError"), result
    return result["structuredContent"]


def refusal(reply):
    # A JSON-RPC invalid-params error is permitted for structural invalidity.
    assert reply.get("error") or reply.get("result", {}).get("isError"), reply


async def matrix(options, stack, transport):
    row = {"client": stack, "transport": transport}
    async with Rig(options, stack, transport) as rig:
        (rig.root / "oversized.md").write_text("x" * 1048577)
        row["initialize/list"] = len(rig.tools)
        from jsonschema import Draft202012Validator
        for tool in rig.tools:
            for field in ("inputSchema", "outputSchema"):
                Draft202012Validator.check_schema(tool[field])
        row["schemas"] = "pass (all 13 input/output)"
        for name in DIRECT:
            print(f"  {name}: valid + malformed/type/size/path", flush=True)
            args = arguments(name)
            before_progress = rig.recorded_progress()
            data = success(await rig.call(name, args))
            assert rig.recorded_progress() > before_progress, f"no progress for {name}"
            schema = next(t["outputSchema"] for t in rig.tools if t["name"] == name)
            Draft202012Validator(schema).validate(data)
            assert data["summary"] and data["cost"]["calls"] > 0
            assert Path(data["report_path"]).is_file()
            assert "/sessions/" not in json.dumps(data), "private session path in result"
            options.examples.setdefault(name, {"arguments": args, "result": data})
            for invalid in ({}, {"subject": 42}, {"subject": "x" * 1048577}, {"path": "oversized.md"}, {"path": "../outside.md"}, {"path": "/etc/passwd"}):
                reply = await rig.call(name, invalid)
                refusal(reply)
                if invalid.get("path") == "oversized.md" or (stack == "inspector" and isinstance(invalid.get("subject"), str) and len(invalid["subject"]) > 1048576):
                    assert reply["result"]["structuredContent"]["code"] == "MESSAGE_TOO_LARGE", reply
        row["five tools valid/invalid"] = "pass"
        for name in ("squad_roster", "squad_contests_list"):
            success(await rig.call(name, {}))
        # Exercise legacy durable tools too, despite the five-tool brief.
        for name in ("squad_ask", "squad_tournament_start"):
            started = success(await rig.call(name, {"prompt": SUBJECT, "participants": ["member0", "member1", "member2"]}))
            run = {"run_id": started["runId"]}
            success(await rig.call("squad_contest_confirm", {**run, "confirm": False}))
            success(await rig.call("squad_contest_status", run))
            success(await rig.call("squad_contest_cancel", run))
            # A cancelled run still has a retrievable incomplete result.
            success(await rig.call("squad_contest_result", run))
        row["auxiliary tools"] = "pass (8)"
        for tool in rig.tools:
            if tool["name"] in DIRECT:
                continue
            required = tool["inputSchema"].get("required", [])
            if required:
                refusal(await rig.call(tool["name"], {}))
                refusal(await rig.call(tool["name"], {key: 42 for key in required}))
            else:
                refusal(await rig.call(tool["name"], {"unexpected": True}))
        row["auxiliary invalid"] = "pass (missing/types or unexpected argument)"
        if stack == "inspector":
            loaded = await rig.inspect("tools/call", "squad_roster", {}, extra=("--load", "--load-concurrency", "2", "--load-requests", "2", "--load-max-error-rate", "0"))
            assert "_inspector_error" not in loaded, loaded
            row["concurrent"] = "pass (two roster calls, one session)"
        else:
            results = await asyncio.gather(rig.call("squad_grill", arguments("squad_grill")), rig.call("squad_roster", {}))
            for result in results:
                success(result)
            row["concurrent"] = "pass (contest + roster)"
        if stack != "inspector":
            assert rig.progress, "no progress notifications"
            row["progress"] = "pass"
        else:
            row["progress"] = "not exposed by one-shot CLI"
    async with Rig(options, stack, transport, budget="0.000001") as rig:
        for name in DIRECT:
            reply = await rig.call(name, arguments(name))
            refusal(reply)
            assert reply["result"]["structuredContent"]["code"] == "DAILY_MAX_REACHED", reply
        row["daily cap"] = "pass (all five, clear refusal)"
    if stack != "inspector":
        for action in ("cancel", "disconnect"):
            for name in DIRECT:
                async with Rig(options, stack, transport, delay=1500) as rig:
                    call = asyncio.create_task(rig.call(name, arguments(name)))
                    for _ in range(200):
                        if rig.progress:
                            break
                        await asyncio.sleep(0.05)
                    assert rig.progress, "run did not start"
                    await rig.started()
                    if action == "cancel":
                        await rig.send({"cancel": rig.ident})
                        await call
                    else:
                        # Abrupt loss: no SDK cancellation or HTTP DELETE on exit.
                        rig.client.kill()
                        await asyncio.wait_for(rig.client.wait(), 10)
                        call.cancel()
                    await rig.idle()
                    row[action] = "pass (no active work or unstarted reservations)"
    else:
        for action in ("disconnect",):
            for name in DIRECT:
                async with Rig(options, stack, transport, delay=1500) as rig:
                    call = asyncio.create_task(rig.call(name, arguments(name)))
                    for _ in range(200):
                        if transport == "stdio":
                            path = rig.root / "wire.jsonl"
                            progress = path.exists() and "notifications/progress" in path.read_text()
                        else:
                            progress = b"notifications/progress" in rig.http_trace
                        if progress:
                            break
                        await asyncio.sleep(0.05)
                    assert progress, "Inspector did not receive progress"
                    await rig.started()
                    row["progress"] = "pass (transparent transport recording)"
                    if action == "disconnect":
                        if transport == "stdio":
                            (rig.root / "disconnect").touch()
                        else:
                            for connection in list(rig.connections):
                                connection.close()
                            # The CLI keeps trying to reconnect after abrupt
                            # HTTP loss. Stop only this test's process group once
                            # the server's cleanup has been independently proven.
                            await rig.idle()
                            import signal
                            os.killpg(rig.inspector_process.pid, signal.SIGTERM)
                    reply = await call
                    refusal(reply)
                    await rig.idle()
                    row[action] = "pass (no active work or unstarted reservations)"
        row["cancel"] = "unverified: CLI has no cancellation API; configured requestTimeout did not cancel an in-flight call"
    row["lifecycle tools"] = DIRECT
    return row


async def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--target", type=Path, required=True)
    parser.add_argument("--clients", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--stack", choices=["python", "typescript", "inspector"], action="append")
    args = parser.parse_args()
    args.target, args.clients = args.target.resolve(), args.clients.resolve()
    args.failures, args.examples = [], {}
    rows = []
    for stack in args.stack or ["python", "typescript", "inspector"]:
        for transport in ("stdio", "http"):
            print(f"Running {stack}/{transport}", flush=True)
            try:
                row = await matrix(args, stack, transport)
            except Exception as exc:
                row = {"client": stack, "transport": transport, "failure": repr(exc)}
            rows.append(row)
            print(json.dumps(row), flush=True)
            args.output.write_text(json.dumps({"matrix": rows, "examples": args.examples, "failures": args.failures}, indent=2) + "\n")
    if any("failure" in row for row in rows):
        raise SystemExit(1)


if __name__ == "__main__":
    asyncio.run(main())
