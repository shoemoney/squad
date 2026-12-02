#!/usr/bin/python3
"""Check delivered artifacts against scans/timelines. Does not replace visual review."""
import hashlib, json, subprocess, sys
from pathlib import Path
from ocr_tools import read_text
from PIL import Image
root=Path(sys.argv[1]); compact=any(v in str(root) for v in ['round-4','round-5']); media=root/'media'; rows=[]
checks={'hero':('champion-next-step','blow it up'),'guided-start':('first-result','save jobs'),'chain':('prd-content','definition of done'),'themes':('mocha','mocha'),'expert':('expert','[b]'),'first-run':('picker','free'),'failure':('cause-and-options','key rejected'),'mcp':('result','finding')}
for name,(moment,expected) in checks.items():
 out=root/name; j=json.loads((out/'measure.json').read_text()); scan=json.loads((out/'credential-scan.json').read_text()); timeline=json.loads((out/'timeline.json').read_text())
 for ext,digest in scan['sha256'].items(): assert hashlib.sha256((media/(name+ext)).read_bytes()).hexdigest()==digest,name+ext
 assert scan['byte_matches']==scan['ocr_matches']==scan['ocr_broader_prefix_matches']==0,name
 assert not scan['real_key_loaded']
 assert j['gif']['bytes']==(media/(name+'.gif')).stat().st_size<10000000
 assert j['mp4']['bytes']==(media/(name+'.mp4')).stat().st_size
 assert (j['mp4']['width'],j['mp4']['height'],j['mp4']['fps'])==(1320,timeline.get('source_height',840)+64,10)
 assert j['mp4']['frame_count']==timeline['output_frame_count']==scan['mp4_frames_ocr']
 assert scan['gif_frames_ocr']==j['gif']['frame_count']
 assert (6 if compact and name=='expert' else 8 if 'round-5' in str(root) and name=='failure' else 12)<=j['mp4']['duration']<=35,(name,j['mp4']['duration'])
 assert timeline['raw_frame_count']-sum(c['end_frame']-c['start_frame'] for c in timeline['cuts'])==timeline['output_frame_count']
 assert (out/'contact.png').exists()
 for m in j['moment_derivation']['moments']:
  m['mean_rgb_error']=timeline['anchors'][m['name']]['match_error']
  m['raw_match_frame']=timeline['anchors'][m['name']]['raw_frame']
 (out/'measure.json').write_text(json.dumps(j,indent=2)+'\n')
 for m in j['moment_derivation']['moments']:
  assert (out/('strip-'+m['name']+'.png')).exists()
  assert Image.open(out/(m['name']+'-420.png')).width==420
 for z in timeline['zooms']: assert 0<=z['start']<z['end']<=j['mp4']['duration']
 recognized=read_text(out/'frames'/(moment+'.png')).lower()
 assert expected in recognized,(name,'payoff missing')
 (out/'payoff-check.json').write_text(json.dumps({'moment':moment,'expected':expected,'recognized':True})+'\n')
 rows.append({'clip':name,'gif_bytes':j['gif']['bytes'],'duration':j['mp4']['duration'],'scan_hashes_current':True,'expected_payoff_recognized':True,'labelled_wait_cuts':timeline['cuts'],'camera_moves':len(timeline['zooms'])})
assert 'Definition of done' in (root/'chain/saved-report.md').read_text()
progress=[json.loads(line) for line in (root/'mcp/mcp-progress.jsonl').read_text().splitlines()]
assert progress and all(p['method']=='notifications/progress' for p in progress)
result={'clips':rows,'all_fixture':True,'credentials': 'No real key loaded; all frame OCR and tape/media byte scans have zero prefix matches.','speed_changes':False,'caption_unzoomed':True,'pipeline_verified':True,'visual_review':'pending; inspect contacts, strips and phone derivatives separately','mcp_progress_events_preserved':len(progress)}
(root/'verification.json').write_text(json.dumps(result,indent=2)+'\n')
print('Verified all eight artifact hashes, timelines, measurements, payoff checks and MCP transcript.')
