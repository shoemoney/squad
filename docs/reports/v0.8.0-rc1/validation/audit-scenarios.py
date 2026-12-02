#!/usr/bin/env python3
"""Assert final decision-screen contracts and write the observed scenario table."""
import argparse
import json
from pathlib import Path
import re

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--captures',type=Path,default=Path(__file__).resolve().parents[1]/'scenarios')
parser.add_argument('--candidate',type=Path,default=Path(__file__).resolve().parents[1]/'candidate.json')
args = parser.parse_args()
candidate=json.loads(args.candidate.read_text())
contracts={
    'large-74k':('PRD saved:',None),
    'auth-401':('The key was rejected','Check the OpenRouter key'),
    'rate-429':('Rate limited (429)','Retry'),
    'timeout-504':('The model timed out (504)','Retry'),
    'context-refused':('Request cannot start as configured','Choose different models'),
    'save-failed':('Permission denied saving','Save what exists'),
    'disconnect-resume':('The connection dropped','Retry'),
    'cancelled-contest':('Stopped','Retry'),
}
rows=[]
for size in ['80x24','140x42']:
    for scenario,(cause,choice) in contracts.items():
        folder=args.captures/(scenario+'-'+size)
        paths=list(folder.glob('*-final.txt'))
        assert len(paths)==1,(folder,paths)
        text=paths[0].read_text()
        assert cause in text,(folder,'cause missing',cause)
        assert 'Ctrl+C' in text and 'Esc' in text,(folder,'exit missing')
        assert '-. [' not in text,(folder,'broken row number')
        selected=next((line.strip() for line in text.splitlines() if line.lstrip().startswith('>')),None)
        assert selected,(folder,'preselection missing')
        if scenario=='large-74k':
            remaining=int(re.search(r'(\d+) findings? remain',text)[1])
            choice='Patch the holes' if remaining else 'Back to the room'
            proof=json.loads((folder/'large-result-proof.json').read_text())
            assert proof['saved_bytes']>=74*1024 and proof['forfeits']==0
        assert choice in selected,(folder,choice,selected)
        if scenario=='auth-401':
            details=list(folder.glob('*-retry-unavailable.txt'))
            assert len(details)==1,(folder,'disabled Retry detail missing')
            detail=details[0].read_text()
            assert 'Unavailable:' in detail and 'key' in detail.lower() and '[r]' in detail
            assert '[r]' in text
        if scenario=='large-74k':
            attacks=list(folder.glob('*-blow-it-up-result.txt'))
            assert len(attacks)==1,(folder,'attack result missing')
            attack=attacks[0].read_text()
            attack_choice=next((line for line in attack.splitlines() if line.lstrip().startswith('>')), '')
            assert 'Patch the holes' in attack_choice,(folder,attack_choice)
            assert re.search(r'[1-9]\d* findings? remain',attack),(folder,'remaining findings missing')
        if scenario not in ['save-failed']:
            assert '[s]' not in text,(folder,'impossible save recovery')
        manifest=json.loads((folder/'events.jsonl').read_text().splitlines()[0])
        assert manifest['source_commit']==candidate['source_commit']
        assert manifest['binary_sha256']==candidate['binary_sha256']
        headline=next(line.strip() for line in text.splitlines() if line.strip())
        rows.append({'scenario':scenario,'size':size,'headline':headline,'visible_cause':cause,
                     'preselected':choice,'selected_row':selected,
                     'exit':'Esc cancel; Ctrl+C exit' if scenario=='context-refused' else 'q/Esc back to room; Ctrl+C exit',
                     'text':str(paths[0].relative_to(args.captures)),'png':str(paths[0].with_suffix('.png').relative_to(args.captures))})
(args.captures/'audit.json').write_text(json.dumps({'source_commit':candidate['source_commit'],'screens':rows,'result':'passed'},indent=2)+'\n')
lines=['| Scenario | Size | Headline / cause shown | Preselected | Exit shown |','|---|---|---|---|---|']
for row in rows:
    label=row['visible_cause'] if row['scenario']=='save-failed' else row['headline']
    lines.append(f"| [{row['scenario']}]({row['png']}) | {row['size']} | {label} | {row['preselected']} | {row['exit']} |")
(args.captures/'table.md').write_text('\n'.join(lines)+'\n')
print(f'{len(rows)} final decision screens: cause, preselection, exits, numbering, save gating and provenance passed')
