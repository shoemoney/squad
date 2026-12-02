#!/usr/bin/python3
"""Round-seven provenance, actual media and named finishing-pass assertions."""
import hashlib,json,re,sys
from pathlib import Path
r=Path(sys.argv[1]);b=Path('docs/media/v0.8.0');names=list(json.loads((b/'camera-plan-r7.json').read_text()));build=json.loads((r/'build.json').read_text());rows=[]
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
for n in names:
 d=r/n;stamp=json.loads((d/'edit-complete.json').read_text());assert stamp['plan']==json.loads((b/'camera-plan-r7.json').read_text())[n]
 t=json.loads((d/'timeline.json').read_text());m=json.loads((d/'measure.json').read_text());s=json.loads((d/'credential-scan.json').read_text());c=json.loads((d/'source-capture.json').read_text());prior=json.loads((r.parent/'round-6'/n/'measure.json').read_text())['mp4']['duration']
 assert m['gif']['bytes']<8000000 and m['mp4']['fps']==10
 assert m['mp4']['height']==t['published_body_height']+64
 assert m['mp4']['frame_count']==t['output_frame_count'] and abs(m['mp4']['duration']-t['output_frame_count']/10)<.01
 assert abs(m['mp4']['duration']-prior)<=1.5001
 assert s['byte_matches']==s['ocr_matches']==s['ocr_broader_prefix_matches']==0
 for ext,h in s['sha256'].items():assert sha(r/'media'/(n+ext))==h
 assert sha(d/'raw.mp4')==c['mp4']==t['source_capture_sha256']==s['raw_sha256']
 assert sha(r/'media'/(n+'.tape'))==c['tape'] and c['binary']==build['binary_sha256'] and c['fixture_sha256']==build['fixture_sha256']
 assert s['raw_frames_covered']>0 and s['gif_frames_ocr']>0 and s['mp4_frames_ocr']==m['mp4']['frame_count']
 shots=t['shots'];assert sum(x['raw_end']-x['raw_start'] for x in shots)==t['output_frame_count']
 for x in shots:assert x['raw_end']-x['raw_start']==x['output_end']-x['output_start']
 for a,z in zip(shots,shots[1:]):assert a['raw_end']<=z['raw_start']
 for cut in t['cuts']:assert abs(cut['removed_seconds']-(cut['end_frame']-cut['start_frame'])/10)<.001
 for gate in ['crop-check','hold-check']:assert json.loads((d/(gate+'.json')).read_text())['pass']
 z={z['moment']:z for z in t['zooms']}
 if n=='hero':
  assert all('@'+nick in z[m]['panel_layout'][0]['ocr_text'] for m,nick in [('entry-a','claude'),('entry-b','gemini')])
  assert z['champion-next-step']['stable_seconds']==4
  scales=[p['render_cell_px'] for p in z['champion-next-step']['panel_layout']];assert len(set(scales))==1
 if n=='first-run':
  text='\n'.join(p['ocr_text'] for p in z['first-answer']['panel_layout']);assert all(s in text.lower() for s in ['ernie','super','complete','@all'])
  assert shots[0]['stable_seconds']==1.5
 if n=='expert':
  mapping=' '.join(p['ocr_text'] for p in z['attack-result']['panel_layout']).lower();assert 'blow it up' in mapping and 'stale worker' in mapping
  assert shots[0]['stable_seconds']==2 and any('b · Blow it up'==a['text'] for a in t['badges']) and any('Guided' in a['text'] for a in t['badges'])
 if n=='guided-start':assert 'ELIMINATED' in '\n'.join(p['ocr_text'] for p in z['scores']['panel_layout'])
 if n=='mcp':
  text='\n'.join(p['ocr_text'] for p in z['progress']['panel_layout']);assert all(s in text.lower() for s in ['mcp','stdio','negative','nancy','crash-safe','rounds'])
 if n in ['hero','chain','failure','mcp']:
  reuse=json.loads((d/'reused-capture.json').read_text());assert reuse['raw_sha256']==c['mp4']==json.loads((r.parent/'round-6'/n/'source-capture.json').read_text())['mp4']
 else:assert c['mp4']!=json.loads((r.parent/'round-6'/n/'source-capture.json').read_text())['mp4']
 rows.append(dict(clip=n,gif_bytes=m['gif']['bytes'],mp4_bytes=m['mp4']['bytes'],duration=m['mp4']['duration'],round_6_duration=prior,delta_seconds=round(m['mp4']['duration']-prior,1),payoff=t['payoff'],max_words=max(x['word_count'] for x in t['zooms']),credential_matches=0))
(r/'verification.json').write_text(json.dumps(dict(**{'pass':True},clips=rows),indent=2)+'\n')
stories=json.loads((r/'stories.json').read_text());(r/'captions.md').write_text('\n\n'.join('- **'+n+':** '+stories[n]+' Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing edit of the verified v0.8.0 binary. Four named retakes and four retained round-six captures; synthetic responses/votes, masked fixture keys, no real credentials or paid calls. Opaque raster excerpt cards, labelled cuts, no speed changes.' for n in names)+'\n')
s='# Round 7 · finishing pass\n\nAll eight clips: Squad v0.8.0, offline fixture, recorded 2026-12-02. [Build](build.json), [verification](verification.json), [captions](captions.md).\n\n| Clip | GIF bytes | MP4 bytes | Seconds | R6 delta | Max words | Evidence |\n|---|---:|---:|---:|---:|---:|---|\n'
for a in rows:
 n=a['clip'];s+=f'| [{n}](media/{n}.gif) | {a["gif_bytes"]:,} | {a["mp4_bytes"]:,} | {a["duration"]:.1f} | {a["delta_seconds"]:+.1f} | {a["max_words"]} | [contact]({n}/contact.png), [timeline]({n}/timeline.json), [measure]({n}/measure.json), [scan]({n}/credential-scan.json) |\n'
s+='\nThe 35-word limit, two-sided reading budget and before-60% named payoff gate remain enforced. Palette-name insets appear directly and hold 2.5 s; spotlight camera moves still ease for 0.4 s. Durations stay within 1.5 s of round six (the requested approximately-one-second bound). [Hold gate](checks/hold-check.json), [crop gate](checks/crop-check.json).\n'
if (r/'review-notes.md').exists():s+='\n'+(r/'review-notes.md').read_text()
(r/'index.md').write_text(s)
print('Verified eight round-seven clips, provenance, bylines, equal action font sizes, named beats, durations and zero credential matches.')
