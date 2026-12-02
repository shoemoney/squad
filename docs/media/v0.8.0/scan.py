#!/usr/bin/python3
"""Scan tape/video bytes and OCR every GIF and MP4 frame; no credentials are loaded.
Run after evidence.py; output contains counts only, never matched text.
"""
import concurrent.futures, hashlib, json, os, subprocess, sys, tempfile
os.environ["OMP_THREAD_LIMIT"]="1"
from pathlib import Path
from PIL import Image
name=sys.argv[1]; p=Path(os.environ.get('REC_MEDIA_DIR','docs/media/v0.8.0')); report=Path(os.environ.get('REC_EVIDENCE_ROOT','docs/reports/recordings-evidence/round-2'))/name
needle=b'sk-or-'
def check(path):
 data=subprocess.run(['tesseract',str(path),'stdout','--psm','11'],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,check=True).stdout.lower()
 return int(needle in data),int(b'sk-or' in data)
with tempfile.TemporaryDirectory(prefix='squad-scan-') as t:
 t=Path(t); g=Image.open(p/(name+'.gif')); paths=[]
 for i in range(g.n_frames):
  g.seek(i); f=t/f'gif-{i:05}.png'; g.convert('RGB').save(f); paths.append(f)
 gif_count=len(paths)
 subprocess.run(['ffmpeg','-v','error','-i',str(p/(name+'.mp4')),'-vsync','0',str(t/'mp4-%05d.png')],check=True)
 paths+=sorted(t.glob('mp4-*.png'))
 unique={}
 for f in paths:
  digest=hashlib.sha256(Image.open(f).convert("RGB").tobytes()).hexdigest()
  unique.setdefault(digest,f)
 with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool: results=list(pool.map(check,unique.values()))
 byte_matches=sum(needle in (p/(name+ext)).read_bytes().lower() for ext in ('.tape','.gif','.mp4'))
 result={'sha256':{ext:hashlib.sha256((p/(name+ext)).read_bytes()).hexdigest() for ext in ('.tape','.gif','.mp4')},'literal_prefix':'sk-or-','byte_matches':byte_matches,'ocr_matches':sum(r[0] for r in results),'ocr_broader_prefix_matches':sum(r[1] for r in results),'gif_frames_ocr':gif_count,'mp4_frames_ocr':len(paths)-gif_count,'unique_pixel_frames_ocr':len(unique),'real_key_loaded':False,'key_first_eight':'not applicable: no real key retrieved or used','cast_files':0}
 (report/'credential-scan.json').write_text(json.dumps(result,indent=2)+'\n'); print(json.dumps(result))
 if byte_matches or any(a or b for a,b in results): raise SystemExit('Credential scan failed; delete affected media before publication')
