#!/usr/bin/python3
"""Shorten peer-vote waits at screenshot anchors, with measured on-screen cut labels."""
import hashlib,json,math,os,subprocess,tempfile
from pathlib import Path
from PIL import Image,ImageChops,ImageStat
b=Path(__file__).resolve().parent;media=Path(os.environ.get('REC_HERO_MEDIA',str(b/'hero.mp4')));e=Path(os.environ.get('REC_HERO_EVIDENCE',str(b/'evidence/hero')))
run=lambda *a:subprocess.check_output(a,stderr=subprocess.PIPE)
duration=float(run('ffprobe','-v','error','-show_entries','format=duration','-of','csv=p=0',str(media)))
source_hash=hashlib.sha256(media.read_bytes()).hexdigest()
with tempfile.TemporaryDirectory(prefix='squad-hero-edit-') as tmp:
 tmp=Path(tmp)
 run('ffmpeg','-v','error','-threads','2','-i',str(media),'-vf','fps=1,scale=328:-1',str(tmp/'%03d.png'))
 frames=[(int(p.stem)-1,Image.open(p).convert('RGB')) for p in sorted(tmp.glob('*.png'))]
 def anchor(name,earliest=False):
  target=Image.open(e/'marks'/name).convert('RGB').resize(frames[0][1].size)
  scores=[(sum(ImageStat.Stat(ImageChops.difference(target,f)).mean),i) for i,f in frames]
  best=min(scores)[0]
  return min(i for score,i in scores if score<=best+.2) if earliest else min(scores)[1]
 first_start=anchor('entry-b.png')+4
 first_end=anchor('final-wait-start.png')-1
 second_start=first_end+4
 second_end=anchor('champion.png',earliest=True)
 assert 0<first_start<first_end<second_start<second_end<duration,(first_start,first_end,second_start,second_end,duration)
 intervals=[(0,first_start),(first_end,second_start),(second_end,duration)]
 parts=[f'[0:v]trim=start={a}:end={z},setpts=PTS-STARTPTS[v{i}]' for i,(a,z) in enumerate(intervals)]
 parts.append('[v0][v1][v2]concat=n=3:v=1:a=0[cut]')
 cut1=first_start;cut2=first_start+second_start-first_end
 labels=[(cut1,first_end-first_start),(cut2,second_end-second_start)]
 overlays=','.join(f"drawtext=fontfile=/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf:text='TIME CUT, {omitted} s':x=w-tw-24:y=12:fontsize=24:fontcolor=yellow:box=1:boxcolor=black@0.85:enable='between(t,{t},{t+1.5})'" for t,omitted in labels)
 parts.append('[cut]'+overlays+'[out]')
 run('ffmpeg','-v','error','-threads','2','-filter_complex_threads','1','-i',str(media),'-filter_complex',';'.join(parts),'-map','[out]','-c:v','libx264','-preset','fast','-crf','20','-pix_fmt','yuv420p',str(tmp/'edited.mp4'))
 media.write_bytes((tmp/'edited.mp4').read_bytes())
 (e/'edit.json').write_text(json.dumps(dict(source_mp4_sha256=source_hash,source_seconds=duration,kept_intervals=intervals,labels=[dict(at=t,text=f'TIME CUT, {omitted} s') for t,omitted in labels],playback_speed=1),indent=2)+'\n')
 print('hero kept',intervals,'labelled cuts',labels)
