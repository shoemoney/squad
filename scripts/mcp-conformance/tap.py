"""Transparent stdio recorder for the unmodified Inspector CLI."""
import json
import subprocess
import sys
import threading
import time
from pathlib import Path

config = json.load(open(sys.argv[1]))
server = config["stdio"]
process = subprocess.Popen([server["command"], *server["args"]], cwd=server["cwd"],
                           stdin=subprocess.PIPE, stdout=subprocess.PIPE)
lock = threading.Lock()


def disconnect():
    while process.poll() is None:
        if Path(sys.argv[3]).exists():
            process.stdin.close()
            return
        time.sleep(0.02)


threading.Thread(target=disconnect, daemon=True).start()


def copy(source, destination, direction):
    try:
        while line := source.readline():
            with lock, open(sys.argv[2], "ab") as log:
                log.write(json.dumps({"direction": direction, "message": json.loads(line)}).encode() + b"\n")
            destination.write(line)
            destination.flush()
    except (BrokenPipeError, ValueError):
        pass
    finally:
        destination.close()


threading.Thread(target=copy, args=(sys.stdin.buffer, process.stdin, "client"), daemon=True).start()
copy(process.stdout, sys.stdout.buffer, "server")
process.wait(timeout=10)
