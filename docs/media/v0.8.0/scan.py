#!/usr/bin/python3
"""Scan tape/video bytes and OCR every GIF and MP4 frame; no credentials are loaded.
Run after evidence.py; output contains counts only, never matched text.
"""
import concurrent.futures, hashlib, json, os, subprocess, sys, tempfile
os.environ["OMP_THREAD_LIMIT"]="1"
from pathlib import Path
from PIL import Image
name=sys.argv[1]; p=Path(os.environ.get('REC_MEDIA_DIR','docs/media/v0.8.0')); report=Path(os.environ.get('REC_EVIDENCE_ROOT','docs/reports/recordings-evidence/round-2'))/name
needle=bytes.fromhex('736b2d6f722d')
def check(path):
 data=subprocess.run(['tesseract',str(path),'stdout','--psm','11'],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,check=True).stdout.lower()
 return int(needle in data),int(b'sk-or' in data)
with tempfile.TemporaryDirectory(prefix='squad-scan-') as t:
 t=Path(t); g=Image.open(p/(name+'.gif')); paths=[]
 for i in range(g.n_frames):
  g.seek(i); f=t/f'gif-{i:05}.png'; g.convert('RGB').save(f); paths.append(f)
 gif_count=len(paths)
 subprocess.run(['ffmpeg','-v','error','-i',str(p/(name+'.mp4')),'-vsync','0',str(t/'mp4-%05d.png')],check=True)
 mp4_paths=sorted(t.glob('mp4-*.png'));paths+=mp4_paths;raw_paths=[];raw_cache=None;raw_digest=None
 if os.environ.get('REC_SCAN_RAW')=='1':
  raw_digest=hashlib.sha256((report/'raw.mp4').read_bytes()).hexdigest()
  cache=report/'raw-credential-scan.json';previous=cache if cache.exists() else report/'credential-scan.json'
  if previous.exists():
   old=json.loads(previous.read_text())
   if old.get('raw_sha256')==raw_digest and old['byte_matches']==old['ocr_matches']==old['ocr_broader_prefix_matches']==0 and old.get('raw_frames_covered',old.get('raw_frames_ocr',0))>0:
    raw_cache=old
    if not cache.exists():cache.write_text(previous.read_text())
  if not raw_cache:
   subprocess.run(['ffmpeg','-v','error','-i',str(report/'raw.mp4'),'-vsync','0',str(t/'raw-%05d.png')],check=True)
   raw_paths=sorted(t.glob('raw-*.png'));paths+=raw_paths
 unique={}
 for f in paths:
  digest=hashlib.sha256(Image.open(f).convert("RGB").tobytes()).hexdigest()
  unique.setdefault(digest,f)
 with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool: results=list(pool.map(check,unique.values()))
 byte_matches=sum(needle in (p/(name+ext)).read_bytes().lower() for ext in ('.tape','.gif','.mp4'))
 if raw_paths:byte_matches+=int(needle in (report/'raw.mp4').read_bytes().lower())
 result={'sha256':{ext:hashlib.sha256((p/(name+ext)).read_bytes()).hexdigest() for ext in ('.tape','.gif','.mp4')},'literal_prefix':needle.decode(),'byte_matches':byte_matches,'ocr_matches':sum(r[0] for r in results),'ocr_broader_prefix_matches':sum(r[1] for r in results),'gif_frames_ocr':gif_count,'mp4_frames_ocr':len(mp4_paths),'unique_pixel_frames_ocr':len(unique),'real_key_loaded':False,'key_first_eight':'not applicable: no real key retrieved or used','cast_files':0}
 if raw_digest:result.update(raw_frames_ocr=len(raw_paths),raw_frames_covered=len(raw_paths) if not raw_cache else raw_cache.get('raw_frames_covered',raw_cache['raw_frames_ocr']),raw_sha256=raw_digest,raw_scan_reused=bool(raw_cache))
 if raw_cache:result['raw_scan_evidence']='raw-credential-scan.json'
 (report/'credential-scan.json').write_text(json.dumps(result,indent=2)+'\n'); print(json.dumps(result))
 if raw_paths and not byte_matches and not any(a or b for a,b in results):(report/'raw-credential-scan.json').write_text(json.dumps(result,indent=2)+'\n')
 if byte_matches or any(a or b for a,b in results): raise SystemExit('Credential scan failed; delete affected media before publication')
