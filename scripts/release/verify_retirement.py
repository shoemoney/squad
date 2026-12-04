#!/usr/bin/env python3
"""Black-box retirement contracts. Supply an artifact; never compiles a binary."""
import argparse
import fcntl
import struct
import termios
import hashlib
import http.server
import json
import os
from pathlib import Path
import pty
import re
import select
import subprocess
import tempfile
import threading
import time

RETIRED = "openrouter/free"
FREE = "fixture/free"
ALIAS = "fixture/retired-latest"
POLICY = Path(__file__).with_name("retirement-rows.json")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def drive(command, env, cwd, choice, replacement_index=2, timeout=12):
    """Only send answers after the actual choice prompts, never blind keystrokes."""
    if choice == "pipe":
        try:
            p = subprocess.run(command, input="", capture_output=True, text=True,
                               env=env, cwd=cwd, timeout=timeout)
            return p.returncode, p.stdout + p.stderr, False
        except subprocess.TimeoutExpired:
            return None, "Piped command timed out", False
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 32, 120, 0, 0))
    p = subprocess.Popen(command, stdin=slave, stdout=slave, stderr=slave,
                         env=env, cwd=cwd, start_new_session=True)
    os.close(slave)
    output = bytearray()
    answered = replacement = False
    deadline = time.monotonic() + timeout
    try:
        while time.monotonic() < deadline:
            if select.select([master], [], [], .05)[0]:
                try:
                    chunk = os.read(master, 65536)
                except OSError:
                    break
                if not chunk:
                    break
                output.extend(chunk)
            text = output.decode(errors="replace")
            if not answered and "Choice [1]:" in text:
                os.write(master, {"replace": b"\n", "keep": b"2\n", "cancel": b"3\n"}[choice])
                answered = True
            if choice == "replace" and not replacement and "Replacement number" in text:
                # Pick the explicitly labelled free fixture, never the paid seat.
                match = re.search(r"(?m)^\s*(\d+)\. fixture/free \[FREE", text)
                if match:
                    replacement_index = int(match[1])
                    os.write(master, f"{replacement_index}\n".encode())
                    replacement = True
            if p.poll() is not None and not select.select([master], [], [], .05)[0]:
                break
        try:
            p.wait(timeout=.5)
            timed_out = False
        except subprocess.TimeoutExpired:
            timed_out = True
        if timed_out:
            p.kill()
        p.wait()
        return None if timed_out else p.returncode, output.decode(errors="replace"), answered
    finally:
        if p.poll() is None:
            p.kill(); p.wait()
        os.close(master)


def assertions(choice, code, output, prompted, before, after, posts):
    errors = []
    if any(p.get("model") == RETIRED for p in posts):
        errors.append("request formed for retired model")
    if choice == "pipe":
        if code in (None, 0) or "squad setup" not in output:
            errors.append("piped run must stop nonzero and name squad setup")
    else:
        if not prompted:
            errors.append("saved-roster startup never reached retirement::choose Choice [1] prompt")
        menu = output.split("Choice [1]:", 1)[0]
        if not all(word in menu for word in ("1.", "2.", "3.", "Keep", "Cancel")) or menu.count("recommended") != 1:
            errors.append("missing labelled replacement/Keep/cancel menu with one recommendation")
        if choice == "replace":
            if code != 0 or json.loads(after)["members"][0]["model"] != FREE:
                errors.append("replacement did not exit zero and persist the free replacement")
            if "fixture/paid" in after:
                errors.append("free seat moved to paid model")
        elif choice == "keep":
            if code != 0 or after != before:
                errors.append("Keep did not exit zero with saved roster unchanged")
        elif code in (None, 0) or after != before:
            errors.append("cancel must exit nonzero with saved roster unchanged")
    if choice == "pipe" and after != before:
        errors.append("piped refusal changed saved roster")
    return errors


