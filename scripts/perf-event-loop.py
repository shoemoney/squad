"""Offline macOS direct-PTY probe; run prebuilt binaries via scripts/ux-speed.sh.

Requires pyte. Latency ends at emulator capture, not physical display. Each frame
emits exactly one cursor visibility command in Ratatui 0.30.2. No credentials or
caller provider settings cross into the child environment.
"""
import codecs
import fcntl
import http.client
import http.server
import json
import os
import pathlib
import pty
import re
import shlex
import socketserver
import statistics
import struct
import subprocess
import sys
import tempfile
import termios
import threading
import time
import urllib.parse

import pyte

# The paired release mode shares this probe's direct-PTY/frame conventions.
# Keep the longer comparison driver separate from the original soak journey.
if sys.argv[1:2] == ['--beta-pair']:
    import runpy
    sys.argv.pop(1)
    runpy.run_path(str(pathlib.Path(__file__).with_name('perf-beta-pair.py')), run_name='__main__')
    raise SystemExit(0)

binary, fixture = map(lambda s: str(pathlib.Path(s).resolve()), sys.argv[1:3])
idle_seconds = float(os.environ.get("PERF_IDLE_SECONDS", "60"))
active_only = os.environ.get("PERF_STREAM_TYPING_ONLY") == "1"
server = f"event-loop-{os.getpid()}"
screen = pyte.Screen(80, 24)
stream = pyte.Stream(screen)
decoder = codecs.getincrementaldecoder("utf-8")("replace")
lock = threading.Lock()
child = None
sink = None


def read_terminal():
    while True:
        try:
            data = os.read(master, 1024 * 1024)
        except OSError:
            return
        if not data:
            return
        with lock:
            stream.feed(decoder.decode(data))
            if sink is not None:
                sink.write(data)
                sink.flush()
        if b"\x1b[6n" in data:
            os.write(master, b"\x1b[1;1R")
        if b"\x1b[c" in data:
            os.write(master, b"\x1b[?1;2c")


def tmux(*args):
    # Keep the previous harness's capture/readiness method, but drive a direct
    # PTY: tmux itself delayed SIGWINCH by ~250ms on this host in the smoke run.
    global master, child, sink
    if args[0] == "new-session":
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 80, 0, 0))

        def session():
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)

        arguments = shlex.split(args[-1])
        child_env = None
        if os.environ.get("PERF_LAUNCH_PROFILE"):
            position = arguments.index(binary)
            child_env = dict(value.split("=", 1) for value in arguments[2:position])
            arguments = ["samply", "record", "-s", "--unstable-presymbolicate", "-o",
                         os.environ["PERF_LAUNCH_PROFILE"], "--", *arguments[position:]]
        child = subprocess.Popen(arguments, env=child_env, stdin=slave, stdout=slave, stderr=slave, preexec_fn=session)
        os.close(slave)
        threading.Thread(target=read_terminal, daemon=True).start()
    elif args[0] == "capture-pane":
        with lock:
            return "\n".join(screen.display)
    elif args[0] == "send-keys":
        keys = args[3:]
        if keys[0] == "-l":
            value = keys[1]
        else:
            value = "".join({"Enter": "\r", "BSpace": "\x7f", "C-u": "\x15", "C-c": "\x03"}[k] for k in keys)
        os.write(master, value.encode())
    elif args[0] == "resize-window":
        width, height = int(args[args.index("-x") + 1]), int(args[args.index("-y") + 1])
        with lock:
            screen.resize(lines=height, columns=width)
        fcntl.ioctl(master, termios.TIOCSWINSZ, struct.pack("HHHH", height, width, 0, 0))
    elif args[0] == "display-message":
        if os.environ.get("PERF_LAUNCH_PROFILE"):
            rows = subprocess.check_output(["ps", "-Ao", "pid,ppid,comm"], text=True).splitlines()[1:]
            return next(row.split(None, 2)[0] for row in rows
                        if int(row.split(None, 2)[1]) == child.pid and row.split(None, 2)[2] == binary)
        return str(child.pid)
    elif args[0] == "pipe-pane":
        sink = open(shlex.split(args[-1])[-1], "wb")
    return ""


def send(text):
    tmux("send-keys", "-t", "room", "-l", text)


def capture():
    return tmux("capture-pane", "-p", "-t", "room")


