#!/usr/bin/python3
"""Sequential VHS -> labelled edits -> GIF -> every-frame OCR -> evidence.
Never overwrites published media or an earlier round. Human visual review remains
mandatory: success is pipeline verification, not approval of the candidate UI.
"""
import datetime, hashlib, json, os, re, shutil, subprocess, sys
from pathlib import Path
if len(sys.argv)!=3 or not re.fullmatch(r'\d+(?:-dryrun)?',sys.argv[2]):
 raise SystemExit('Usage: record-all.sh <path-to-release-binary> <round-number> (e.g. 3-dryrun)')
binary=Path(sys.argv[1]).resolve(); round_id='round-'+sys.argv[2]
if not binary.is_file() or not os.access(binary,os.X_OK): raise SystemExit('Release binary is not executable')
for tool in ['vhs','ffmpeg','ffprobe','gifsicle','tesseract','ttyd']:
 if not shutil.which(tool): raise SystemExit('Missing required tool: '+tool)
import PIL, pyte
root=Path('docs/reports/recordings-evidence')/round_id; root.mkdir(parents=True,exist_ok=True)
media=root/'media'; media.mkdir(exist_ok=True)
# Resume only completed/hash-verified clips; do not overwrite a successful take.
base=Path('docs/media/v0.8.0'); names=['hero','guided-start','chain','themes','expert','first-run','failure','mcp']
env=os.environ.copy(); env.update(REC_BINARY=str(binary),REC_MEDIA_DIR=str(media.resolve()),REC_EVIDENCE_ROOT=str(root.resolve()),REC_TIMELINE='1',REC_CAPTION_HEIGHT='64',CARGO_BUILD_JOBS='8')
target=Path(env.get('CARGO_TARGET_DIR','/data/cache/targets/recordings'));env['CARGO_TARGET_DIR']=str(target); env['TMPDIR']=str(target);target.mkdir(parents=True,exist_ok=True)
fixture=target/'release/examples/mock_openrouter'
if not fixture.exists():
 with (root/'fixture-build.log').open('w') as log:
  subprocess.run(['cargo','build','--release','-p','squad-cli','--example','mock_openrouter'],env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
sha=lambda f:hashlib.sha256(Path(f).read_bytes()).hexdigest()
provenance={'recorded':datetime.date.today().isoformat(),'purpose':'pipeline dry run; not for review or publication' if 'dryrun' in round_id else 'candidate recording; requires visual inspection','source_commit':subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip(),'binary':str(binary),'binary_sha256':sha(binary),'fixture_sha256':sha(fixture),'camera_plan_sha256':sha(base/'camera-plan.json'),'round':round_id,'fixture':True,'live_calls':False,'visual_review':'pending'}
if (root/'build.json').exists():
 previous=json.loads((root/'build.json').read_text())
 if previous['binary_sha256']!=provenance['binary_sha256'] or previous['fixture_sha256']!=provenance['fixture_sha256']:
  raise SystemExit('Existing round belongs to a different build; use a new round number')
 provenance['visual_review']=previous.get('visual_review','pending')
(root/'build.json').write_text(json.dumps(provenance,indent=2)+'\n')
def index():
 s='# '+round_id+' · '+provenance['purpose']+'\n\nAll clips are offline fixtures, with an unzoomed permanent caption. Camera moves are labelled “zoom”; every removed wait is labelled TIME CUT with its measured duration. No playback speed changes. [Build](build.json).\n\n| Clip | GIF bytes | Seconds | Evidence |\n|---|---:|---:|---|\n'
 for n in names:
  f=root/n/'measure.json'
  if not f.exists():continue
  j=json.loads(f.read_text());s+=f'| [{n}](media/{n}.gif) | {j["gif"]["bytes"]:,} | {j["mp4"]["duration"]:.1f} | [contact]({n}/contact.png), [measure]({n}/measure.json), [edits]({n}/timeline.json), [scan]({n}/credential-scan.json) |\n'
 s+='\nPhone checks: full-size key PNGs and 420 px derivatives accompany each clip. Inspect those and every contact/strip before marking visual review complete. The old integration UI is deliberately retained in a dry run; see [known limitations](limitations.md).\n'
 (root/'index.md').write_text(s)
for n in names:
 d=root/n;d.mkdir(exist_ok=True);(d/'steps').mkdir(exist_ok=True);(d/'marks').mkdir(exist_ok=True);(d/'cuts').mkdir(exist_ok=True)
 scan=d/'credential-scan.json'
 if scan.exists():
  j=json.loads(scan.read_text())
  if all((media/(n+ext)).exists() and sha(media/(n+ext))==v for ext,v in j['sha256'].items()): print('resume: verified '+n,flush=True);continue
 tape=(base/'recipes'/(n+'.tape')).read_text().replace('{{MEDIA}}',str(media.resolve())).replace('{{EVIDENCE}}',str(root.resolve()))
 tape='\n'.join('Screenshot '+json.dumps(line.split(' ',1)[1]) if line.startswith('Screenshot ') else line for line in tape.splitlines())+'\n'
 (media/(n+'.tape')).write_text(tape)
 print('record: '+n,flush=True)
 with (d/'vhs.log').open('w') as log: subprocess.run(['vhs',str(media/(n+'.tape'))],env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
 for script in ['camera.py','evidence.py','scan.py']:
  with (d/(script+'.log')).open('w') as log:
   try: subprocess.run(['/usr/bin/python3',str(base/script),n],env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
   except subprocess.CalledProcessError:
    if script=='scan.py':
     for ext in ['.gif','.mp4']: (media/(n+ext)).unlink(missing_ok=True)
    raise
 j=json.loads((d/'measure.json').read_text())
 if j['gif']['bytes']>=10000000:raise SystemExit(n+' GIF exceeds the hard 10 MB limit')
 (d/'raw.mp4').unlink(missing_ok=True)
 index(); print('completed: '+n,flush=True)
(root/'captions.md').write_text('\n'.join(f'- **{n}:** Squad v0.8.0, offline fixture, {provenance["recorded"]}; {round_id}. Camera punch-ins labelled zoom; all wait cuts listed in {n}/timeline.json. Synthetic model aliases, answers, scores and failures; no real credentials or paid calls.' for n in names)+'\n')
index();print('Complete: '+str(root/'index.md')+'; inspect contacts and strips before committing.',flush=True)
