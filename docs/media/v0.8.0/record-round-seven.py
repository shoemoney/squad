#!/usr/bin/python3
"""One-command round-seven capture, edit, scans, crop and word/hold/deadline gates."""
import hashlib,json,os,subprocess,sys
from pathlib import Path
b=Path('docs/media/v0.8.0');r=Path('docs/reports/recordings-evidence/round-7');media=r/'media';binary=str(Path(sys.argv[1]).resolve());plan=b/'camera-plan-r7.json';names=list(json.loads(plan.read_text()));only=os.environ.get('REC_ONLY');names=[n for n in names if not only or n in only.split(',')]
env=os.environ.copy();env.update(REC_BINARY=binary,REC_MEDIA_DIR=str(media.resolve()),REC_EVIDENCE_ROOT=str(r.resolve()),REC_CAMERA_PLAN=str(plan.resolve()),REC_TIMELINE='1',REC_CAPTION_HEIGHT='64',REC_SCAN_RAW='1',OMP_THREAD_LIMIT='1',TMPDIR='/data/cache/targets/recordings')
def run(a,**kw):return subprocess.run(a,check=True,env=env,**kw)
def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
run([sys.executable,str(b/'test-hold-seven.py'),str(r)])
run([sys.executable,str(b/'test-cell-check.py'),str(r)])
if not os.environ.get('REC_EDIT_ONLY'):run([sys.executable,str(b/'capture-round-seven.py'),binary,'7'])
for n in names:
 d=r/n
 if not (d/'source-timeline.json').exists() or json.loads((d/'source-timeline.json').read_text()).get('source_capture_sha256')!=sha(d/'raw.mp4'):
  with (d/'match-capture.py.log').open('w') as f:run([sys.executable,str(b/'match-capture.py'),n],stdout=f,stderr=subprocess.STDOUT)
  matched=json.loads((d/'source-timeline.json').read_text());matched['source_capture_sha256']=sha(d/'raw.mp4');(d/'source-timeline.json').write_text(json.dumps(matched,indent=2)+'\n')
 if os.environ.get('REC_PLAN_ONLY'):
  run([sys.executable,str(b/'spotlight-camera-r7.py'),n]);continue
 stamp=dict(capture=json.loads((d/'source-capture.json').read_text()),plan=json.loads(plan.read_text())[n],scripts={s:sha(b/s) for s in ['spotlight-camera-r7.py','evidence.py','scan.py']});done=d/'edit-complete.json'
 if not done.exists() or json.loads(done.read_text())!=stamp:
  previous=json.loads(done.read_text()) if done.exists() else {}
  same_capture=previous.get('capture')==stamp['capture'] and previous.get('plan')==stamp['plan']
  same_camera=same_capture and previous.get('scripts',{}).get('spotlight-camera-r7.py')==stamp['scripts']['spotlight-camera-r7.py']
  for s in ['spotlight-camera-r7.py','evidence.py','scan.py']:
   if s=='spotlight-camera-r7.py' and same_camera:
    print(n+': unchanged camera retained',flush=True);continue
   if s=='scan.py' and (d/'credential-scan.json').exists():
    scanned=json.loads((d/'credential-scan.json').read_text())
    if all(sha(media/(n+ext))==value for ext,value in scanned['sha256'].items()) and scanned.get('raw_sha256')==sha(d/'raw.mp4') and scanned['byte_matches']==scanned['ocr_matches']==scanned['ocr_broader_prefix_matches']==0:
     print(n+': verified unchanged credential-scan hashes',flush=True);continue
   print(n+': '+s,flush=True)
   with (d/(s+'.log')).open('w') as f:run([sys.executable,str(b/s),n],stdout=f,stderr=subprocess.STDOUT)
  done.write_text(json.dumps(stamp,indent=2)+'\n')
 for s in ['hold-check.py','crop-check.py']:run([sys.executable,str(b/s),str(r),'--clip',n])
 measured=json.loads((d/'measure.json').read_text());assert measured['gif']['bytes']<8000000
 print('Completed '+n,flush=True)
if os.environ.get('REC_PLAN_ONLY'):raise SystemExit(0)
if not only:
 for s in ['hold-check.py','crop-check.py']:run([sys.executable,str(b/s),str(r)])
 (r/'camera-plan.json').write_bytes(plan.read_bytes())
 build=json.loads((r/'build.json').read_text());build['camera_plan_sha256']=sha(plan);(r/'build.json').write_text(json.dumps(build,indent=2)+'\n')
 run([sys.executable,str(b/'check-theme-seven.py'),str(r)])
 run([sys.executable,str(b/'verify-seven.py'),str(r)])
 print('Complete round seven. Visual inspection required before publication.',flush=True)
