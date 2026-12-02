#!/usr/bin/python3
"""Decode the actual optimized GIF at a named tape payoff for phone inspection."""
import json,os,sys
from pathlib import Path
from PIL import Image
name=sys.argv[1];root=Path(os.environ['REC_EVIDENCE_ROOT']);media=Path(os.environ['REC_MEDIA_DIR']);d=root/name
moments={'hero':'champion-next-step','guided-start':'first-result','chain':'prd-content','themes':'light','expert':'expert','first-run':'picker','failure':'cause-and-options','mcp':'report'}
m=('first-answer' if root.name=='round-7' and name=='first-run' else moments[name]);timeline=json.loads((d/'timeline.json').read_text());at=timeline['anchors'][m]['output_frame']/timeline['fps']
g=Image.open(media/(name+'.gif'));elapsed=0
for i in range(g.n_frames):
 g.seek(i);elapsed+=g.info.get('duration',100)/1000
 if elapsed>at:break
im=g.convert('RGB');target=d/('gif-'+m+'-420.png');im.resize((420,round(im.height*420/im.width))).save(target)
p=d/'measure.json';j=json.loads(p.read_text());j['gif']['payoff_derivative']={'moment':m,'tape_derived_seconds':at,'decoded_gif_frame':i,'path':target.name};p.write_text(json.dumps(j,indent=2)+'\n')
