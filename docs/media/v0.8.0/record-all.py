#!/usr/bin/python3
"""Sequential VHS -> labelled edits -> GIF -> every-frame OCR -> evidence.
Never overwrites published media or an earlier round. Human visual review remains
mandatory: success is pipeline verification, not approval of the candidate UI.
"""
import datetime, hashlib, json, os, re, shutil, subprocess, sys
from pathlib import Path
from ocr_tools import read_text
if len(sys.argv)!=3 or not re.fullmatch(r'\d+(?:-dryrun)?',sys.argv[2]):
 raise SystemExit('Usage: record-all.sh <path-to-release-binary> <round-number> (e.g. 3-dryrun)')
binary=Path(sys.argv[1]).resolve(); round_id='round-'+sys.argv[2]
if not binary.is_file() or not os.access(binary,os.X_OK): raise SystemExit('Release binary is not executable')
version=subprocess.check_output([str(binary),'--version'],text=True).strip()
if not re.search(r'\b0\.8\.0\b',version): raise SystemExit('Expected Squad v0.8.0, got '+version)
for tool in ['vhs','ffmpeg','ffprobe','gifsicle','tesseract','ttyd']:
 if not shutil.which(tool): raise SystemExit('Missing required tool: '+tool)
import PIL, pyte
root=Path('docs/reports/recordings-evidence')/round_id; root.mkdir(parents=True,exist_ok=True)
media=root/'media'; media.mkdir(exist_ok=True)
# Resume only completed/hash-verified clips; do not overwrite a successful take.
base=Path('docs/media/v0.8.0'); compact=int(sys.argv[2].split('-')[0])>=4; recipe_dir=base/('recipes-r4' if compact else 'recipes'); camera_plan=base/('camera-plan-r4.json' if compact else 'camera-plan.json'); names=['hero','guided-start','chain','themes','expert','first-run','failure','mcp']
env=os.environ.copy(); env.update(REC_CAMERA_PLAN=str(camera_plan.resolve()),REC_COMPACT='1' if compact else '0',REC_BINARY=str(binary),REC_MEDIA_DIR=str(media.resolve()),REC_EVIDENCE_ROOT=str(root.resolve()),REC_TIMELINE='1',REC_CAPTION_HEIGHT='64',CARGO_BUILD_JOBS='8')
target=Path(env.get('CARGO_TARGET_DIR','/data/cache/targets/recordings'));env['CARGO_TARGET_DIR']=str(target); env['TMPDIR']=str(target);target.mkdir(parents=True,exist_ok=True)
fixture=target/'release/examples/mock_openrouter'
if not fixture.exists():
 with (root/'fixture-build.log').open('w') as log:
  subprocess.run(['cargo','build','--release','-p','squad-cli','--example','mock_openrouter'],env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
sha=lambda f:hashlib.sha256(Path(f).read_bytes()).hexdigest()
provenance={'recorded':datetime.date.today().isoformat(),'purpose':'pipeline dry run; not for review or publication' if 'dryrun' in round_id else 'candidate recording; requires visual inspection','source_commit':subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip(),'binary':str(binary),'binary_version':version,'binary_sha256':sha(binary),'fixture_sha256':sha(fixture),'camera_plan_sha256':sha(camera_plan),'round':round_id,'fixture':True,'live_calls':False,'visual_review':'pending'}
if (root/'build.json').exists():
 previous=json.loads((root/'build.json').read_text())
 if previous['binary_sha256']!=provenance['binary_sha256']:
  raise SystemExit('Existing round belongs to a different application build')
 if previous['fixture_sha256']!=provenance['fixture_sha256'] and 'dryrun' not in round_id:
  raise SystemExit('Published candidate round requires an immutable fixture build')
 # A resume may follow documentation-only commits; retain the build's source pin.
 provenance['source_commit']=previous['source_commit']
 provenance['fixture_versions']=sorted(set(previous.get('fixture_versions',[previous['fixture_sha256']])+[provenance['fixture_sha256']]))
 provenance['visual_review']=previous.get('visual_review','pending')
(root/'build.json').write_text(json.dumps(provenance,indent=2)+'\n')
if not (root/'limitations.md').exists(): (root/'limitations.md').write_text('# Visual assessment pending\n\nInspect all contacts, strips and 420 px payoff derivatives. Record visible product issues and unexercised cases here before approving this round. Pipeline completion alone does not establish product polish.\n')
def index():
 s='# '+round_id+' · '+provenance['purpose']+'\n\nAll clips are offline fixtures, with an unzoomed permanent caption. Camera moves are labelled “zoom”; every removed wait is labelled TIME CUT with its measured duration. No playback speed changes. [Build](build.json).\n\n| Clip | GIF bytes | MP4 bytes | Dimensions | GIF / MP4 seconds | GIF / MP4 frames | MP4 fps | Evidence |\n|---|---:|---:|---|---:|---:|---:|---|\n'
 for n in names:
  f=root/n/'measure.json'
  if not f.exists():continue
  j=json.loads(f.read_text());s+=f'| [{n}](media/{n}.gif) | {j["gif"]["bytes"]:,} | {j["mp4"]["bytes"]:,} | {j["mp4"]["width"]} × {j["mp4"]["height"]} | {j["gif"]["duration"]:.2f} / {j["mp4"]["duration"]:.2f} | {j["gif"]["frame_count"]} / {j["mp4"]["frame_count"]} | {j["mp4"]["fps"]:g} | [contact]({n}/contact.png), [measure]({n}/measure.json), [edits]({n}/timeline.json), [scan]({n}/credential-scan.json) |\n'
 s+='\nPhone checks: full-size key PNGs and 420 px derivatives accompany each clip. Inspect those and every contact/strip before marking visual review complete. See [known limitations](limitations.md) for the observed build behavior and unexercised cases.\n'
 for file,label in [('captions.md','Captions'),('preparation.md','Reviewer finding response'),('product-bugs.md','Retained product issues'),('verification.json','Artifact verification'),('visual-review.md','Visual inspection record')]:
  if (root/file).exists(): s+='\n['+label+']('+file+').\n'
 if (root/'mcp/mcp-progress.jsonl').exists(): s+='\nMCP: [all progress events](mcp/mcp-progress.jsonl), [actual saved report](mcp/job-queue-review.md).\n'
 if (root/'chain/saved-report.md').exists(): s+='\nChain: [actual saved PRD](chain/saved-report.md).\n'
 (root/'index.md').write_text(s)
all_names=list(names)
# Emit all prepared tapes even when a candidate minimum blocks their stories.
if compact:
 for clip in names:
  resolved=(recipe_dir/(clip+'.tape')).read_text().replace('{{MEDIA}}',str(media.resolve())).replace('{{EVIDENCE}}',str(root.resolve()))
  resolved='# Binary: '+str(binary)+' sha256 '+sha(binary)+'\n# Fixture: '+str(fixture.resolve())+'\n'+resolved
  resolved=resolved.replace('Hide\n','Env REC_BINARY '+json.dumps(str(binary))+'\nEnv CARGO_TARGET_DIR '+json.dumps(str(target.resolve()))+'\nHide\n',1)
  resolved='\n'.join('Screenshot '+json.dumps(line.split(' ',1)[1]) if line.startswith('Screenshot ') else line for line in resolved.splitlines())+'\n'
  (media/(clip+'.tape')).write_text(resolved)
for n in names:
 if os.environ.get('REC_CAPTURE_ONLY') and os.environ.get('REC_ONLY') and n not in os.environ['REC_ONLY'].split(','): continue
 d=root/n;d.mkdir(exist_ok=True);(d/'steps').mkdir(exist_ok=True);(d/'marks').mkdir(exist_ok=True);(d/'cuts').mkdir(exist_ok=True)
 scan=d/'credential-scan.json'
 capture=d/'capture-only.json'
 if os.environ.get('REC_CAPTURE_ONLY') and capture.exists() and (media/(n+'.mp4')).exists():
  old=json.loads(capture.read_text())
  if old['binary']==sha(binary) and old['tape']==sha(media/(n+'.tape')) and old['mp4']==sha(media/(n+'.mp4')):
   print('resume capture: '+n,flush=True);continue
 if scan.exists():
  j=json.loads(scan.read_text())
  duration_ok=(d/'measure.json').exists() and (6 if compact and n=='expert' else 12)<=json.loads((d/'measure.json').read_text())['mp4']['duration']<=35
  plan=json.loads(camera_plan.read_text())[n]
  old_timeline=json.loads((d/'timeline.json').read_text())
  keys=['moment','box','seconds','pan_to','delay']
  camera_ok=[{k:z[k] for k in keys if k in z} for z in old_timeline['zooms']]==plan.get('zooms',[])
  badge_keys=['moment','text','seconds','match']
  badge_ok=[{k:b[k] for k in badge_keys if k in b} for b in old_timeline['badges']]==plan.get('badges',[])
  payoff_ok=(d/'payoff-check.json').exists() and json.loads((d/'payoff-check.json').read_text()).get('recognized') is True
  extras=payoff_ok and badge_ok and camera_ok and duration_ok and (n!='chain' or (d/'saved-report.md').exists()) and (n!='mcp' or (d/'mcp-progress.jsonl').exists())
  if extras and all((media/(n+ext)).exists() and sha(media/(n+ext))==v for ext,v in j['sha256'].items()): print('resume: verified '+n,flush=True);continue
 tape=(recipe_dir/(n+'.tape')).read_text().replace('{{MEDIA}}',str(media.resolve())).replace('{{EVIDENCE}}',str(root.resolve()))
 tape='# Binary: '+str(binary)+' sha256 '+sha(binary)+'\n# Fixture: '+str(fixture.resolve())+'\n'+tape
 tape=tape.replace('Hide\n','Env REC_BINARY '+json.dumps(str(binary))+'\nEnv CARGO_TARGET_DIR '+json.dumps(str(target.resolve()))+'\nHide\n',1)
 tape='\n'.join('Screenshot '+json.dumps(line.split(' ',1)[1]) if line.startswith('Screenshot ') else line for line in tape.splitlines())+'\n'
 (media/(n+'.tape')).write_text(tape)
 (d/'payoff-check.json').unlink(missing_ok=True)
 print('record: '+n,flush=True)
 env['REC_GRID_REPORT']=str((d/'terminal-grid.json').resolve())
 reuse=False; reuse_raw=False
 if (d/'raw.mp4').exists() and (d/'source-capture.json').exists():
  captured=json.loads((d/'source-capture.json').read_text())
  reuse_raw=captured['binary']==sha(binary) and captured['tape']==sha(media/(n+'.tape')) and captured['mp4']==sha(d/'raw.mp4')
  reuse=reuse_raw
 if 'dryrun' in round_id and capture.exists() and (media/(n+'.mp4')).exists():
  captured=json.loads(capture.read_text())
  reuse=reuse or (captured['binary']==sha(binary) and captured['tape']==sha(media/(n+'.tape')) and captured['mp4']==sha(media/(n+'.mp4')))
 if not reuse:
  for folder in ['steps','marks']:
   for stale in (d/folder).glob('*.png'): stale.unlink()
  with (d/'vhs.log').open('w') as log: subprocess.run(['vhs',str(media/(n+'.tape'))],env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
  captured={'binary':sha(binary),'fixture_sha256':sha(fixture),'tape':sha(media/(n+'.tape')),'mp4':sha(media/(n+'.mp4'))}
  (d/'source-capture.json').write_text(json.dumps(captured,indent=2)+'\n')
 else: print('reuse exact raw rehearsal: '+n,flush=True)
 if os.environ.get('REC_CAPTURE_ONLY'):
  capture.write_text(json.dumps(captured)+'\n');print('captured: '+n,flush=True);continue
 if 'has been ignored' in (d/'vhs.log').read_text(): raise SystemExit('VHS ignored a terminal setting; inspect directive ordering')
 if n=='chain' and not (d/'saved-report.md').exists(): raise SystemExit('Chain did not preserve its actual saved PRD; inspect VHS log')
 if n=='mcp' and not (d/'mcp-progress.jsonl').exists(): raise SystemExit('MCP progress transcript missing')
 for script in [('window-camera.py' if compact else 'camera.py'),'evidence.py','scan.py']:
  with (d/(script+'.log')).open('w') as log:
   step_env=env.copy()
   if reuse_raw and script in ['window-camera.py','camera.py']: step_env['REC_REPROCESS']='1'
   try: subprocess.run(['/usr/bin/python3',str(base/script),n],env=step_env,stdout=log,stderr=subprocess.STDOUT,check=True)
   except subprocess.CalledProcessError:
    if script=='scan.py':
     for ext in ['.gif','.mp4']: (media/(n+ext)).unlink(missing_ok=True)
    raise
 checks={'hero':('champion-next-step','blow it up'),'guided-start':('first-result','save jobs'),'chain':('prd-content','definition of done'),'themes':('mocha','mocha'),'expert':('expert','[b]'),'first-run':('picker','free'),'failure':('cause-and-options','key rejected'),'mcp':('result','finding')}
 moment,expected=checks[n]
 recognized=read_text(d/'frames'/(moment+'.png')).lower()
 if expected not in recognized: raise SystemExit(n+': expected payoff not recognized; inspect the actual take')
 (d/'payoff-check.json').write_text(json.dumps({'moment':moment,'expected':expected,'recognized':True})+'\n')
 j=json.loads((d/'measure.json').read_text())
 timeline=json.loads((d/'timeline.json').read_text())
 if j['mp4']['frame_count']!=timeline['output_frame_count']: raise SystemExit(n+': encoded frame count differs from edit timeline')
 if j['gif']['bytes']>=10000000:raise SystemExit(n+' GIF exceeds the hard 10 MB limit')
 if not compact: (d/'raw.mp4').unlink(missing_ok=True)
 index(); print('completed: '+n,flush=True)
if os.environ.get('REC_CAPTURE_ONLY'):raise SystemExit('Raw capture rehearsal complete; postproduction and verification still required.')
stories={'hero':'Blind queue-design votes, lowest-score elimination, champion plan and suggested follow-up.', 'guided-start':'Build a plan, typed question, participant choice and completed judged result.', 'chain':'Attack finding, fenced/bounded patch, Nancy critique and saved PRD title/Definition of done.', 'themes':'Five deliberate theme previews over a completed contest; actual room before/after the picker.', 'expert':'Same completed contest in guided and expert layouts, with two-second Ctrl+G badges.', 'first-run':'No key, three-step wizard, four-second free picker and two-second final room.', 'failure':'Named key rejection, visible masked replacement paste and answered free roster.', 'mcp':'MCP stdio contest with rounds, selected actual progress events, concrete findings and saved-report excerpt.'}
if compact: stories.update({'chain':'Attack finds a stale-worker risk, Patch fences it, then a saved PRD; Nancy is omitted.','themes':'Three contrasting palettes, including light, over arriving answers; keep the last palette.','expert':'Guided controls, Ctrl+G, an invoked attack and actual result, then guided controls.','first-run':'Free consent, picker and first short question ending on its answer.','mcp':'Requested rounds, selected actual progress events with a labelled wait cut, findings and a narrow saved-report excerpt held five seconds.'})
(root/'captions.md').write_text('\n'.join(f'- **{n}:** {stories[n]} Squad v0.8.0, offline fixture, {provenance["recorded"]}; {round_id}. Camera punch-ins labelled zoom; all wait cuts listed in {n}/timeline.json. Synthetic model aliases, answers, scores and failures; no real credentials or paid calls.' for n in names)+'\n')
if len(names)==8: subprocess.run(['/usr/bin/python3',str(base/'verify-round.py'),str(root)],check=True)
else: (root/'verification.json').write_text(json.dumps({'pipeline_verified':False,'reason':'Candidate rejects 63 and 66 columns; six required stories cannot run.','recorded':names,'blocked':[n for n in all_names if n not in names]},indent=2)+'\n')
index()
gate=subprocess.run(['/usr/bin/python3',str(base/('crop-check.py' if compact else 'fix-evidence.py')),str(root)])
if gate.returncode: raise SystemExit('Recording acceptance failed; see '+str(root/'checks/crop-check.json')+' and '+str(root/'index.md'))
index();print('Complete: '+str(root/'index.md')+'; inspect contacts and strips before committing.',flush=True)
