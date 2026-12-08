#!/usr/bin/python3
"""Full, unzoomed candidate fix evidence from named VHS snapshots and the
first ready-room anchor. Never selects a hard-coded timestamp. Review separately.
"""
import json, math, subprocess, sys, tempfile
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
root=Path(sys.argv[1]); out=root/'checks'; out.mkdir(exist_ok=True)
fontfile='/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf'
caption_font=ImageFont.truetype(fontfile,32); tile_font=ImageFont.truetype(fontfile,18)
items=[('hero','entry-and-scores','reader-header'),('hero','champion-next-step','guided-menu'),('chain','prd-title','prd-first-page'),('chain','prd-content','prd-definition-of-done'),('themes','mocha','theme-live-preview'),('themes','dracula','theme-contrast-preview'),('expert','expert','expert-strip'),('first-run','free-scan','scan-footer'),('first-run','picker','picker-footer'),('failure','repair','repair-footer')]
manifest=[]
for clip,moment,label in items:
 d=root/clip; timeline=json.loads((d/'timeline.json').read_text()); anchor=timeline['anchors'][moment]
 source=next(d/folder/(moment+'.png') for folder in ['steps','marks','cuts'] if (d/folder/(moment+'.png')).exists())
 im=Image.open(source).convert('RGB'); assert im.size==(1320,840)
 canvas=Image.new('RGB',(1320,904),'#11111b');canvas.paste(im,(0,64));ImageDraw.Draw(canvas).text((16,14),'offline fixture · Squad v0.8.0',font=caption_font,fill='#cdd6f4');canvas.save(out/(label+'.png'))
 manifest.append({'check':label,'clip':clip,'tape_line':anchor['tape_line'],'raw_match_frame':anchor['raw_frame'],'source':str(source),'method':'Entire unzoomed named VHS snapshot, caption strip added outside the terminal.'})
# Inspect every frame spanning the first ready-room frame. The anchor is the
# named room-open snapshot's earliest match, not an assumed elapsed time.
timeline=json.loads((root/'first-run/timeline.json').read_text()); at=timeline['anchors']['room-open']['output_frame']; count=timeline['output_frame_count']; ids=list(range(max(0,at-10),min(count,at+10)))
with tempfile.TemporaryDirectory() as tmp:
 subprocess.run(['ffmpeg','-v','error','-i',str(root/'media/first-run.mp4'),'-vsync','0',tmp+'/%05d.png'],check=True)
 w=660;h=452;th=h+28;sheet=Image.new('RGB',(w*5,th*math.ceil(len(ids)/5)),'#11111b');draw=ImageDraw.Draw(sheet)
 for pos,i in enumerate(ids):
  im=Image.open(Path(tmp)/f'{i+1:05}.png').convert('RGB').resize((w,h));x=pos%5*w;y=pos//5*th;sheet.paste(im,(x,y+28));draw.text((x+8,y+3),f'{i/10:.2f}s · frame {i}',font=tile_font,fill='white')
 sheet.save(out/'wizard-transition.png')
manifest.append({'check':'wizard-transition','clip':'first-run','tape_line':timeline['anchors']['room-open']['tape_line'],'ready_room_anchor_frame':at,'frames':ids,'method':'Every encoded frame from one second before the named first ready-room match through one second after; no cuts in this clip.'})
(out/'sources.json').write_text(json.dumps(manifest,indent=2)+'\n')
print('Wrote unzoomed checks and all-frame wizard transition strip.')
