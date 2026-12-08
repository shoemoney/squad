#!/usr/bin/python3
"""Fail when a card's fully enlarged reading interval is too short."""
import json,sys
from pathlib import Path
root=Path(sys.argv[1]); rows=[];samples=[];caption_collisions=[];clip=sys.argv[3] if len(sys.argv)==4 and sys.argv[2]=='--clip' else None
if any(json.loads(p.read_text()).get('schema')==7 for p in root.glob('*/timeline.json')):
 import subprocess
 raise SystemExit(subprocess.call([sys.executable,str(Path(__file__).with_name('hold-check-seven.py')),*sys.argv[1:]]))
if any(json.loads(p.read_text()).get('schema')==6 for p in root.glob('*/timeline.json')):
 import subprocess
 raise SystemExit(subprocess.call([sys.executable,str(Path(__file__).with_name('hold-check-six.py')),*sys.argv[1:]]))
for path in sorted(root.glob('*/timeline.json')):
 if clip and path.parent.name!=clip:continue
 timeline=json.loads(path.read_text())
 for name,a in timeline.get('anchors',{}).items():
  if not a.get('key_moment') or not a.get('spotlight_panels'):continue
  t=a['output_frame']/timeline['fps'];active=next((z for z in timeline['zooms'] if z['start']<=t<z['end']),None)
  ok=bool(active) and active['start']+.4-.001<=t and t+1<=active['end']-(0 if active.get('hold_end') else .4)+.001
  samples.append(dict(clip=path.parent.name,moment=name,seconds=t,whole_strip_in_full_size_hold=ok))
 if timeline.get('source_width'):
  from PIL import ImageFont
  font='/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf';left_font=ImageFont.truetype(font,32);right_font=ImageFont.truetype(font,26)
  left_end=24+left_font.getbbox('offline fixture · Squad v0.8.0')[2]
  def output(i):return i-sum(max(0,min(i,c['end_frame'])-c['start_frame']) for c in timeline['cuts'])
  for frame in range(timeline['output_frame_count']):
   t=frame/timeline['fps'];labels=[b['text'] for b in timeline.get('badges',[]) if b['start']<=t<b['end']]
   if any(z['start']<=t<z['end'] for z in timeline['zooms']):labels.append('zoom')
   for c in timeline['cuts']:
    at=output(c['start_frame'])/timeline['fps']
    if at<=t<at+1.8:labels.append(('TIME CUT' if c['kind']=='wait' else 'CUT')+f" {c['removed_seconds']:g} s")
   if labels:
    right_start=timeline['source_width']-64-right_font.getbbox(' · '.join(labels))[2]
    if right_start<left_end+24:caption_collisions.append(dict(clip=path.parent.name,frame=frame,gap=right_start-left_end))
 for z in timeline['zooms']:
  required=3 if z['line_count']>=5 else 2.5
  actual=round(z['end']-z['start']-.4-(0 if z.get('hold_end') else .4),3)
  rows.append(dict(clip=path.parent.name,moment=z['moment'],lines=z['line_count'],stable_seconds=actual,required_seconds=required,opaque=z.get('opaque',False),pass_=actual+.001>=required and z.get('opaque',False)))
result={'pass':bool(rows) and all(r['pass_'] for r in rows) and all(s['whole_strip_in_full_size_hold'] for s in samples) and not caption_collisions,'method':'timeline end-start minus 0.4 s entrance and 0.4 s exit; no exit deducted for final held cards. Five or more source text lines require 3 s, other cards 2.5 s. Theme insets also satisfy this bound.','checks':rows,'key_strip_samples':samples,'caption_collisions':caption_collisions}
(root/'checks').mkdir(exist_ok=True);(root/clip/'hold-check.json' if clip else root/'checks/hold-check.json').write_text(json.dumps(result,indent=2)+'\n')
print('Hold gate:',len(rows),'cards;',sum(not r['pass_'] for r in rows)+sum(not s['whole_strip_in_full_size_hold'] for s in samples)+len(caption_collisions),'failures')
raise SystemExit(0 if result['pass'] else 1)
