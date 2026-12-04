#!/usr/bin/python3
"""Render continuous native-raster camera crops of the verified release recordings."""
import argparse,hashlib,json,subprocess,sys,tempfile
from pathlib import Path
b=Path(__file__).resolve().parent
def run(*a):
 try: return subprocess.check_output(a,stderr=subprocess.PIPE)
 except subprocess.CalledProcessError as error: raise RuntimeError(error.stderr.decode()) from error
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
plan=json.loads((b/'close-plan.json').read_text())
parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('names',nargs='+',choices=list(plan));parser.add_argument('--source',type=Path);args=parser.parse_args()
assert args.source is None or len(args.names)==1
for name in args.names:
 source=args.source or b/f'{name}.mp4';out=b/f'{name}-close.mp4';d=b/'evidence'/f'{name}-close';d.mkdir(parents=True,exist_ok=True)
 spec=plan[name];duration=float(run('ffprobe','-v','error','-show_entries','format=duration','-of','csv=p=0',str(source)))
 segments=spec['segments']; assert segments[0]['at']==0
 filters=[]
 for i,s in enumerate(segments):
  end=segments[i+1]['at'] if i+1<len(segments) else duration
  x,y,w,h=s['rect']; assert 0<w<=800 and h*648/w<=360 and s['at']<end
  filters.append(f"[0:v]trim=start={s['at']}:end={end},setpts=PTS-STARTPTS,crop={w}:{h}:{x}:{y},scale=648:-2,setsar=1,pad=648:396:0:36:color=0x1e1e2e[v{i}]")
 filters.append(''.join(f'[v{i}]' for i in range(len(segments)))+f'concat=n={len(segments)}:v=1:a=0[join]')
 if name=='hero':
  filters.append("[join]drawtext=fontfile=/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf:text='TIME CUT, 17 s':x=w-tw-12:y=6:fontsize=24:fontcolor=yellow:enable='between(t,14,15.5)',drawtext=fontfile=/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf:text='TIME CUT, 24 s':x=w-tw-12:y=6:fontsize=24:fontcolor=yellow:enable='between(t,18,19.5)'[out]")
 else: filters.append('[join]null[out]')
 run('ffmpeg','-v','error','-threads','2','-filter_complex_threads','1','-i',str(source),'-filter_complex',';'.join(filters),'-map','[out]','-r','10','-c:v','libx264','-preset','fast','-crf','18','-pix_fmt','yuv420p','-y',str(out))
 (d/'crop.json').write_text(json.dumps(dict(source=source.name,source_sha256=sha(source),source_seconds=duration,build=json.loads((b/'build.json').read_text()),segments=segments,output=[648,396],phone_width=324,native_font_px=26,minimum_phone_font_px=13,additional_time_cuts=False,playback_speed=1),indent=2)+'\n')
 print('cropped',name,flush=True)
