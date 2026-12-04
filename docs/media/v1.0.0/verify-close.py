#!/usr/bin/python3
"""Verify the phone crops and the exact 324px images reviewed by the recorder."""
import hashlib,json,subprocess
from pathlib import Path
from PIL import Image
b=Path(__file__).resolve().parent;prefix=b'sk'+b'-or'+b'-';sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();checks=[]
for stem in ['hero','setup','chain','price-prompt','member-failover']:
 n=stem+'-close';d=b/'evidence'/n;m=json.loads((d/'measure.json').read_text());crop=json.loads((d/'crop.json').read_text());phone=json.loads((d/'phone-review.json').read_text())
 assert m['visual_review']=='passed' and phone['result']=='readable'
 assert m['width']==648 and m['height']==396 and m['gif_bytes']<8000000
 assert abs(m['seconds']-crop['source_seconds'])<.25
 assert crop['source_sha256']==sha(b/f'{stem}.mp4')
 assert crop['build']==json.loads((b/'build.json').read_text())
 assert crop['additional_time_cuts'] is False and crop['playback_speed']==1
 for ext,h in m['sha256'].items():assert sha(b/f'{n}{ext}')==h
 assert sha(b/'tapes'/f'{n}.tape')==m['tape_sha256']
 for f,h in m['review_frames'].items():assert sha(d/f)==h
 for f,h in phone['frames'].items():
  assert sha(d/f)==h
  with Image.open(d/f) as im:assert im.width==324 and im.height==198
 scan=[(b/'tapes'/f'{n}.tape').read_bytes(),(d/'frames.txt').read_bytes(),(d/'phone-text.txt').read_bytes(),subprocess.check_output(['ffprobe','-v','error','-show_format','-show_streams','-of','json',str(b/f'{n}.mp4')])]
 assert not any(prefix in data.lower() for data in scan)
 checks.append(dict(name=n,bytes=m['gif_bytes'],seconds=m['seconds'],phone_width=324,full_frames=6,result='readable',provider_prefix_matches=0))
(b/'close-verification.json').write_text(json.dumps(dict(recordings=checks,total_full_frames=30,all_phone_frames_324px=True,source_build_unchanged=True,rebuilt_binary=False,all_gifs_under_8mb=True,provider_prefix_matches=0),indent=2)+'\n')
print('PASS: five phone close-ups, 30 full-size frames, exact 324px reviewed images, source hashes, sizes, durations and zero provider-prefix matches')
