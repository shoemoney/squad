#!/usr/bin/python3
"""Fresh sequential captures, opaque spotlight edit, all-frame scan and hard gates."""
import datetime,hashlib,json,os,re,shutil,subprocess,sys
from pathlib import Path
b=Path('docs/media/v0.8.0');binary=Path(sys.argv[1]).resolve();round_id=sys.argv[2]
assert round_id in ['5','5-dryrun'];r=Path('docs/reports/recordings-evidence')/('round-'+round_id);r.mkdir(parents=True,exist_ok=True);media=r/'media';media.mkdir(exist_ok=True)
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
plan=b/'camera-plan-r5.json';names=list(json.loads(plan.read_text()));fixture=Path('/data/cache/targets/recordings/release/examples/mock_openrouter')
env=os.environ.copy();env.update(REC_BINARY=str(binary),REC_MEDIA_DIR=str(media.resolve()),REC_EVIDENCE_ROOT=str(r.resolve()),REC_CAMERA_PLAN=str(plan.resolve()),REC_TIMELINE='1',REC_CAPTION_HEIGHT='64',REC_COMPACT='1',REC_SCAN_RAW='1',CARGO_TARGET_DIR='/data/cache/targets/recordings',CARGO_BUILD_JOBS='8',TMPDIR='/data/cache/targets/recordings',OMP_THREAD_LIMIT='1')
if not fixture.exists():
 with (r/'fixture-build.log').open('w') as log:
  subprocess.run(['flock','/data/cache/targets/recordings/build.lock','cargo','build','--release','-p','squad-cli','--example','mock_openrouter'],env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
version=subprocess.check_output([str(binary),'--version'],text=True).strip();assert re.search(r'\b0\.8\.0\b',version),'Expected a v0.8.0 release binary'
build=dict(recorded=datetime.date.today().isoformat(),purpose='pipeline dry run; not for review' if 'dryrun' in round_id else 'candidate recordings',application_candidate=subprocess.check_output(['git','rev-parse','origin/integration/v0.8.0-rc1'],text=True).strip(),source_commit=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip(),binary=str(binary),binary_version=version,binary_sha256=sha(binary),fixture_sha256=sha(fixture),camera_plan_sha256=sha(plan),fixture=True,live_calls=False,visual_review='pending')
if (r/'build.json').exists():
 old=json.loads((r/'build.json').read_text());assert old['binary_sha256']==build['binary_sha256'],'Use a new evidence round for a changed binary';build['source_commit']=old['source_commit'];build['application_candidate']=old['application_candidate']
(r/'build.json').write_text(json.dumps(build,indent=2)+'\n')
subprocess.run([sys.executable,str(b/'test-hold-gate.py'),str(r)],check=True)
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
 tape=(b/'recipes-r5'/(n+'.tape')).read_text().replace('{{MEDIA}}',str(media.resolve())).replace('{{EVIDENCE}}',str(r.resolve()))
 tape='# Binary: '+str(binary)+' sha256 '+sha(binary)+'\n# Fixture: '+str(fixture)+' sha256 '+sha(fixture)+'; loopback only\n'+tape
 tape=tape.replace('Hide\n','Env REC_BINARY '+json.dumps(str(binary))+'\nEnv CARGO_TARGET_DIR '+json.dumps(env['CARGO_TARGET_DIR'])+'\nHide\n',1)
 tape='\n'.join('Screenshot '+json.dumps(line.split(' ',1)[1]) if line.startswith('Screenshot ') else line for line in tape.splitlines())+'\n';(media/(n+'.tape')).write_text(tape)
 capture=d/'source-capture.json';valid=False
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
 if os.environ.get('REC_CAPTURE_ONLY'): print('captured: '+n,flush=True);continue
 stamp=dict(capture=json.loads(capture.read_text()),plan=json.loads(plan.read_text())[n],scripts={s:sha(b/s) for s in ['match-capture.py','spotlight-camera-r5.py','evidence.py','scan.py']})
 done=d/'edit-complete.json'
 if done.exists() and json.loads(done.read_text())==stamp:
  scan=json.loads((d/'credential-scan.json').read_text())
  if all(sha(media/(n+e))==h for e,h in scan['sha256'].items()):print('resume: '+n,flush=True);continue
 rendered=d/'render-complete.json'
 render_ok=False
 if rendered.exists() and json.loads(rendered.read_text())==stamp and (d/'credential-scan.json').exists():
  scan=json.loads((d/'credential-scan.json').read_text());render_ok=all(sha(media/(n+e))==h for e,h in scan['sha256'].items())
 if not render_ok:
  for script in ['match-capture.py','spotlight-camera-r5.py','evidence.py','scan.py']:
   print(script+': '+n,flush=True)
   with (d/(script+'.log')).open('w') as log:subprocess.run(['/usr/bin/python3',str(b/script),n],env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
  rendered.write_text(json.dumps(stamp,indent=2)+'\n')
 subprocess.run(['/usr/bin/python3',str(b/'crop-check.py'),str(r),'--clip',n],check=True)
 subprocess.run(['/usr/bin/python3',str(b/'hold-check.py'),str(r),'--clip',n],check=True)
 measured=json.loads((d/'measure.json').read_text());assert measured['gif']['bytes']<8000000
 if n=='expert':assert measured['mp4']['duration']<=12,'Expert clip exceeds 12 seconds'
 done.write_text(json.dumps(stamp,indent=2)+'\n');index();print('completed: '+n,flush=True)
index()
if os.environ.get('REC_CAPTURE_ONLY'):print('All requested fresh raw captures retained.',flush=True);raise SystemExit(0)
if not os.environ.get('REC_ONLY') and all((r/n/'edit-complete.json').exists() for n in names):
 for script in ['verify-round.py','crop-check.py','hold-check.py']:subprocess.run(['/usr/bin/python3',str(b/script),str(r)],check=True)
 stories={'hero':'Two competing crash-safe queue plans, blind peer scores, elimination, champion and Now what?', 'guided-start':'Build a plan, tournament, question and participants, ending on the complete winning plan.', 'chain':'From a completed contest: Attack finds a stale-worker double commit; Patch fences it; the saved PRD opens on its title, Overview and Definition of done.', 'themes':'Mocha, Everforest Dark and Gruvbox Light over a room receiving answers; keep the light theme. Intervening palette navigation is removed with labelled cuts.', 'expert':'From a completed contest: Ctrl+G exposes the shortcut strip, b runs an attack, and Ctrl+G restores guided mode.', 'first-run':'Fresh setup, free-scan consent and working-model picker, then two contrasting replies to one @all question. Fresh profile has zero proven models; historical proven-first ordering is not demonstrated.', 'failure':'A synthetic rejected key, visible masked replacement paste, free scan and repaired working roster.', 'mcp':'A shell client calls squad_negative_nancy over MCP stdio with rounds=2, receives progress and two findings, then reads an excerpt of the saved report. Only three progress notifications are displayed; all are retained in JSONL.'}
 (r/'captions.md').write_text('\n\n'.join(f'- **{n}:** '+stories[n]+' Squad v0.8.0; offline fixture; recorded '+build['recorded']+'. Synthetic responses and votes, no real credentials or paid calls. Caption bar labels fixture, camera moves and every cut.' for n in names)+'\n')
 print('Complete: '+str(r/'index.md')+'; inspect all evidence before publishing.',flush=True)
