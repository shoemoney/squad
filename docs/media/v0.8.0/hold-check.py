#!/usr/bin/python3
"""Fail when a card's fully enlarged reading interval is too short."""
import json,sys
from pathlib import Path
root=Path(sys.argv[1]); rows=[]
for path in sorted(root.glob('*/timeline.json')):
 for z in json.loads(path.read_text())['zooms']:
  required=3 if z['line_count']>=5 else 2.5
  actual=round(z['end']-z['start']-.4-(0 if z.get('hold_end') else .4),3)
  rows.append(dict(clip=path.parent.name,moment=z['moment'],lines=z['line_count'],stable_seconds=actual,required_seconds=required,opaque=z.get('opaque',False),pass_=actual+.001>=required and z.get('opaque',False)))
result={'pass':bool(rows) and all(r['pass_'] for r in rows),'method':'timeline end-start minus 0.4 s entrance and 0.4 s exit; no exit deducted for final held cards. Five or more source text lines require 3 s, other cards 2.5 s. Theme insets also satisfy this bound.','checks':rows}
(root/'checks').mkdir(exist_ok=True);(root/'checks/hold-check.json').write_text(json.dumps(result,indent=2)+'\n')
print('Hold gate:',len(rows),'cards;',sum(not r['pass_'] for r in rows),'failures')
raise SystemExit(0 if result['pass'] else 1)
