#!/usr/bin/python3
"""Credential scan for narrow-room diagnostic tapes/videos; no key is loaded."""
import hashlib,json,subprocess,sys,tempfile
from pathlib import Path
from PIL import Image
root=Path(sys.argv[1]);out=root/'checks';seen=set();frames=0;matches=0
files=sorted((root/'media').glob('*.tape'))+sorted(out.glob('preflight-*.tape'))+sorted(out.glob('preflight-*.mp4'))
byte_matches=sum(bytes.fromhex('736b2d6f722d') in p.read_bytes().lower() for p in files)
with tempfile.TemporaryDirectory() as tmp:
 for i,video in enumerate(sorted(out.glob('preflight-*.mp4'))):
  folder=Path(tmp)/str(i);folder.mkdir()
  subprocess.run(['ffmpeg','-v','error','-i',str(video),'-vsync','0',str(folder/'%05d.png')],check=True)
  for p in sorted(folder.glob('*.png')):
   frames+=1;digest=hashlib.sha256(Image.open(p).convert('RGB').tobytes()).hexdigest()
   if digest in seen:continue
   seen.add(digest)
   text=subprocess.check_output(['tesseract',str(p),'stdout','--psm','11'],stderr=subprocess.DEVNULL).lower()
   matches+=int(b'sk-or' in text)
result={'files':{str(p.relative_to(root)):hashlib.sha256(p.read_bytes()).hexdigest() for p in files},'byte_matches':byte_matches,'ocr_matches':matches,'mp4_frames_ocr':frames,'unique_pixel_frames_ocr':len(seen),'real_key_loaded':False,'key_first_eight':'not applicable; no real key loaded'}
(out/'preflight-credential-scan.json').write_text(json.dumps(result,indent=2)+'\n')
if byte_matches or matches:raise SystemExit('Diagnostic credential scan failed')
print(f'Diagnostic credential scan: {frames} frames; zero matches')