def run(binary, output):
    policy = json.loads(POLICY.read_text())
    result = dict(binary=str(binary), binarySha256=digest(binary), policySha256=digest(POLICY), features={})
    result["version"] = subprocess.check_output([str(binary), "--version"], text=True).strip()
    with tempfile.TemporaryDirectory(prefix="squad-retirement-") as temp:
        root = Path(temp)
        for identifier, row in policy.items():
            requests = []
            class Provider(http.server.BaseHTTPRequestHandler):
                def log_message(self, *_):
                    pass
                def respond(self, body):
                    content = json.dumps(body).encode()
                    self.send_response(200); self.send_header("Content-Type", "application/json")
                    self.send_header("Content-Length", str(len(content))); self.end_headers(); self.wfile.write(content)
                def do_GET(self):
                    requests.append(dict(method="GET", path=self.path))
                    self.respond({"data":[{"id": model, "context_length":32768,
                        "pricing":{"prompt":price,"completion":price}}
                        for model, price in [(RETIRED,"0"),(FREE,"0"),("fixture/paid","1")] ]})
                def do_POST(self):
                    body = json.loads(self.rfile.read(int(self.headers.get("Content-Length", "0"))))
                    requests.append(dict(method="POST", path=self.path, **body))
                    # Alias resolution is observed, not simulated by changing config.
                    model = RETIRED if body.get("model") == ALIAS else body.get("model", FREE)
                    usage = {"prompt_tokens":1,"completion_tokens":1,"total_tokens":2,"cost":0}
                    if body.get("stream"):
                        chunk = {"id":"fixture", "model":model, "choices":[{"index":0,"delta":{"role":"assistant","content":"offline"},"finish_reason":None}]}
                        done = {"id":"fixture", "model":model, "choices":[{"index":0,"delta":{},"finish_reason":"stop"}], "usage":usage}
                        data = ("data: " + json.dumps(chunk) + "\n\ndata: " + json.dumps(done) + "\n\ndata: [DONE]\n\n").encode()
                        self.send_response(200); self.send_header("Content-Type", "text/event-stream")
                        self.send_header("Content-Length",str(len(data))); self.end_headers(); self.wfile.write(data)
                    else:
                        self.respond({"id":"fixture","model":model,"choices":[{"message":{"role":"assistant","content":"offline"},"finish_reason":"stop"}],"usage":usage})
            server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Provider)
            thread = threading.Thread(target=server.serve_forever, daemon=True); thread.start()
            home = root / identifier; home.mkdir()
            model = RETIRED if row["route"] == "direct" else ALIAS
            roster = home / "roster.env"
            roster.write_text(f"SQUAD_MODEL_MEMBER0={FREE}\nSQUAD_JUDGE_MODEL={FREE}\n")
            env = dict(HOME=str(home), PATH="/usr/bin:/bin:/usr/sbin:/sbin", TERM="xterm-256color",
                       OPENROUTER_API_KEY="offline-retirement-fixture", OPENROUTER_BASE_URL=f"http://127.0.0.1:{server.server_port}/api/v1/",
                       SQUAD_CATALOG="off", SQUAD_PING="off", NO_COLOR="1", HTTP_PROXY="http://127.0.0.1:9",
                       HTTPS_PROXY="http://127.0.0.1:9", ALL_PROXY="http://127.0.0.1:9", NO_PROXY="127.0.0.1,localhost")
            command = [str(binary), "--env-file", str(roster), "--data-dir", str(home / "data"), "--plain", "--no-ping", "send", "/who"]
            try:
                seed = subprocess.run(command[:-1] + ['@member0 seed offline roster'], env=env, cwd=home, capture_output=True, text=True, timeout=12)
                saved = [p.parent/'session-roster.json' for p in (home/'data').rglob('squad.db')]
                if seed.returncode or len(saved) != 1:
                    result['features'][identifier] = dict(status='NOT_RUN', detail='Cannot prepare saved session roster through shipping free-model seed', seed_exit=seed.returncode, output=seed.stdout+seed.stderr, requests=requests)
                    continue
                roster = saved[0]
                saved_value = json.loads(roster.read_text()) if roster.exists() else dict(members=[dict(nick='member0',model=FREE,effort=None)],judge=FREE,judge_effort='medium',paid=False)
                saved_value['members'][0]['model'] = model
                saved_value['paid'] = False
                roster.write_text(json.dumps(saved_value))
                before = roster.read_text()
                seed_requests = list(requests)
                requests.clear()
                code, text, prompted = drive(command, env, home, row["choice"])
                after = roster.read_text()
                posts = [r for r in requests if r["method"] == "POST"]
                errors = assertions(row["choice"], code, text, prompted, before, after, posts)
                if digest(binary) != result["binarySha256"]:
                    errors.append("artifact bytes changed")
                result["features"][identifier] = dict(status="FAIL" if errors else "PASS", detail="; ".join(errors),
                    exit_code=code, command=command, output=text, roster_before=before, roster_after=after,
                    requests=list(requests), seed_requests=seed_requests, execution=dict(role="shipping", binary=str(binary), sha256=result["binarySha256"]))
            except Exception as error:
                result['features'][identifier] = dict(status='NOT_RUN', detail=str(error), requests=list(requests))
            finally:
                server.shutdown(); thread.join(); server.server_close()
    result["status"] = "PASS" if all(r["status"] == "PASS" for r in result["features"].values()) else "FAIL"
    output.write_text(json.dumps(result, indent=2) + "\n")
    return 0 if result["status"] == "PASS" else 1


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=lambda p: Path(p).resolve(strict=True))
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    raise SystemExit(run(args.binary, args.output))
