#!/usr/bin/python3
"""Exercise the real room at 63/66 columns before attempting compact stories.
Never changes the application minimum or resizes it to fake a narrow recording.
"""
import hashlib, json, os, subprocess, sys
from pathlib import Path
root=Path(sys.argv[1]); out=root/'checks';out.mkdir(exist_ok=True)
digest=hashlib.sha256(Path(os.environ['REC_BINARY']).read_bytes()).hexdigest()
previous=out/'narrow-preflight.json'
if previous.exists():
 saved=json.loads(previous.read_text())
 if saved.get('binary_sha256')==digest and saved.get('recipe_revision')==3:
  print('Resume: verified narrow preflight for this binary');raise SystemExit(0)
rows=[]
for columns,font,padding in [(63,32,48),(66,31,48)]:
 stem=f'preflight-{columns}';tape=out/(stem+'.tape');raw=out/(stem+'-raw.mp4');video=out/(stem+'.mp4');frame=out/(stem+'.png')
 tape.write_text(f'''# Real candidate room preflight; loopback recording-compact fixture only.
# Binary: {os.environ['REC_BINARY']}
Output "{raw.resolve()}"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize {font}
Set LetterSpacing 0
Set WindowBar Colorful
Set Width 1320
Set Height 1120
Set Padding {padding}
Set Theme "Catppuccin Mocha"
Set Framerate 10
Set TypingSpeed 1ms
Env REC_BINARY "{os.environ['REC_BINARY']}"
Env CARGO_TARGET_DIR "{os.environ['CARGO_TARGET_DIR']}"
Hide
Type `source docs/media/v0.8.0/fixture-shell.sh recording-compact`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@30s /Build a plan|Terminal too small/
Show
Screenshot "{frame.resolve()}"
Sleep 2s
''')
 with (out/(stem+'.log')).open('w') as log:subprocess.run(['vhs',str(tape)],check=True,stdout=log,stderr=subprocess.STDOUT)
 text=subprocess.check_output(['tesseract',str(frame),'stdout','--psm','11'],text=True,stderr=subprocess.DEVNULL)
 blocked='terminal too small' in text.lower()
 vf="pad=iw:ih+64:0:64:color=0x11111b,drawtext=fontfile=/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf:text='offline fixture · Squad v0.8.0':fontcolor=0xcdd6f4:fontsize=32:x=16:y=14"
 subprocess.run(['ffmpeg','-v','error','-i',str(raw),'-vf',vf,'-c:v','libx264','-crf','18','-pix_fmt','yuv420p','-y',str(video)],check=True)
 subprocess.run(['ffmpeg','-v','error','-i',str(video),'-frames:v','1','-y',str(frame)],check=True);raw.unlink()
 rows.append({'requested_columns':columns,'font_size':font,'padding':padding,'blocked':blocked,'screen_text':text.strip(),'frame':stem+'.png','tape':stem+'.tape'})
result={'tests':rows,'room_blocked':all(r['blocked'] for r in rows),'binary':os.environ['REC_BINARY'],'production_code_modified':False,'binary_sha256':digest,'recipe_revision':3}
(out/'narrow-preflight.json').write_text(json.dumps(result,indent=2)+'\n')
print('Narrow room blocked by application minimum' if result['room_blocked'] else 'Narrow room preflight passed')
