"""Render observed request intervals; one live run per build, no benchmark claim."""
from pathlib import Path
import json,math
from PIL import Image,ImageDraw,ImageFont
root=Path(__file__).resolve().parent
metrics=json.loads((root/'stage-metrics.json').read_text())
baseline={'Setup/readiness':16.6,'Tournament':128.7,'Blow it up':145.9,'Patch':90.0,'Negative Nancy':562.3,'PRD':480.8,'Survey B*':205.4}
current={r['stage']:r['request_interval_seconds'] for r in metrics['A']}
current['Survey B*']=metrics['B_survey']['request_interval_seconds']
font=ImageFont.truetype('/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf',15)
im=Image.new('RGB',(1000,700),'white');d=ImageDraw.Draw(im)
d.text((20,15),'Observed stage time — older frozen build vs c1d41a628',font=font,fill='#111827')
d.text((20,40),'First provider request to last receipt, including automatic repairs',font=font,fill='#475569')
maximum=math.ceil(max([*baseline.values(),*current.values()])/60/5)*5
left=210;scale=680/maximum
for minute in range(0,maximum+1,5):
    x=left+minute*scale;d.line((x,100,x,615),fill='#e2e8f0');d.text((x-8,620),str(minute),font=font,fill='#475569')
for i,(name,seconds) in enumerate(baseline.items()):
    y=110+i*70;d.text((15,y+10),name+(' (failed)' if name=='PRD' else ''),font=font,fill='#111827')
    for offset,value,color in [(0,seconds,'#94a3b8'),(23,current[name],'#2563eb')]:
        width=value/60*scale
        d.rectangle((left,y+offset,left+max(width,1),y+offset+17),fill=color)
        d.text((left+width+7,y+offset),f'{value/60:.1f}m',font=font,fill='#111827')
d.rectangle((20,75,35,88),fill='#94a3b8');d.text((43,72),'5a142ea132',font=font,fill='#111827')
d.rectangle((230,75,245,88),fill='#2563eb');d.text((253,72),'c1d41a628',font=font,fill='#111827')
d.text((15,650),'One live observation each; provider variability and overlapping jobs apply.',font=font,fill='#475569')
d.text((15,673),'* B question is equivalent in scope, not recoverably verbatim from baseline.',font=font,fill='#475569')
im.save(root/'stage-time-comparison.png')
