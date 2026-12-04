"""Capture the SAME live decision at both real PTY geometries, without app keys."""
import subprocess as sp,sys,time,pathlib,json
from PIL import Image,ImageDraw,ImageFont
name,label=sys.argv[1:3]
out=pathlib.Path(__file__).resolve().parent/name
sock='first-run-c1-'+name
def tm(*a):return sp.check_output(['/usr/bin/tmux','-L',sock,*a],text=True)
font=ImageFont.truetype('/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf',14)
for w,h in [(120,36),(80,24)]:
    tm('resize-window','-t','run','-x',str(w),'-y',str(h));time.sleep(.25)
    text=tm('capture-pane','-p','-t','run')
    assert ('sk-'+'or-') not in text
    stem=out/f'pair-{time.time_ns()}-{label}-{w}x{h}'
    stem.with_suffix('.txt').write_text(text)
    im=Image.new('RGB',(w*9,h*18+25),'#10141c');d=ImageDraw.Draw(im)
    d.text((3,1),f'RASTERISED REAL TMUX PTY — {name} {w}x{h}',font=font,fill='white')
    for y,line in enumerate(text.splitlines()):d.text((0,25+y*18),line,font=font,fill='#e5e9f0')
    im.save(stem.with_suffix('.png'))
    with (out/'resizes.jsonl').open('a') as f:f.write(json.dumps({'utc':time.strftime('%Y-%m-%dT%H:%M:%SZ',time.gmtime()),'size':[w,h],'capture':stem.name})+'\n')
