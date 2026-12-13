#!/usr/bin/env python3
"""Run explicit-roster matched full pipelines; credentials enter only via environment."""
import argparse
import datetime as dt
import json
import os
from pathlib import Path
import re
import subprocess
import time
import urllib.request
import urllib.parse
import socket


def timestamp(value):
    return dt.datetime.fromisoformat(value.replace('Z', '+00:00'))


def first_arm(pair):
    return 'A' if pair % 2 else 'B'


def validate_order(record):
    if record['firstArm'] != first_arm(record['pair']):
        raise ValueError('First arms must alternate A/B by pair number')


def ready(record, arm, now):
    first = record['firstArm']
    if arm == first:
        return arm not in record['arms'], 0
    previous = record['arms'].get(first)
    if not previous or not previous.get('summary'):
        return False, None
    summary = previous['summary']
    run = load_run(summary)
    ends = [t['endedAt'] for t in run.get('turns', []) if t.get('dispatched') and t.get('pack')]
    since = max(ends) if ends else summary['endedAt']
    remaining = 3601 - (now - timestamp(since)).total_seconds()
    return remaining <= 0 and arm not in record['arms'], max(0, remaining)


def read(path):
    return json.loads(path.read_text())


def save(path, value):
    temp = path.with_suffix('.tmp')
    temp.write_text(json.dumps(value, indent=2) + '\n')
    temp.replace(path)


def load_run(summary):
    if not summary.get('folder'):
        return {}
    path = Path(summary['folder']) / 'run.json'
    return read(path) if path.exists() else {}


def paid(root):
    # Costs are counted even if a process died before writing its summary.
    runs = list(root.glob('pair-*/squad-prds/*/run.json'))
    total = sum(max(r.get('total_micros', 0), sum(t.get('costMicros') or 0 for t in r.get('turns', []))) for r in map(read, runs))
    return total + sum(read(p).get('costMicros', 0) for p in root.rglob('*-receipt.json'))


