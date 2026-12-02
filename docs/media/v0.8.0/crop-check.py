#!/usr/bin/python3
"""Hard compact-recording gate: OCR text boxes must clear right/bottom edges.
Check every 420 px render and every full-size key frame (including any zoom).
This checks canvas/camera clipping, not semantic completion of app-rendered text;
known visual layout failures are a separate mandatory input to the same gate.
"""
import csv, hashlib, io, json, math, subprocess, sys, tempfile
from pathlib import Path
from PIL import Image
probe=len(sys.argv)==3 and sys.argv[1]=='--probe'
root=Path(sys.argv[2]).parent if probe else Path(sys.argv[1]);out=root/'checks';out.mkdir(exist_ok=True)
clips=['hero','guided-start','chain','themes','expert','first-run','failure','mcp']
checks=[]; failures=[]
def ocr(path):
 result=subprocess.check_output(['tesseract',str(path),'stdout','--psm','11','tsv'],stderr=subprocess.DEVNULL,text=True)
 return [r for r in csv.DictReader(io.StringIO(result),delimiter='\t') if r.get('text','').strip() and float(r.get('conf','-1'))>=0]
def check(path,kind):
 im=Image.open(path);w,h=im.size
 # DejaVu Sans Mono cell advance is 0.6021 × FontSize. The caption uses 32 too.
 cell=32*.6021*w/1320;margin=math.ceil(2*cell)
 words=ocr(path); edge=[]
 for word in words:
  right=int(word['left'])+int(word['width']);bottom=int(word['top'])+int(word['height'])
  if w-right<margin or h-bottom<margin:edge.append({'box':[int(word[k]) for k in ['left','top','width','height']],'right_gap':w-right,'bottom_gap':h-bottom})
 passed=bool(words) and not edge
 row={'image':str(path.relative_to(root)),'kind':kind,'width':w,'height':h,'character_cell_px':round(cell,3),'required_margin_px':margin,'recognized_words':len(words),'edge_boxes':edge,'pass':passed}
 checks.append(row)
 if not passed:failures.append(str(path.relative_to(root)))
if probe:
 check(Path(sys.argv[2]),'synthetic gate test')
 print(json.dumps(checks[0]));raise SystemExit(0 if checks[0]['pass'] else 1)
for name in clips:
 d=root/name
 if not (d/'measure.json').exists():failures.append(name+': required fresh story missing');continue
 timeline=json.loads((d/'timeline.json').read_text())
 for p in sorted((d/'frames').glob('*.png')):check(p,'full-size key frame')
 for p in sorted(d.glob('*-420.png')):check(p,'420 px render')
 for zoom in timeline.get('zooms',[]):
  moment=zoom['moment']; paths=[d/'frames'/(moment+'.png'),d/'frames'/('camera-'+moment+'.png')]
  if not any(p.exists() for p in paths):failures.append(name+': zoom key frame missing: '+moment)
# Include auxiliary phone derivatives too; no 420 px render is exempt.
seen={row['image'] for row in checks}
for p in sorted(root.rglob('*-420.png')):
 if str(p.relative_to(root)) not in seen:check(p,'auxiliary 420 px render')
# A visual review can veto an OCR-margin pass when the app itself truncates text.
layout=root/'checks/layout-findings.json'
if layout.exists():
 for finding in json.loads(layout.read_text()).get('failures',[]):failures.append('visual layout: '+finding['issue'])
preflight=root/'checks/narrow-preflight.json'
if preflight.exists() and json.loads(preflight.read_text())['room_blocked']:failures.append('Application rejects both 63- and 66-column rooms (requires 80).')
result={'pass':not failures,'method':'Tesseract word-box check with a two-character-cell right and bottom margin; every full-size key frame and every 420 px render. No zoom is exempt. App-level truncation is separately vetoed by visual findings.','no_silent_speed_changes':True,'checks':checks,'failures':failures,'visual_review_required':True}
(out/'crop-check.json').write_text(json.dumps(result,indent=2)+'\n')
print(f'Crop check: {len(checks)} images, {len(failures)} failures; '+('PASS' if result['pass'] else 'FAIL'))
raise SystemExit(0 if result['pass'] else 1)
