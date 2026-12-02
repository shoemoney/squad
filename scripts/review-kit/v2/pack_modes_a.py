"""Retain text screens, PTY replays and document proof; omit disposable app state."""
import argparse
import gzip
import json
from pathlib import Path
import shutil

import pyte


def pack(source, destination):
    destination.mkdir(parents=True, exist_ok=False)
    shutil.copyfile(source/'manifest.json', destination/'manifest.json')
    summaries = []
    for run in sorted(p for p in source.iterdir() if p.is_dir()):
        summary = json.loads((run/'summary.json').read_text())
        summaries.append(summary)
        target = destination/run.name
        target.mkdir()
        for name in ('summary.json', 'events.jsonl', 'state.jsonl'):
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
