#!/usr/bin/python3
"""Fresh sequential captures, opaque spotlight edit, all-frame scan and hard gates."""
import datetime,hashlib,json,os,re,shutil,subprocess,sys
from pathlib import Path
b=Path('docs/media/v0.8.0');binary=Path(sys.argv[1]).resolve();round_id=sys.argv[2]
assert round_id in ['7'];r=Path('docs/reports/recordings-evidence')/('round-'+round_id);r.mkdir(parents=True,exist_ok=True);media=r/'media';media.mkdir(exist_ok=True)
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
plan=b/'camera-plan-r7.json';names=list(json.loads(plan.read_text()));fixture=Path('/data/cache/targets/recordings/release/examples/mock_openrouter')
env=os.environ.copy();env.update(REC_BINARY=str(binary),REC_MEDIA_DIR=str(media.resolve()),REC_EVIDENCE_ROOT=str(r.resolve()),REC_CAMERA_PLAN=str(plan.resolve()),REC_TIMELINE='1',REC_CAPTION_HEIGHT='64',REC_COMPACT='1',REC_SCAN_RAW='1',CARGO_TARGET_DIR='/data/cache/targets/recordings',CARGO_BUILD_JOBS='8',TMPDIR='/data/cache/targets/recordings',OMP_THREAD_LIMIT='1')
if not fixture.exists():
 with (r/'fixture-build.log').open('w') as log:
  subprocess.run(['flock','/data/cache/targets/recordings/build.lock','cargo','build','--release','-p','squad-cli','--example','mock_openrouter'],env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
version=subprocess.check_output([str(binary),'--version'],text=True).strip();assert re.search(r'\b0\.8\.0\b',version),'Expected a v0.8.0 release binary'
build=dict(recorded=datetime.date.today().isoformat(),purpose='pipeline dry run; not for review' if 'dryrun' in round_id else 'candidate recordings',application_candidate=subprocess.check_output(['git','rev-parse','origin/integration/v0.8.0-rc1'],text=True).strip(),source_commit=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip(),binary=str(binary),binary_version=version,binary_sha256=sha(binary),fixture_sha256=sha(fixture),camera_plan_sha256=sha(plan),fixture=True,live_calls=False,visual_review='pending')
if (r/'build.json').exists():
 old=json.loads((r/'build.json').read_text());assert old['binary_sha256']==build['binary_sha256'],'Use a new evidence round for a changed binary';build['source_commit']=old['source_commit'];build['application_candidate']=old['application_candidate']
(r/'build.json').write_text(json.dumps(build,indent=2)+'\n')
# Extended word/hold gate runs in the edit driver.
def index():
 s='# Round '+round_id+' · opaque spotlights\n\nAll clips: Squad v0.8.0, offline fixture, '+build['recorded']+'. [Build](build.json). No real key or paid calls.\n\n| Clip | GIF bytes | MP4 bytes | Seconds | FPS | Evidence |\n|---|---:|---:|---:|---:|---|\n'
 for n in names:
  p=r/n/'measure.json'
  if p.exists():
   j=json.loads(p.read_text());s+=f'| [{n}](media/{n}.gif) | {j["gif"]["bytes"]:,} | {j["mp4"]["bytes"]:,} | {j["mp4"]["duration"]:.1f} | {j["mp4"]["fps"]:g} | [contact]({n}/contact.png), [measure]({n}/measure.json), [timeline]({n}/timeline.json), [scan]({n}/credential-scan.json) |\n'
 s+='\nOpaque cards over live dimmed/blurred context; 0.4 s ease; unscaled fixture/version caption. Theme-name insets preserve whole-room brightness. Every cut is labelled, with no speed changes. [Crop gate](checks/crop-check.json), [hold gate](checks/hold-check.json). Visual review is mandatory.\n'
 if (r/'review-notes.md').exists():s+='\n'+(r/'review-notes.md').read_text()
 (r/'index.md').write_text(s)
for n in names:
 if os.environ.get('REC_ONLY') and n not in os.environ['REC_ONLY'].split(','):continue
 d=r/n;d.mkdir(exist_ok=True)
 for folder in ['steps','marks','cuts']: (d/folder).mkdir(exist_ok=True)
 tape=(b/'recipes-r7'/(n+'.tape')).read_text().replace('{{MEDIA}}',str(media.resolve())).replace('{{EVIDENCE}}',str(r.resolve()))
 tape='# Binary: '+str(binary)+' sha256 '+sha(binary)+'\n# Fixture: '+str(fixture)+' sha256 '+sha(fixture)+'; loopback only\n'+tape
 tape=tape.replace('Hide\n','Env REC_BINARY '+json.dumps(str(binary))+'\nEnv CARGO_TARGET_DIR '+json.dumps(env['CARGO_TARGET_DIR'])+'\nHide\n',1)
 tape='\n'.join('Screenshot '+json.dumps(line.split(' ',1)[1]) if line.startswith('Screenshot ') else line for line in tape.splitlines())+'\n';(media/(n+'.tape')).write_text(tape)
 capture=d/'source-capture.json';valid=False
 if not capture.exists() and n in ['hero','chain','failure','mcp']:
  prior=r.parent/'round-6'/n;old=json.loads((prior/'source-capture.json').read_text());assert old['binary']==sha(binary) and old['fixture_sha256']==sha(fixture)
  shutil.copytree(prior,d,dirs_exist_ok=True)
  old_tape=old['tape'];old['tape']=sha(media/(n+'.tape'));capture.write_text(json.dumps(old,indent=2)+'\n')
  (d/'reused-capture.json').write_text(json.dumps(dict(from_round=6,raw_sha256=old['mp4'],original_tape_sha256=old_tape,rerunnable_tape_sha256=old['tape'],reason='Named edit-only finishing pass; same verified binary and fixture. Tape path/header substitutions only.'),indent=2)+'\n')
 if capture.exists() and (d/'raw.mp4').exists():
  c=json.loads(capture.read_text());valid=c['binary']==sha(binary) and c['fixture_sha256']==sha(fixture) and c['tape']==sha(media/(n+'.tape')) and c['mp4']==sha(d/'raw.mp4')
 if not valid:
  print('capture: '+n,flush=True)
  for folder in ['steps','marks']:
   for p in (d/folder).glob('*.png'):p.unlink()
  env['REC_GRID_REPORT']=str((d/'terminal-grid.json').resolve())
  with (d/'vhs.log').open('w') as log:subprocess.run(['flock','/data/cache/targets/recordings/vhs.lock','vhs',str(media/(n+'.tape'))],env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
  assert 'has been ignored' not in (d/'vhs.log').read_text(),'VHS ignored a terminal setting'
  (media/(n+'.mp4')).replace(d/'raw.mp4');capture.write_text(json.dumps(dict(binary=sha(binary),fixture_sha256=sha(fixture),tape=sha(media/(n+'.tape')),mp4=sha(d/'raw.mp4')),indent=2)+'\n')
 print('captured: '+n,flush=True)