def muse_turns(root):
    # The shared counter includes Claude. Charge any unrecorded spawn to Muse
    # conservatively, while subtracting only proven dispatched Claude turns.
    counter = root / 'round-data/cli-calls.json'
    all_cli = read(counter).get('calls', 0) if counter.exists() else 0
    claude = sum(t.get('dispatched', False) and t.get('model') == 'cli:claude'
                 for path in root.glob('pair-*/squad-prds/*/run.json')
                 for t in read(path).get('turns', []))
    return max(0, all_cli - claude)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--root', type=Path, required=True)
    p.add_argument('--binary', type=Path, required=True)
    p.add_argument('--muse', type=Path, required=True)
    p.add_argument('--claude', type=Path, help='Phase 4: Muse writers/attackers and Claude Opus leader; fresh aigate selection per B arm')
    p.add_argument('--paid-cap', type=float, default=15)
    p.add_argument('--turn-cap', type=int, default=60)
    p.add_argument('--pairs', nargs='+', type=int)
    p.add_argument('--repair-pair', type=int)
    args = p.parse_args()
    root = args.root.resolve()
    if root.is_relative_to(Path(__file__).resolve().parents[2]):
        p.error('Evidence must be outside the repository')
    state = read(root / 'benchmark-state.json')
    for pair in state:
        validate_order(pair)
    while True:
        pending = False
        for pair in state:
            if args.pairs and pair['pair'] not in args.pairs:
                continue
            for arm in [pair['firstArm'], 'B' if pair['firstArm'] == 'A' else 'A']:
                previous = pair['arms'].get(arm)
                repair = bool(previous and args.repair_pair == pair['pair'] and previous.get('summary') and not previous['summary']['success'])
                if previous and not repair:
                    if previous.get('summary') and not previous['summary']['success']:
                        raise SystemExit(f"Pair {pair['pair']} {arm} stopped. Next: inspect its summary (recommended), rerun with --repair-pair {pair['pair']} to retain it and start a fresh attempt, or exit.")
                    continue
                pending = True
                candidate = {**pair, 'arms': {a:v for a,v in pair['arms'].items() if a != arm}} if repair else pair
                ok, _ = ready(candidate, arm, dt.datetime.now(dt.timezone.utc))
                if not ok:
                    continue
                # Require $4 headroom plus $1 for judging; bound the run by the remaining round budget.
                if paid(root) + 5_000_000 > args.paid_cap * 1e6:
                    raise SystemExit('Paid projection exceeds cap. Next: inspect receipts (recommended), finish judging within remaining budget, or exit.')
                count_path = root / 'round-data/cli-calls.json'
                turns = muse_turns(root) if args.claude else read(count_path).get('calls', 0) if count_path.exists() else 0
                projected = 2 * len(pair['members']) + (0 if args.claude else 2)
                if arm == 'B' and turns + projected > args.turn_cap:
                    raise SystemExit('Muse turn projection exceeds the cap. Next: 1. Inspect saved calls (recommended); 2. Export completed pairs with cli-savings-export.py --phase4; 3. Exit without new calls.')
                if not pair['arms']:
                    usage = subprocess.run([str(args.muse), 'usage'], capture_output=True, text=True)
                    (root / f"usage-before-pair-{pair['pair']}.txt").write_text(usage.stdout + usage.stderr)
                    weekly = re.search(r'Weekly:\s*(\d+)%', usage.stdout)
                    if usage.returncode or not weekly or int(weekly[1]) > 85:
                        raise SystemExit('Weekly guard refused a new pair. Next: 1. Finish only already-started pairs with --pairs (recommended); 2. Check muse usage after the weekly reset before starting new pairs; 3. Exit with the saved state.')
                prior = previous.get('priorAttempts', []) + [previous['summary']] if repair else []
                suffix = f'-attempt-{len(prior)+1}' if prior else ''
                dest = root / f"pair-{pair['pair']}-{arm}{suffix}"
                dest.mkdir()
                env = os.environ.copy()
                env.update(SQUAD_DATA_DIR=str(root / 'round-data'), SQUAD_CLI_DAILY_MAX_CALLS=str(args.turn_cap + 2 * len(state) if args.claude else args.turn_cap), SQUAD_BENCH_MODE=pair['mode'], SQUAD_BENCH_MAX_USD=str(min(8, args.paid_cap - paid(root) / 1e6 - 1)))
                env.pop('CLAUDE_CODE_OAUTH_TOKEN', None)
                if args.claude and arm == 'B':
                    query = urllib.parse.urlencode({'host': socket.gethostname().split('.')[0]})
                    request = urllib.request.Request(os.environ['AIGATE_URL'] + '/api/select?' + query, headers={'Authorization': 'Bearer ' + os.environ['AIGATE_TOKEN']})
                    with urllib.request.urlopen(request, timeout=20) as response:
                        selected = json.load(response)
                    if not selected.get('setup_token'):
                        raise SystemExit('No Claude token selected. Next: inspect aigate availability (recommended), reselect after a quota window, or exit.')
                    env['CLAUDE_CODE_OAUTH_TOKEN'] = selected['setup_token']
                    env['SQUAD_BENCH_CLAUDE_BIN'] = str(args.claude.resolve())
                pair['arms'][arm] = {'startedAt': dt.datetime.now(dt.timezone.utc).isoformat(), 'priorAttempts': prior}
                save(root / 'benchmark-state.json', state)
                with (root / f"pair-{pair['pair']}-{arm}.log").open('w') as log:
                    subprocess.run([str(args.binary), 'env', str(dest), 'baseline' if arm == 'A' else 'routed', str(args.muse), str(root / f"task-{pair['pair']}/idea.txt"), str(root / f"task-{pair['pair']}/repo"), pair['rosterOption']], env=env, stdout=log, stderr=subprocess.STDOUT, check=True)
                summary = read(dest / 'summary.json')
                pair['arms'][arm]['summary'] = summary
                save(root / 'benchmark-state.json', state)
                print(json.dumps({'pair': pair['pair'], 'arm': arm, 'success': summary['success'], 'routing': summary.get('routing'), 'paidMicros': paid(root)}), flush=True)
                if not summary['success']:
                    if args.claude and arm == 'B' and any(t.get('outcome') == 'plan quota unavailable' and t.get('model') == 'cli:claude' for t in load_run(summary).get('turns', [])):
                        request = urllib.request.Request(os.environ['AIGATE_URL'] + '/api/events/limit', data=json.dumps({'account': selected['account'], 'host': socket.gethostname().split('.')[0]}).encode(), headers={'Authorization': 'Bearer ' + os.environ['AIGATE_TOKEN'], 'Content-Type': 'application/json'})
                        with urllib.request.urlopen(request, timeout=20) as response:
                            response.read()
                    raise SystemExit(f"Pipeline stopped; the attempt is retained. Next: 1. Inspect pair-{pair['pair']}-{arm}/summary.json (recommended); 2. Repair the reported cause, then rerun with --repair-pair {pair['pair']}; 3. Exit with the saved state.")
        if not pending:
            break
        time.sleep(5)
    save(root / 'benchmark-finished.json', {'paidMicros': paid(root), 'museTurns': muse_turns(root) if args.claude else read(root / 'round-data/cli-calls.json')['calls'], 'selectedPairs': args.pairs, 'allPairsComplete': all(all(p['arms'].get(a,{}).get('summary',{}).get('success') for a in ['A','B']) for p in state)})
    print('Complete. Next: export records (recommended), judge saved PRDs, or exit.')


if __name__ == '__main__':
    main()
