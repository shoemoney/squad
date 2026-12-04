#!/usr/bin/python3
"""Verify published artifacts against reviewed hashes, dimensions and credential scans."""
import hashlib,json,subprocess
from pathlib import Path
from PIL import Image
b=Path(__file__).resolve().parent; repo=b.parents[2]; prefix=b'sk'+b'-or'+b'-'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
checks=[]
expected={'hero','setup','start-menu','chain','price-prompt','result-reader','member-failover','sessions','help','themes','tool-server','command-line'}
for n in sorted(expected):
 d=b/'evidence'/n;m=json.loads((d/'measure.json').read_text());assert m['visual_review']=='passed',n
 assert m['gif_bytes']==(b/f'{n}.gif').stat().st_size<8000000
 assert 1200<=m['width']<=1400
 for ext,h in m['sha256'].items(): assert sha(b/f'{n}{ext}')==h,(n,ext)
 assert sha(b/'tapes'/f'{n}.tape')==m['tape_sha256']
 frames=sorted(d.glob('frame-*.png'));assert len(frames)==6
 for f in frames: assert sha(f)==m['review_frames'][f.name]
 for f in frames:
  with Image.open(f) as im: assert im.width==m['width'] and im.height==m['height']
 scan={'tape':(b/'tapes'/f'{n}.tape').read_bytes(),'gif_frame_text':(d/'frames.txt').read_bytes(),'mp4_metadata':subprocess.check_output(['ffprobe','-v','error','-show_format','-show_streams','-of','json',str(b/f'{n}.mp4')])}
 assert not any(prefix in data.lower() for data in scan.values()),n
 assert not any(m['credential_prefix_matches'].values()),n
 checks.append(dict(recording=n,gif_bytes=m['gif_bytes'],seconds=m['seconds'],full_size_frames=6,visual_review='passed',provider_prefix_matches=0))
edit=json.loads((b/'evidence/hero/edit.json').read_text())
kept=sum(z-a for a,z in edit['kept_intervals'])
assert abs(kept-json.loads((b/'evidence/hero/measure.json').read_text())['seconds'])<.11
assert edit['playback_speed']==1
assert [label['text'] for label in edit['labels']]==['TIME CUT, 17 s','TIME CUT, 24 s']
assert abs(edit['source_seconds']-kept-41)<.11
source=json.loads((b/'build.json').read_text())['source_commit']
changed=subprocess.check_output(['git','diff','--name-only',source],cwd=repo,text=True).splitlines()
assert all(p.startswith('docs/media/v1.0.0/') for p in changed),changed
receipt=dict(recordings=checks,source_commit=source,all_gifs_under_8mb=True,all_widths_1200_to_1400=True,full_size_frames_reviewed=72,provider_prefix_matches=0,only_new_media_folder_changed=True)
(b/'verification.json').write_text(json.dumps(receipt,indent=2)+'\n')
print('PASS: 12 recordings, 72 reviewed full-size frames, dimensions, sizes, hashes, zero provider-prefix matches, scoped changes')
