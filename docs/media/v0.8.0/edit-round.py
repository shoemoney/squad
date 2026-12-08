#!/usr/bin/python3
"""One-command edit of immutable source captures, without a binary or new takes."""
import datetime,hashlib,json,os,re,shutil,subprocess,sys
from pathlib import Path
if len(sys.argv)!=3 or not all(re.fullmatch(r'\d+[a-z]?',s) for s in sys.argv[1:]):raise SystemExit('Usage: edit-round.sh <source-round> <edited-round> (4 4b)')
base=Path('docs/media/v0.8.0');reports=Path('docs/reports/recordings-evidence');source=reports/('round-'+sys.argv[1]);root=reports/('round-'+sys.argv[2]);media=root/'media';media.mkdir(parents=True,exist_ok=True)
plan=base/('camera-plan-r'+sys.argv[2]+'.json');plans=json.loads(plan.read_text());names=list(plans)
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
env=os.environ.copy();env.update(REC_EVIDENCE_ROOT=str(root.resolve()),REC_MEDIA_DIR=str(media.resolve()),REC_CAMERA_PLAN=str(plan.resolve()),REC_TIMELINE='1',REC_CAPTION_HEIGHT='64',REC_SCAN_RAW='1',OMP_THREAD_LIMIT='1')
build=json.loads((source/'build.json').read_text());build.update(round=root.name,edit_date=datetime.date.today().isoformat(),source_round=source.name,purpose='edit of exact original raw captures; no new takes or rebuild',visual_review='pending',camera_plan_sha256=sha(plan));(root/'build.json').write_text(json.dumps(build,indent=2)+'\n')
def index():
 s='# '+root.name+' · live-context spotlights\n\nSame binary, fixture and exact raw captures as [round 4](../round-4/index.md). No new takes. [Build](build.json).\n\n| Clip | GIF bytes | MP4 bytes | Seconds | FPS | Evidence |\n|---|---:|---:|---:|---:|---|\n'
 for n in names:
  p=root/n/'measure.json'
  if p.exists():
   j=json.loads(p.read_text());s+=f'| [{n}](media/{n}.gif) | {j["gif"]["bytes"]:,} | {j["mp4"]["bytes"]:,} | {j["mp4"]["duration"]:.1f} | {j["mp4"]["fps"]:g} | [contact]({n}/contact.png), [measure]({n}/measure.json), [timeline]({n}/timeline.json), [scan]({n}/credential-scan.json) |\n'
 s+='\nWhole source strips are spotlighted over the same live frame at 30% brightness with a light blur. Cards occupy 90% of the width and at least 40% of terminal height. Short payoffs include neighbouring whole source strips at their own fit scales; their source rectangles and scales are recorded. No text is retyped or reflowed. Caption remains unzoomed; all camera moves and cuts are labelled.\n'
 (root/'index.md').write_text(s)
for n in names:
 out=root/n;out.mkdir(exist_ok=True)
 for folder in ['steps','marks']:shutil.copytree(source/n/folder,out/folder,dirs_exist_ok=True)
 for file in ['source-capture.json','terminal-grid.json','saved-report.md','mcp-progress.jsonl','job-queue-review.md']:
  if (source/n/file).exists():shutil.copy2(source/n/file,out/file)
 shutil.copy2(source/n/'timeline.json',out/'source-timeline.json')
 if not (out/'raw.mp4').exists():
  if not (source/n/'raw.mp4').exists():raise SystemExit(n+': exact raw capture required; do not substitute edited video')
  shutil.copy2(source/n/'raw.mp4',out/'raw.mp4')
 assert sha(out/'raw.mp4')==json.loads((out/'source-capture.json').read_text())['mp4']
 tape=(source/'media'/(n+'.tape')).read_text().replace('/'+source.name+'/', '/'+root.name+'/');tape+='\n# '+root.name+' edit: run edit-round.sh '+sys.argv[1]+' '+sys.argv[2]+' after capture; spotlight plan '+plan.name+'.\n';(media/(n+'.tape')).write_text(tape)
 stamp={'plan':plans[n],'camera':sha(base/'spotlight-camera.py'),'evidence':sha(base/'evidence.py'),'scan':sha(base/'scan.py'),'tape':sha(media/(n+'.tape'))}
 done=out/'edit-complete.json'
 if done.exists() and json.loads(done.read_text())==stamp and (out/'credential-scan.json').exists():
  scans=json.loads((out/'credential-scan.json').read_text())
  if all(sha(media/(n+ext))==digest for ext,digest in scans['sha256'].items()):print('resume: '+n,flush=True);continue
 print('edit: '+n,flush=True)
 for script in ['spotlight-camera.py','evidence.py','scan.py']:
  with (out/(script+'.log')).open('w') as log:subprocess.run(['/usr/bin/python3',str(base/script),n],env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
 subprocess.run(['/usr/bin/python3',str(base/'crop-check.py'),str(root),'--clip',n],env=env,check=True)
 j=json.loads((out/'measure.json').read_text());assert j['gif']['bytes']<8000000,n+' GIF exceeds target'
 done.write_text(json.dumps(stamp,indent=2)+'\n');index();print('completed: '+n,flush=True)
subprocess.run(['/usr/bin/python3',str(base/'verify-round.py'),str(root)],env=env,check=True)
subprocess.run(['/usr/bin/python3',str(base/'crop-check.py'),str(root)],env=env,check=True)
captions=(source/'captions.md').read_text().replace(source.name,root.name).replace('Camera punch-ins labelled zoom','Live-context spotlights labelled zoom')
captions=captions.replace('Blind queue-design votes, lowest-score elimination, champion plan and suggested follow-up.','Contrasting entries, longer blind scores, lowest-score elimination, then champion and suggested follow-up held at full card size. The repeated plan-reader shot is omitted.')
(root/'captions.md').write_text(captions);index();print('Complete: '+str(root/'index.md')+'; visual inspection required.',flush=True)
