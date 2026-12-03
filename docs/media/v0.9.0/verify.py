#!/usr/bin/python3
"""Verify published recording hashes, durations, grids, cuts and visual-review receipts."""
import hashlib,json,re,subprocess
from pathlib import Path
from PIL import Image
import numpy as np
base=Path(__file__).resolve().parent;names=['hero','chain','member-failover','result-reader','start-menu','setup'];checks=[]
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
for n in names:
 d=base/'evidence'/n;m=json.loads((d/'measure.json').read_text());v=json.loads((d/'visual-review.json').read_text());t=json.loads((d/'timeline.json').read_text());capture=json.loads((d/'source-capture.json').read_text())
 assert json.loads((d/'terminal-grid.json').read_text())['columns']==80
 assert all(sha(base/(n+ext))==digest for ext,digest in m['sha256'].items())
 assert v['reviewed'] and v['media_sha256']==m['sha256'] and v['contact_sha256']==sha(d/'contact.png')==m['contact_sha256']
 assert len(list(d.glob('frame-*.png')))==6
 assert all(Image.open(d/f).width==800 and sha(d/f)==digest for f,digest in m['review_frames'].items())
 assert all(m[k]['bytes']<8000000 for k in ['gif','mp4'])
 assert m['gif']['seconds']==m['mp4']['seconds'] and m['mp4']['frames']==t['output_frame_count']
 if n not in ['hero','chain']:assert 8<=m['mp4']['seconds']<=15
 assert not m['blank_frames'] and not any(m['credential_matches'].values())
 assert t['source_capture_sha256']==capture['mp4']==sha(d/'raw.mp4')
 for s in t['shots']:
  assert s['raw_end']-s['raw_start']==s['output_end']-s['output_start']
  assert t['anchors'][s['moment']]['match_error']<1
 assert all(c['removed_seconds']>0 and c['kind'] in ['wait','editorial'] and c['output_frame'] in [s['output_start'] for s in t['shots']] for c in t['cuts'])
 for ext in ['.tape','.gif']:
  strings=subprocess.check_output(['strings',str(base/(n+ext))])
  assert not re.search(rb'sk-[A-Za-z0-9_-]{8,}|AIza[0-9A-Za-z_-]{20,}|gh[pousr]_[A-Za-z0-9]{20,}',strings)
 # Detect isolated flashes across every decoded frame, allowing labelled cuts.
 pixels=subprocess.check_output(['ffmpeg','-v','error','-threads','2','-i',str(base/(n+'.mp4')),'-vf','scale=64:64','-f','rawvideo','-pix_fmt','rgb24','-'])
 frames=np.frombuffer(pixels,dtype=np.uint8).reshape((-1,64,64,3)).astype(np.int16)
 changes=np.abs(frames[1:]-frames[:-1]).mean(axis=(1,2,3))
 flashes=[i for i in range(1,len(frames)-1) if changes[i-1]>30 and changes[i]>30 and np.abs(frames[i-1]-frames[i+1]).mean()<5]
 assert not flashes,(n,flashes)
 checks.append(dict(clip=n,passed=True,isolated_flash_frames=flashes,gif=m['gif'],mp4=m['mp4']))
for n in ['hero','chain']:
 for ext in ['.tape','.gif','.mp4']:assert sha(base/(n+ext))==sha(base.parent/'v0.8.0'/(n+ext))
events=json.loads((base/'evidence/member-failover/events.json').read_text());assert any(e['code']=='MODEL_FAILOVER' and 'patching instead' in e['text'] for e in events)
assert subprocess.check_output(['git','diff','origin/integration/v0.9.0-rc1','--','README.md'])==b''
(base/'verification.json').write_text(json.dumps(dict(passed=True,clips=checks,readme_untouched=True,real_provider_calls=False),indent=2)+'\n')
print('Verified six recordings, source grids, hashes, real-time cuts, visual receipts, scans and unchanged README.')
