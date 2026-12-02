#!/usr/bin/python3
"""Fail when a card's fully enlarged reading interval is too short."""
import json,sys
from pathlib import Path
root=Path(sys.argv[1]); rows=[];samples=[];clip=sys.argv[3] if len(sys.argv)==4 and sys.argv[2]=='--clip' else None
for path in sorted(root.glob('*/timeline.json')):
 if clip and path.parent.name!=clip:continue
 timeline=json.loads(path.read_text())
 for name,a in timeline.get('anchors',{}).items():
  if not a.get('key_moment') or not a.get('spotlight_panels'):continue
  t=a['output_frame']/timeline['fps'];active=next((z for z in timeline['zooms'] if z['start']<=t<z['end']),None)
  ok=bool(active) and active['start']+.4-.001<=t and t+1<=active['end']-(0 if active.get('hold_end') else .4)+.001
  samples.append(dict(clip=path.parent.name,moment=name,seconds=t,whole_strip_in_full_size_hold=ok))
 for z in timeline['zooms']:
  required=3 if z['line_count']>=5 else 2.5
  actual=round(z['end']-z['start']-.4-(0 if z.get('hold_end') else .4),3)
  rows.append(dict(clip=path.parent.name,moment=z['moment'],lines=z['line_count'],stable_seconds=actual,required_seconds=required,opaque=z.get('opaque',False),pass_=actual+.001>=required and z.get('opaque',False)))
result={'pass':bool(rows) and all(r['pass_'] for r in rows) and all(s['whole_strip_in_full_size_hold'] for s in samples),'method':'timeline end-start minus 0.4 s entrance and 0.4 s exit; no exit deducted for final held cards. Five or more source text lines require 3 s, other cards 2.5 s. Theme insets also satisfy this bound.','checks':rows,'key_strip_samples':samples}
(root/'checks').mkdir(exist_ok=True);(root/clip/'hold-check.json' if clip else root/'checks/hold-check.json').write_text(json.dumps(result,indent=2)+'\n')
print('Hold gate:',len(rows),'cards;',sum(not r['pass_'] for r in rows)+sum(not s['whole_strip_in_full_size_hold'] for s in samples),'failures')
raise SystemExit(0 if result['pass'] else 1)