def wait(predicate, timeout=20):
    started = time.monotonic()
    while not predicate():
        if time.monotonic() - started > timeout:
            raise RuntimeError("capture timeout: " + capture())
        time.sleep(.001)
    return (time.monotonic() - started) * 1000


def cpu(pid):
    value = subprocess.check_output(["ps", "-p", pid, "-o", "time="], text=True).strip()
    parts = list(map(float, value.split(":")))
    return sum(part * 60**index for index, part in enumerate(reversed(parts)))


with tempfile.TemporaryDirectory(prefix="squad-event-loop-") as temporary:
    root = pathlib.Path(temporary)
    provider = subprocess.Popen([fixture, "--scenario", "soak"],
                                stdout=subprocess.PIPE, text=True)
    env = {"PATH": os.environ["PATH"], "HOME": temporary, "TERM": "xterm-256color",
           "SQUAD_THEME": "dark"}
    try:
        for line in provider.stdout:
            if line.startswith("export "):
                key, value = line[7:].strip().split("=", 1)
                env[key] = shlex.split(value)[0]
                if key == "SQUAD_DEBATE_CONFIRM_USD":
                    break
        upstream = urllib.parse.urlsplit(env["OPENROUTER_BASE_URL"])

        class Proxy(http.server.BaseHTTPRequestHandler):
            slow = False
            chunks = 0

            def log_message(self, *_):
                pass

            def do_GET(self):
                self.forward()

            def do_POST(self):
                self.forward()

            def forward(self):
                connection = http.client.HTTPConnection(upstream.hostname, upstream.port)
                body = self.rfile.read(int(self.headers.get("Content-Length", 0)))
                connection.request(self.command, self.path, body, {"Content-Type": "application/json"})
                response = connection.getresponse()
                data = response.read()
                content_type = response.getheader("Content-Type", "")
                self.send_response(response.status)
                self.send_header("Content-Type", content_type)
                self.send_header("Content-Length", str(len(data)))
                self.end_headers()
                slow = Proxy.slow and "event-stream" in content_type
                chunk_size = 32 if slow else max(1, len(data))
                try:
                    for start in range(0, len(data), chunk_size):
                        self.wfile.write(data[start:start + chunk_size])
                        self.wfile.flush()
                        if slow:
                            Proxy.chunks += 1
                            time.sleep(.5)
                except (BrokenPipeError, ConnectionResetError):
                    pass
                finally:
                    connection.close()

        class LoopbackServer(http.server.ThreadingHTTPServer):
            def server_bind(self):
                # HTTPServer's reverse hostname lookup took ~35s on this host.
                # The relay never needs DNS: its only listener is loopback.
                socketserver.TCPServer.server_bind(self)
                self.server_name = "localhost"
                self.server_port = self.server_address[1]

        proxy = LoopbackServer(("127.0.0.1", 0), Proxy)
        env["OPENROUTER_BASE_URL"] = f"http://127.0.0.1:{proxy.server_port}{upstream.path}"
        env["SQUAD_FX"] = "full"
        command = ["env", "-i", *[f"{k}={v}" for k, v in env.items()], binary,
                   "--env-file", "/dev/null", "--data-dir", str(root / "data")]
        tmux("new-session", "-d", "-s", "room", "-x", "80", "-y", "24", shlex.join(command))
        threading.Thread(target=proxy.serve_forever, daemon=True).start()
        tmux("set-option", "-t", "room", "status", "off")
        wait(lambda: "INPUT" in capture())
        time.sleep(3)
        send("@member0 Write an answer with evidence.")
        tmux("send-keys", "-t", "room", "Enter")
        time.sleep(6)
        # Leave a draft so welcome-only tips cannot be mistaken for idle work.
        # The room contains an actual completed fixture reply, not a fake UI.
        send("draft")
        wait(lambda: "draft" in capture())
        time.sleep(22)
        pid = tmux("display-message", "-p", "-t", "room", "#{pane_pid}").strip()
        output = root / "terminal.bytes"
        tmux("pipe-pane", "-t", "room", "cat > " + shlex.quote(str(output)))
        time.sleep(.1)
        offset = output.stat().st_size
        start_cpu, start = cpu(pid), time.monotonic()
        time.sleep(0 if active_only else idle_seconds)
        elapsed, used = time.monotonic() - start, cpu(pid) - start_cpu
        data = output.read_bytes()[offset:]
        frames = len(re.findall(rb"\x1b\[\?25[hl]", data))
        if not active_only:
            print(json.dumps({"phase": "idle", "seconds": elapsed, "cpu_percent": used / elapsed * 100,
                              "frames": frames, "fps": frames / elapsed, "bytes": len(data),
                              "bytes_per_second": len(data) / elapsed}), flush=True)
        if os.environ.get("PERF_DIAGNOSTIC"):
            raise SystemExit(0)
        for streaming in ((True,) if active_only else (False, True)):
            for width, height in ((80, 24), (140, 42)):
                tmux("resize-window", "-t", "room", "-x", str(width), "-y", str(height))
                time.sleep(.1)
                tmux("send-keys", "-t", "room", "C-u")
                if streaming:
                    Proxy.slow = True
                    chunks = Proxy.chunks
                    send("@all Write a detailed answer with evidence.")
                    tmux("send-keys", "-t", "room", "Enter")
                    wait(lambda: Proxy.chunks > chunks + 5)
                    if active_only:
                        wait(lambda: "streaming" in capture())
                samples = []
                for n in range(100):
                    marker = f"key{n:03}"
                    started = time.monotonic()
                    send(marker)
                    wait(lambda: marker in capture())
                    samples.append((time.monotonic() - started) * 1000)
                    tmux("send-keys", "-t", "room", *(["BSpace"] * len(marker)))
                    wait(lambda: marker not in capture())
                samples.sort()
                print(json.dumps({"phase": "streaming" if streaming else "typing", "size": f"{width}x{height}",
                                  "build": os.environ.get("PERF_PHASE"), "visible_stream_required": active_only,
                                  "p50_ms": statistics.median(samples), "p99_ms": samples[98],
                                  "max_ms": max(samples)}), flush=True)
            tmux("resize-window", "-t", "room", "-x", "80", "-y", "24")
            time.sleep(.1)
            resize = []
            for width, height in ((140, 42), (80, 24)):
                previous = output.stat().st_size
                started = time.monotonic()
                tmux("resize-window", "-t", "room", "-x", str(width), "-y", str(height))
                wait(lambda: re.search(rb"\x1b\[\?25[hl]", output.read_bytes()[previous:]) is not None
                     and "SQUAD" in capture().splitlines()[0]
                     and "Ctrl+C quit" in capture().splitlines()[-1])
                resize.append((time.monotonic() - started) * 1000)
            print(json.dumps({"phase": "resize-streaming" if streaming else "resize", "ms": resize}), flush=True)
            if streaming and not active_only:
                offset, start_cpu, start = output.stat().st_size, cpu(pid), time.monotonic()
                chunks = Proxy.chunks
                time.sleep(idle_seconds)
                elapsed, used = time.monotonic() - start, cpu(pid) - start_cpu
                data = output.read_bytes()[offset:]
                frames = len(re.findall(rb"\x1b\[\?25[hl]", data))
                print(json.dumps({"phase": "streaming-output", "seconds": elapsed,
                                  "cpu_percent": used / elapsed * 100, "fps": frames / elapsed,
                                  "bytes_per_second": len(data) / elapsed, "fixture_chunks": Proxy.chunks - chunks}), flush=True)
        if os.environ.get("PERF_PROFILE"):
            profiler = subprocess.Popen(["samply", "record", "-s", "--unstable-presymbolicate", "-p", pid,
                                         "-d", "12", "-o", os.environ["PERF_PROFILE"] + f"-{os.getpid()}.json.gz"])
            started = time.monotonic()
            while time.monotonic() - started < 12:
                for width, height in ((140, 42), (80, 24)):
                    tmux("resize-window", "-t", "room", "-x", str(width), "-y", str(height))
                    send("x")
                    tmux("send-keys", "-t", "room", "BSpace")
                    time.sleep(.02)
            try:
                code = profiler.wait(timeout=20)
            except subprocess.TimeoutExpired:
                profiler.terminate()
                code = profiler.wait()
            print("samply_exit=" + str(code), flush=True)
        if os.environ.get("PERF_LAUNCH_PROFILE"):
            for _ in range(100):
                tmux("resize-window", "-t", "room", "-x", "80", "-y", "24")
                time.sleep(.025)
                tmux("resize-window", "-t", "room", "-x", "140", "-y", "42")
                time.sleep(.025)
    finally:
        if child is not None:
            tmux("send-keys", "-t", "room", "C-c")
            try:
                child.wait(timeout=5)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait()
            os.close(master)
        provider.terminate()
        provider.wait()
