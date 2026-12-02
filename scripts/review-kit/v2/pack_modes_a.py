"""Retain text screens, PTY replays and document proof; omit disposable app state."""
import argparse
import gzip
import json
from pathlib import Path
import shutil
import sqlite3

import pyte


def pack(source, destination):
    destination.mkdir(parents=True, exist_ok=False)
    shutil.copyfile(source/'manifest.json', destination/'manifest.json')
    summaries = []
    for run in sorted(p for p in source.iterdir() if p.is_dir()):
        summary = json.loads((run/'summary.json').read_text())
        work_audit = []
        contest_audit = []
        for database in (run/'data').rglob('squad.db'):
            with sqlite3.connect(database) as db:
                work_audit.extend(dict(zip(('kind', 'target', 'status', 'error', 'count'), row))
                    for row in db.execute("SELECT kind,target,status,COALESCE(json_extract(error_json,'$.code'),''),count(*) FROM work GROUP BY 1,2,3,4"))
                contest_audit.extend(dict(zip(('kind', 'active', 'state'), row))
                    for row in db.execute("SELECT kind,active,COALESCE(json_extract(state_json,'$.state'),json_extract(state_json,'$.status')) FROM contests"))
        if summary['mode'] in ('decide', 'negotiate'):
            with sqlite3.connect(next((run/'data').rglob('squad.db'))) as db:
                if summary['mode'] == 'negotiate':
                    material = db.execute("SELECT json_extract(map_json,'$.ourSide'),json_extract(map_json,'$.counterpart') FROM contest_private_maps WHERE scope_key='negotiate.setup'").fetchone()
                    summary['input_contract'] = dict(zip(('our_side', 'counterpart'), material))
                else:
                    material = db.execute("SELECT json_extract(body,'$.decision'),json_extract(body,'$.options') FROM decide_records WHERE record_key='setup'").fetchone()
                    summary['input_contract'] = {'decision': material[0], 'options': json.loads(material[1])}
        summary['work_audit'] = work_audit
        summary['contest_audit'] = contest_audit
        summaries.append(summary)
        target = destination/run.name
        target.mkdir()
        for name in ('summary.json', 'events.jsonl', 'state.jsonl'):
            if name == 'summary.json':
                (target/name).write_text(json.dumps(summary, indent=2))
            else:
                shutil.copyfile(run/name, target/name)
        (target/'screens.txt').write_text(''.join(
            f'\n===== {p.name} =====\n{p.read_text()}' for p in sorted(run.glob('*.txt'))))
        documents = target/'documents'
        documents.mkdir()
        for doc in (run/'results').glob('*.md'):
            shutil.copyfile(doc, documents/doc.name)
        # Keep every changed screen at each PTY output event, including transient
        # frames between the state driver's polling samples. This is a text replay,
        # not a substituted native screenshot or a latency measurement.
        with gzip.open(target/'pty-frames.txt.gz', 'wt') as frames:
            for cast in sorted(run.glob('*.cast')):
                screen = None
                previous = None
                for line in cast.read_text().splitlines():
                    event = json.loads(line)
                    if isinstance(event, dict):
                        screen = pyte.Screen(event['width'], event['height'])
                        stream = pyte.Stream(screen)
                    elif event[1] == 'o':
                        stream.feed(event[2])
                        text = '\n'.join(screen.display)
                        if text != previous:
                            frames.write(f'\n===== {cast.name} t={event[0]} =====\n{text}\n')
                            previous = text
                with gzip.open(target/(cast.name+'.gz'), 'wb') as archived:
                    archived.write(cast.read_bytes())
    (destination/'matrix.json').write_text(json.dumps(summaries, indent=2))
    return summaries


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('source', type=Path)
    parser.add_argument('destination', type=Path)
    args = parser.parse_args()
    rows = pack(args.source, args.destination)
    print(f'{sum(r["completed"] for r in rows)}/{len(rows)} journeys completed')
