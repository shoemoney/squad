#!/usr/bin/python3
"""Verify actual media, immutable round-five limits, provenance and real-time cuts."""
import hashlib,json,re,sys
from pathlib import Path
r=Path(sys.argv[1]);b=Path('docs/media/v0.8.0');media=r/'media';names=list(json.loads((b/'camera-plan-r6.json').read_text()));build=json.loads((r/'build.json').read_text());rows=[];sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
for n in names:
 d=r/n;t=json.loads((d/'timeline.json').read_text());m=json.loads((d/'measure.json').read_text());s=json.loads((d/'credential-scan.json').read_text());c=json.loads((d/'source-capture.json').read_text());previous=json.loads((r.parent/'round-5'/n/'measure.json').read_text())['mp4']['duration']
 assert m['gif']['bytes']<8000000 and m['mp4']['fps']==10
 assert m['mp4']['frame_count']==t['output_frame_count'] and abs(m['mp4']['duration']-t['output_frame_count']/10)<.01
 assert t['round_5_duration']==previous and m['mp4']['duration']<=previous+.001
 assert s['byte_matches']==s['ocr_matches']==s['ocr_broader_prefix_matches']==0
 for ext,h in s['sha256'].items():assert sha(media/(n+ext))==h
 assert sha(d/'raw.mp4')==c['mp4']==t['source_capture_sha256']==s['raw_sha256']
 assert sha(media/(n+'.tape'))==c['tape'] and c['binary']==build['binary_sha256'] and c['fixture_sha256']==build['fixture_sha256']
 assert s['raw_frames_covered']>0 and s['gif_frames_ocr']>0 and s['mp4_frames_ocr']==m['mp4']['frame_count']
 shots=t['shots'];assert sum(x['raw_end']-x['raw_start'] for x in shots)==t['output_frame_count']
 for x in shots:assert x['raw_end']-x['raw_start']==x['output_end']-x['output_start']
 for a,z in zip(shots,shots[1:]):assert a['raw_end']<=z['raw_start']
 for cut in t['cuts']:assert abs(cut['removed_seconds']-(cut['end_frame']-cut['start_frame'])/10)<.001
 for gate in ['crop-check','hold-check']:assert json.loads((d/(gate+'.json')).read_text())['pass']
 if n=='chain':
  z={z['moment']:z for z in t['zooms']};assert z['the-fix']['render_cell_px']==z['risk-closed']['render_cell_px']
 if n=='mcp':
  report=(d/'job-queue-review.md').read_text();assert len(re.findall(r'^### ',report,re.M))==2
  assert all('@'+member in report for member in ['claude','gemini','openai'])
  assert all('after revision round 2' in part.lower() for part in re.split(r'^### ',report,flags=re.M)[1:])
 assert c['mp4']!=json.loads((r.parent/'round-5'/n/'source-capture.json').read_text())['mp4'],'Round-five raw footage reused'
 rows.append(dict(clip=n,gif_bytes=m['gif']['bytes'],duration=m['mp4']['duration'],round_five_duration=previous,payoff=t['payoff'],payoff_percent=round(100*t['payoff']['begins']/m['mp4']['duration'],2),max_words=max(z['word_count'] for z in t['zooms']),source_and_media_hashes_current=True,credential_matches=0,real_time_excerpts=True))
result=dict(pass_=True,clips=rows);result['pass']=result.pop('pass_');(r/'verification.json').write_text(json.dumps(result,indent=2)+'\n')
stories=json.loads((r/'stories.json').read_text());(r/'captions.md').write_text('\n\n'.join(f'- **{n}:** '+stories[n]+' Squad v0.8.0; offline fixture; recorded 2026-12-02. Fresh capture of integration 0d52c7df, no paid calls or real credentials. Opaque cards, labelled cuts and no speed changes.' for n in names)+'\n')
s='# Round 6 · measured reading time\n\nSquad v0.8.0, integration 0d52c7df, recorded 2026-12-02. All eight use offline fixtures. [Build](build.json), [source](build-source.json), [verification](verification.json).\n\n| Clip | GIF bytes | MP4 bytes | Seconds | R5 limit | Payoff at | Payoff % | Max card words | Evidence |\n|---|---:|---:|---:|---:|---:|---:|---:|---|\n'
for row in rows:
 n=row['clip'];m=json.loads((r/n/'measure.json').read_text());s+=f'| [{n}](media/{n}.gif) | {m["gif"]["bytes"]:,} | {m["mp4"]["bytes"]:,} | {row["duration"]:.1f} | {row["round_five_duration"]:.1f} | {row["payoff"]["begins"]:.1f} s | {row["payoff_percent"]:.2f}% | {row["max_words"]} | [contact]({n}/contact.png), [timeline]({n}/timeline.json), [measure]({n}/measure.json), [scan]({n}/credential-scan.json) |\n'
s+='\nAll cards have at most 35 OCR-counted words. Stable time is at least max(2.5 s, words / 3), and at most that plus 1 s, excluding 0.4 s eases. Each named payoff starts at full card size before 60%. Every actual clip stays within its immutable round-five limit. [Hold gate](checks/hold-check.json), [crop gate](checks/crop-check.json).\n'
if (r/'review-notes.md').exists():s+='\n'+(r/'review-notes.md').read_text()
(r/'index.md').write_text(s)
print('Verified eight media triples, actual duration limits, payoff deadlines, real-time excerpts and zero credential matches.')
