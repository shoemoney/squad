#!/usr/bin/env python3
"""Bound concurrent suites and share one owned CPU/disk stress load."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import select
import signal
import subprocess
import sys
import threading
import time

parser = argparse.ArgumentParser()
parser.add_argument('phase', choices=['discovery', 'verification'])
parser.add_argument('--only', required=True, help='comma-separated run numbers')
parser.add_argument('--wait-pid', type=int, help='finish an earlier scheduler before starting')
parser.add_argument('--remove-handoff-marker', type=Path)
args = parser.parse_args()
root = Path(__file__).resolve().parents[2]
tools = Path.home() / 'squad-targets/flakes-tools'
if args.wait_pid:
    fd = os.pidfd_open(args.wait_pid)
    poller = select.poll()
    poller.register(fd, select.POLLIN)
    poller.poll()
    os.close(fd)
if args.remove_handoff_marker:
    assert json.loads(args.remove_handoff_marker.read_text()) == {'scheduler_handoff': True}
    args.remove_handoff_marker.unlink()
weights = [1, 4, 16, 16, 4, 4, 16, 4] if args.phase == 'discovery' else [4, 16, 16, 4, 16]
condition = threading.Condition()
used = 0
loads = []
files = []

def run(number):
    global used
    weight = weights[number-1]
    with condition:
        condition.wait_for(lambda: used + weight <= 20)
        used += weight
        print(json.dumps(dict(event='start', run=number, threads=weight, active_test_slots=used, epoch=time.time())), flush=True)
    try:
        subprocess.run([sys.executable, str(root / 'scripts/flake-hunt/run.py'), args.phase,
                        '--only', str(number), '--external-stress'], cwd=root, check=True)
    finally:
        with condition:
            used -= weight
            print(json.dumps(dict(event='finish', run=number, active_test_slots=used, epoch=time.time())), flush=True)
            condition.notify_all()

try:
    for _ in range(8):
        loads.append(subprocess.Popen(['nice', '-n', '10', 'yes'], stdout=subprocess.DEVNULL, start_new_session=True))
    for i in range(2):
        path = tools / f'coordinator-{args.phase}-load-{i}'
        files.append(path)
        loads.append(subprocess.Popen(['bash', '-c', 'while :; do dd if=/dev/zero of="$1" bs=1M count=64 conv=fdatasync status=none; done', 'stress', str(path)], stderr=subprocess.DEVNULL, start_new_session=True))
    numbers = [int(value) for value in args.only.split(',')]
    with ThreadPoolExecutor(max_workers=len(numbers)) as executor:
        futures = [executor.submit(run, number) for number in numbers]
        for future in futures:
            future.result()
finally:
    for load in loads:
        os.killpg(load.pid, signal.SIGTERM)
    for load in loads:
        load.wait()
    for path in files:
        path.unlink(missing_ok=True)
